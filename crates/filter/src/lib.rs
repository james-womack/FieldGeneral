//! Turns the true state and its events into what each player may know (13.16, 13.17).
//!
//! Everything here is built by copying allowed facts in, never by removing secret ones, so a new
//! field stays hidden until someone allows it. Who saw what is read from the events.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::{collections::BTreeMap, vec::Vec};
use serde::{Deserialize, Serialize};

use rules::{
    actor::Kind,
    board::Spot,
    command::{ActionNumber, ActorId, Command, Handle, Job, PlayerId},
    data::Building,
};
use sim::{
    Attacked, Boarded, Bombarded, ClosedBy, Event, EventKind, Moved, Repaired, SightChange, State,
    Unloaded, WakeCause,
};
use view::{
    Activation, DrawOffer, Entry, Forecast, Other, Own, Passenger, Seen, SeenBlast, SeenShot,
    Shown, ShownEvent, ShownStep, Standing, Turn, Undelivered, View, Woken,
};

/// One player's side of the filter. The session keeps one for every seat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Viewer {
    player: PlayerId,
    /// True IDs in the order this viewer first saw them. A handle is a position in this list.
    names: Vec<ActorId>,
    forecast: Forecast,
    /// An opponent's actions that can still be undone.
    held: BTreeMap<ActionNumber, EventKind>,
    /// Events shown so far.
    shown: u32,
    /// The player's money as last shown.
    money: u32,
    /// Payments of groups that closed at once. They are told with the next turn.
    unpaid: Vec<(Handle, u32)>,
    /// Orders by producer as of the last forecast.
    orders: BTreeMap<Handle, Vec<Undelivered>>,
    /// The player's own answer to an open offer of a draw.
    draw: Option<bool>,
    /// The offer has run out, which the player learns at their next forecast.
    draw_expired: bool,
}

impl Viewer {
    pub fn new(player: PlayerId) -> Self {
        Self {
            player,
            names: Vec::new(),
            forecast: Forecast::default(),
            held: BTreeMap::new(),
            shown: 0,
            money: 0,
            unpaid: Vec::new(),
            orders: BTreeMap::new(),
            draw: None,
            draw_expired: false,
        }
    }

    /// Takes every new event in order and returns what this player is shown now.
    pub fn release(&mut self, events: &[Event]) -> Vec<Shown> {
        let mut found = Vec::new();
        for event in events {
            let late = self.late(&event.kind);
            for event in late.into_iter().chain(self.show(&event.kind)) {
                found.push(Shown {
                    number: self.shown,
                    event,
                });
                self.shown += 1;
            }
        }
        found
    }

    /// Replaces this player's handles with true IDs. `None` for a handle they never got.
    pub fn resolve(&self, command: &Command<Handle>) -> Option<Command<ActorId>> {
        command.rename(|handle| self.names.get(handle.0 as usize).copied())
    }

    fn name(&mut self, actor: ActorId) -> Handle {
        let known = self.names.iter().position(|&name| name == actor);
        let place = known.unwrap_or_else(|| {
            self.names.push(actor);
            self.names.len() - 1
        });
        Handle(place as u32)
    }

    fn seen(&mut self, actor: ActorId, owner: Option<PlayerId>, kind: Kind, spot: Spot) -> Seen {
        let actor = self.name(actor);
        Seen {
            actor,
            owner,
            kind,
            tile: spot.tile,
            layer: spot.layer,
        }
    }

    /// What waited for this player's next forecast.
    fn late(&mut self, event: &EventKind) -> Option<ShownEvent> {
        let mine = matches!(event, EventKind::Forecast { player, .. } if *player == self.player);
        if !mine || !core::mem::take(&mut self.draw_expired) {
            return None;
        }
        self.draw = None;
        Some(ShownEvent::DrawClosed)
    }

    fn job(&mut self, job: Job<ActorId>) -> Job<Handle> {
        job.rename(|actor| Some(self.name(actor)))
            .expect("every actor gets a name")
    }

    fn show(&mut self, event: &EventKind) -> Option<ShownEvent> {
        let me = self.player;
        Some(match event {
            EventKind::Placed {
                player,
                own,
                known,
                money,
            } => {
                if *player == me {
                    self.money = *money;
                    for &actor in own.iter().chain(known.keys()) {
                        self.name(actor);
                    }
                }
                return None;
            }
            EventKind::Opened {
                player,
                group,
                playable,
                members,
                paid,
                money,
            } => {
                if *player != me {
                    return None;
                }
                let members = members
                    .iter()
                    .map(|&(actor, opening)| (self.name(actor), opening))
                    .collect();
                for &(source, amount) in paid {
                    let source = self.name(source);
                    match self.unpaid.iter_mut().find(|(it, _)| *it == source) {
                        Some((_, sum)) => *sum += amount,
                        None => self.unpaid.push((source, amount)),
                    }
                }
                if *playable {
                    self.money = *money;
                }
                match playable {
                    true => ShownEvent::TurnStarted {
                        group: *group,
                        members,
                        received: core::mem::take(&mut self.unpaid),
                    },
                    false => ShownEvent::TurnSkipped { members },
                }
            }
            EventKind::Forecast {
                player,
                entries,
                frozen,
                ticks_left,
                orders,
            } => {
                if *player != me {
                    return None;
                }
                let entries = entries
                    .iter()
                    .map(|due| Entry {
                        actor: self.name(due.actor),
                        owner: due.owner,
                        remaining: due.remaining,
                        speed: due.speed,
                    })
                    .collect();
                let frozen = frozen
                    .iter()
                    .map(|&(id, left)| (self.name(id), left))
                    .collect();
                self.orders = orders
                    .iter()
                    .map(|(id, orders)| {
                        let orders = orders.iter().map(undelivered).collect();
                        (self.name(*id), orders)
                    })
                    .collect();
                self.forecast = Forecast {
                    entries,
                    frozen,
                    ticks_left: *ticks_left,
                };
                ShownEvent::Forecast(self.forecast.clone())
            }
            EventKind::Moved(moved) if moved.player == me => self.own_move(moved),
            EventKind::Attacked(shot) if shot.player == me => self.shot(shot, true, true),
            EventKind::Bombarded(fired) if fired.player == me => self.blast(fired)?,
            EventKind::Moved(Moved { action, .. })
            | EventKind::Attacked(Attacked { action, .. })
            | EventKind::Bombarded(Bombarded { action, .. }) => {
                self.held.insert(*action, event.clone());
                return None;
            }
            EventKind::WorkOrdered {
                player,
                action,
                actor,
                job,
                paid,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::WorkOrdered {
                    action: *action,
                    actor: self.name(*actor),
                    job: self.job(*job),
                    paid: *paid,
                }
            }
            EventKind::WorkStarted {
                player,
                actor,
                job,
                seen,
            } => {
                if *player == me {
                    ShownEvent::WorkStarted {
                        actor: self.name(*actor),
                        job: self.job(*job),
                    }
                } else if seen.has(me) {
                    ShownEvent::SeenWork {
                        actor: self.name(*actor),
                    }
                } else {
                    return None;
                }
            }
            EventKind::WorkLost {
                player,
                actor,
                refund,
            } => {
                if *player != me {
                    return None;
                }
                self.money += refund;
                ShownEvent::WorkLost {
                    actor: self.name(*actor),
                    refund: *refund,
                }
            }
            EventKind::Built {
                player,
                actor,
                building,
                kind,
                tile,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::Built {
                    actor: self.name(*actor),
                    building: self.seen(*building, Some(me), *kind, Spot::ground(*tile)),
                }
            }
            EventKind::Cleared { player, tile, seen } => {
                if *player != me && !seen.has(me) {
                    return None;
                }
                ShownEvent::Cleared { tile: *tile }
            }
            EventKind::Demolished {
                player,
                building,
                seen,
            } => {
                if *player != me && !seen.has(me) {
                    return None;
                }
                let building = self.name(*building);
                self.forecast.remove(building);
                ShownEvent::Demolished { building }
            }
            EventKind::ClaimOrdered {
                player,
                action,
                actor,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::ClaimOrdered {
                    action: *action,
                    actor: self.name(*actor),
                }
            }
            EventKind::Claimed {
                player,
                actor,
                seen,
            } => {
                if *player != me && !seen.has(me) {
                    return None;
                }
                ShownEvent::Claimed {
                    actor: self.name(*actor),
                }
            }
            EventKind::Boarded(boarded) if boarded.player == me => {
                let passenger = self.name(boarded.passenger);
                self.forecast.remove(passenger);
                ShownEvent::Boarded {
                    action: boarded.action,
                    passenger,
                    craft: self.name(boarded.craft),
                }
            }
            EventKind::Unloaded(unloaded) if unloaded.player == me => {
                let (kind, tile) = (unloaded.kind, Spot::ground(unloaded.tile));
                let passenger = self.seen(unloaded.passenger, Some(me), kind, tile);
                if unloaded.contact.is_none() {
                    self.forecast.insert(Entry {
                        actor: passenger.actor,
                        owner: me,
                        remaining: unloaded.left,
                        speed: unloaded.speed,
                    });
                }
                ShownEvent::Unloaded {
                    action: unloaded.action,
                    craft: self.name(unloaded.craft),
                    passenger,
                    contact: unloaded.contact.map(|enemy| self.name(enemy)),
                }
            }
            EventKind::Boarded(Boarded { action, .. })
            | EventKind::Unloaded(Unloaded { action, .. }) => {
                self.held.insert(*action, event.clone());
                return None;
            }
            EventKind::CargoLost {
                player,
                craft,
                units,
            } => {
                if *player != me {
                    return None;
                }
                let units = units.iter().map(|&(id, kind)| (self.name(id), kind));
                let units = units.collect();
                ShownEvent::CargoLost {
                    craft: self.name(*craft),
                    units,
                }
            }
            EventKind::Repaired(repaired) if repaired.player == me => self.repaired(repaired),
            EventKind::Repaired(repaired) => {
                self.held.insert(repaired.action, event.clone());
                return None;
            }
            EventKind::Ordered {
                player,
                producer,
                order,
                price,
            } => {
                if *player != me {
                    return None;
                }
                let producer = self.name(*producer);
                let order = undelivered(order);
                self.orders.entry(producer).or_default().push(order);
                ShownEvent::Ordered {
                    producer,
                    order,
                    price: *price,
                }
            }
            EventKind::Canceled {
                player,
                producer,
                number,
                refund,
                next,
            } => {
                if *player != me {
                    return None;
                }
                let producer = self.name(*producer);
                let orders = self.orders.entry(producer).or_default();
                orders.retain(|order| order.number != *number);
                if let (Some((_, left)), Some(first)) = (next, orders.first_mut()) {
                    first.left = *left;
                }
                ShownEvent::OrderCanceled {
                    producer,
                    number: *number,
                    refund: *refund,
                }
            }
            EventKind::OrdersLost {
                player,
                producer,
                refund,
            } => {
                if *player != me {
                    return None;
                }
                self.money += refund;
                let producer = self.name(*producer);
                self.orders.remove(&producer);
                ShownEvent::OrdersLost {
                    producer,
                    refund: *refund,
                }
            }
            EventKind::Deployed {
                player,
                producer,
                number,
                unit,
                kind,
                spot,
            } => {
                if *player != me {
                    return None;
                }
                let producer = self.name(*producer);
                if let Some(orders) = self.orders.get_mut(&producer) {
                    orders.retain(|order| order.number != *number);
                }
                ShownEvent::Deployed {
                    producer,
                    number: *number,
                    unit: self.seen(*unit, Some(me), *kind, *spot),
                }
            }
            EventKind::Upgraded {
                player,
                building,
                price,
                seen,
            } => {
                if *player != me && !seen.has(me) {
                    return None;
                }
                ShownEvent::Upgraded {
                    building: self.name(*building),
                    price: (*player == me).then_some(*price),
                }
            }
            EventKind::Scanned {
                player,
                action,
                actor,
                found,
                heard,
                ..
            } => {
                if *player != me {
                    if heard.has(me) {
                        self.held.insert(*action, event.clone());
                    }
                    return None;
                }
                ShownEvent::Scanned {
                    actor: self.name(*actor),
                    found: found.iter().map(|&enemy| self.name(enemy)).collect(),
                }
            }
            EventKind::DrawOffered { player } => {
                // A new offer also tells that the last one is over.
                self.draw_expired = false;
                self.draw = Some(*player == me);
                ShownEvent::DrawOffered { by: *player }
            }
            EventKind::DrawAnswered { player, agree } => {
                if *player != me {
                    return None;
                }
                self.draw = Some(*agree);
                ShownEvent::DrawAnswered { agree: *agree }
            }
            EventKind::DrawClosed { expired: true } => {
                self.draw_expired = true;
                return None;
            }
            EventKind::DrawClosed { expired: false } => {
                self.draw = None;
                ShownEvent::DrawClosed
            }
            EventKind::Surrendered { player } => {
                if *player != me {
                    return None;
                }
                ShownEvent::Surrendered
            }
            EventKind::CaptureStarted {
                player,
                actor,
                building,
                owner,
            } => {
                if *player == me {
                    ShownEvent::CaptureStarted {
                        actor: self.name(*actor),
                        building: self.name(*building),
                    }
                } else if *owner == Some(me) {
                    ShownEvent::CaptureWarning {
                        building: self.name(*building),
                    }
                } else {
                    return None;
                }
            }
            EventKind::Captured {
                player,
                building,
                from,
            } => {
                if *player == me {
                    ShownEvent::Captured {
                        building: self.name(*building),
                    }
                } else if *from == Some(me) {
                    let building = self.name(*building);
                    self.forecast
                        .frozen
                        .retain(|(frozen, _)| *frozen != building);
                    ShownEvent::BuildingLost { building }
                } else {
                    return None;
                }
            }
            EventKind::Suspended {
                building,
                owner,
                seen,
            } => {
                if *owner != me && !seen.has(me) {
                    return None;
                }
                let building = self.name(*building);
                self.forecast.remove(building);
                ShownEvent::Suspended { building }
            }
            // The countdown returns with the next refresh, so it cannot show hidden ticks.
            EventKind::Released { building, owner } => {
                if *owner != me {
                    return None;
                }
                let building = self.name(*building);
                self.forecast
                    .frozen
                    .retain(|(frozen, _)| *frozen != building);
                ShownEvent::Released { building }
            }
            EventKind::Undone {
                player,
                action,
                actor,
            } => {
                if *player != me {
                    self.held.remove(action);
                    return None;
                }
                ShownEvent::Undone {
                    action: *action,
                    actor: self.name(*actor),
                }
            }
            EventKind::Committed { action, .. } => match self.held.remove(action)? {
                EventKind::Moved(moved) => self.seen_move(&moved)?,
                EventKind::Attacked(shot) => {
                    let (shooter, target) = (shot.shooter_seen.has(me), shot.target_seen.has(me));
                    if !shooter && !target {
                        return None;
                    }
                    self.shot(&shot, shooter, target)
                }
                EventKind::Bombarded(fired) => self.blast(&fired)?,
                EventKind::Repaired(repaired) if repaired.seen.has(me) => self.repaired(&repaired),
                EventKind::Scanned {
                    player,
                    actor,
                    from,
                    ..
                } => ShownEvent::SeenScan {
                    scanner: self.seen(actor, Some(player), from.kind, from.spot),
                },
                EventKind::Boarded(it) if it.from_seen.has(me) => {
                    let owner = Some(it.player);
                    let passenger = self.seen(it.passenger, owner, it.kind, Spot::ground(it.from));
                    let craft = it.craft_seen.has(me);
                    let craft = craft.then(|| self.seen(it.craft, owner, it.craft_kind, it.at));
                    ShownEvent::SeenBoarding { passenger, craft }
                }
                EventKind::Unloaded(it) if it.contact.is_none() && it.seen.has(me) => {
                    let owner = Some(it.player);
                    let passenger = self.seen(it.passenger, owner, it.kind, Spot::ground(it.tile));
                    let craft = it.craft_seen.has(me);
                    let craft = craft.then(|| self.seen(it.craft, owner, it.craft_kind, it.at));
                    ShownEvent::SeenUnloading { passenger, craft }
                }
                _ => return None,
            },
            EventKind::Sight {
                player,
                actor,
                change,
            } => {
                if *player != me {
                    return None;
                }
                self.sight(*actor, *change)
            }
            EventKind::RestSet { player, actor, on } => {
                if *player != me {
                    return None;
                }
                ShownEvent::RestSet {
                    actor: self.name(*actor),
                    on: *on,
                }
            }
            EventKind::Woke {
                player,
                actor,
                cause,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::Woke {
                    actor: self.name(*actor),
                    cause: match cause {
                        WakeCause::Damaged => Woken::Damaged,
                        WakeCause::Orders => Woken::Orders,
                        WakeCause::Detected(enemy) => Woken::Detected(self.name(*enemy)),
                    },
                }
            }
            EventKind::Closed {
                player, by, money, ..
            } => {
                if *player != me {
                    return None;
                }
                self.money = *money;
                ShownEvent::TurnEnded {
                    timer: *by == ClosedBy::Timer,
                }
            }
            EventKind::Eliminated { player } => {
                if *player == me {
                    self.forecast.entries.retain(|entry| entry.owner != me);
                    self.forecast.frozen.clear();
                    self.orders.clear();
                    (self.money, self.unpaid) = (0, Vec::new());
                }
                ShownEvent::Eliminated { player: *player }
            }
            EventKind::Ended(outcome) => ShownEvent::Ended(*outcome),
        })
    }

    fn repaired(&mut self, repaired: &Repaired) -> ShownEvent {
        let own = repaired.player == self.player;
        ShownEvent::Repaired {
            actor: own.then(|| self.name(repaired.actor)),
            target: self.name(repaired.target),
            amount: repaired.amount,
            health: repaired.health,
        }
    }

    fn own_move(&mut self, moved: &Moved) -> ShownEvent {
        let steps = moved
            .steps
            .iter()
            .map(|step| ShownStep {
                spot: step.spot,
                sighted: step.sighted.iter().map(|&enemy| self.name(enemy)).collect(),
            })
            .collect();
        ShownEvent::Moved {
            action: moved.action,
            actor: self.name(moved.actor),
            steps,
            contact: moved.contact.map(|enemy| self.name(enemy)),
            stop: moved.stop,
        }
    }

    /// The parts of an opponent's move this player saw when it happened.
    fn seen_move(&mut self, moved: &Moved) -> Option<ShownEvent> {
        let start = (moved.from, moved.from_seen);
        let steps = moved.steps.iter().map(|step| (step.spot, step.seen));
        let mut places: Vec<_> = [start].into_iter().chain(steps).collect();
        if places.last().is_some_and(|last| last.0 != moved.stop) {
            places.push((moved.stop, moved.stop_seen));
        }
        let parts: Vec<Vec<Spot>> = places
            .split(|(_, seen)| !seen.has(self.player))
            .filter(|part| !part.is_empty())
            .map(|part| part.iter().map(|(spot, _)| *spot).collect())
            .collect();
        if parts.is_empty() {
            return None;
        }
        Some(ShownEvent::SeenMove {
            actor: self.name(moved.actor),
            owner: moved.player,
            kind: moved.kind,
            parts,
        })
    }

    fn shot(&mut self, shot: &Attacked, shooter: bool, target: bool) -> ShownEvent {
        let shooter = shooter.then(|| {
            self.seen(
                shot.shooter,
                Some(shot.player),
                shot.shooter_kind,
                shot.from,
            )
        });
        let target = target.then(|| {
            let owner = Some(shot.target_owner);
            let seen = self.seen(shot.target, owner, shot.target_kind, shot.at);
            (seen, shot.damage, shot.health_left)
        });
        if let Some((seen, _, 0)) = target {
            self.forecast.remove(seen.actor);
            let frozen = &mut self.forecast.frozen;
            frozen.retain(|(building, _)| *building != seen.actor);
        }
        ShownEvent::Shot(SeenShot {
            shooter,
            weapon: shot.weapon,
            target,
        })
    }

    /// What this player saw of an area attack. Their own hits on someone hidden stay unknown.
    fn blast(&mut self, fired: &Bombarded) -> Option<ShownEvent> {
        let (me, own) = (self.player, fired.player == self.player);
        let shooter = (own || fired.shooter_seen.has(me)).then(|| {
            let owner = Some(fired.player);
            self.seen(fired.shooter, owner, fired.shooter_kind, fired.from)
        });
        let at = (own || fired.at_seen.has(me)).then_some(fired.at);
        let mut hits = Vec::new();
        for hit in fired.hits.iter().filter(|hit| hit.seen.has(me)) {
            let seen = self.seen(hit.target, Some(hit.owner), hit.kind, hit.at);
            if hit.health_left == 0 {
                self.forecast.remove(seen.actor);
                let frozen = &mut self.forecast.frozen;
                frozen.retain(|(building, _)| *building != seen.actor);
            }
            hits.push((seen, hit.damage, hit.health_left));
        }
        if shooter.is_none() && at.is_none() && hits.is_empty() {
            return None;
        }
        Some(ShownEvent::Blast(SeenBlast {
            shooter,
            weapon: fired.weapon,
            at,
            hits,
        }))
    }

    fn sight(&mut self, actor: ActorId, change: SightChange) -> ShownEvent {
        let handle = self.name(actor);
        self.forecast.remove(handle);
        match change {
            SightChange::Gained { known, due } => {
                let entry = known
                    .owner
                    .zip(due)
                    .map(|(owner, (remaining, speed))| Entry {
                        actor: handle,
                        owner,
                        remaining,
                        speed,
                    });
                if let Some(entry) = entry {
                    self.forecast.insert(entry);
                }
                ShownEvent::Spotted {
                    seen: self.seen(actor, known.owner, known.kind, known.placed().spot),
                    health: health(known.kind, known.health),
                    entry,
                }
            }
            SightChange::Lost { marker } => ShownEvent::LostSight {
                actor: handle,
                marker: marker
                    .map(|known| self.seen(actor, known.owner, known.kind, known.placed().spot)),
            },
            SightChange::Cleared => ShownEvent::MarkerCleared { actor: handle },
        }
    }

    /// Everything the player may know, as last shown to them. Release every event first.
    pub fn view(&self, state: &State) -> View {
        let me = self.player;
        // Handles exist for everything a player owns, sees or remembers.
        let name = |actor: ActorId| {
            let place = self.names.iter().position(|&name| name == actor);
            Handle(place.expect("release every event before asking for a view") as u32)
        };
        let turn = state.open_group().filter(|&(player, _)| player == me);
        let members: BTreeMap<ActorId, _> = match turn {
            Some(_) => state.members().collect(),
            None => BTreeMap::new(),
        };
        let own = state.actors().iter();
        let mut own: Vec<Own> = own
            .filter(|&(&id, actor)| actor.owner == Some(me) && !state.is_fresh(id))
            .map(|(&id, actor)| Own {
                actor: name(id),
                kind: actor.kind,
                tile: actor.tile,
                layer: actor.layer,
                health: health(actor.kind, actor.health),
                rest: actor.rest,
                suspended: !actor.works(),
                job: actor.job.and_then(|job| job.rename(|id| Some(name(id)))),
                claims: actor.claims,
                advanced: actor.advanced,
                orders: self.orders.get(&name(id)).cloned().unwrap_or_default(),
                aboard: state
                    .aboard(id)
                    .iter()
                    .map(|it| Passenger {
                        actor: name(it.id),
                        unit: it.unit,
                        health: it.health,
                        left: it.left.max(1),
                    })
                    .collect(),
                landed: actor.landed,
                ordered: state.has_ordered(id),
                activation: members.get(&id).map(|member| Activation {
                    opening: member.opening,
                    ap: member.ap,
                    used: member.used,
                    attacked: member.attacked,
                }),
            })
            .collect();
        let mut others: Vec<Other> = state
            .known(me)
            .iter()
            .map(|(&id, known)| Other {
                actor: name(id),
                owner: known.owner,
                kind: known.kind,
                tile: known.tile,
                layer: known.layer,
                health: health(known.kind, known.health)
                    .filter(|_| known.visible || known.kind.is_building()),
                claims: known.claims,
                working: known.working,
                advanced: known.advanced,
                in_sight: known.visible,
            })
            .collect();
        // The order of true IDs would hint at where something started.
        own.sort_by_key(|own| own.actor);
        others.sort_by_key(|other| other.actor);
        View {
            you: me,
            board: state.known_board(me).clone(),
            hq: name(state.original_hq(me)),
            own,
            others,
            forecast: self.forecast.clone(),
            money: match turn {
                Some(_) => state.ledger(me).money,
                None => self.money,
            },
            draw: DrawOffer {
                open: self.draw,
                may_offer: self.draw.is_none() && state.may_offer_draw(me),
            },
            turn: turn.map(|(_, group)| Turn {
                group,
                actions: state
                    .undo_list()
                    .into_iter()
                    .map(|(action, actor, blocked)| Standing {
                        action,
                        actor: name(actor),
                        blocked,
                    })
                    .collect(),
                scanned: state.scans(false).into_iter().collect(),
                pinged: state.scans(true).into_iter().collect(),
            }),
            next_command: state.next_command(me),
            eliminated: state
                .players()
                .filter(|&player| state.is_eliminated(player))
                .collect(),
            outcome: state.outcome(),
        }
    }
}

/// HQs cannot be damaged, so they show no health.
fn health(kind: Kind, health: u32) -> Option<u32> {
    match kind {
        Kind::Building(Building::Hq) => None,
        _ => Some(health),
    }
}

fn undelivered(order: &sim::Undelivered) -> Undelivered {
    Undelivered {
        number: order.number,
        unit: order.unit,
        left: order.left,
    }
}
