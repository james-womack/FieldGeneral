//! Work on the unit's own tile: capture, construction, clearing and demolition over two
//! activations in a row, and claims of Oil Wells. All of it commits when the group ends.

use alloc::{collections::BTreeMap, vec::Vec};

use rules::{
    actor::Kind,
    board::{Spot, Tile},
    command::{ActorId, Job, Lock, PlayerId, Reason},
    data::{Ability, Building, Terrain},
    economy::{can_clear, full_health, ground_fits, holds_wells, repair_amount, repairs},
};

use crate::{
    event::{Event, EventKind, Repaired},
    state::{Action, Actor, Effect, Known, Member, Progress, State},
};

impl State {
    /// The building on a tile, if there is one.
    pub(crate) fn building_at(&self, tile: Tile) -> Option<(ActorId, &Actor)> {
        let mut actors = self.now.actors.iter();
        let found = actors.find(|(_, actor)| actor.kind.is_building() && actor.tile == tile);
        found.map(|(&id, actor)| (id, actor))
    }

    /// Whether the unit has left its tile in this group, even if it came back.
    fn has_left(&self, id: ActorId) -> bool {
        let mut actions = self.now.open.iter().flat_map(|group| &group.actions);
        actions.any(|action| {
            let left = matches!(&action.effect, Effect::Moved(moved) if !moved.steps.is_empty());
            left && action.actor == id
        })
    }

    /// Whether this job would be the second half of what the unit has begun.
    fn finishes(&self, id: ActorId, job: Job<ActorId>) -> bool {
        self.now.actors[&id].job == Some(job) && !self.has_left(id)
    }

    fn builds(&self, id: ActorId) -> bool {
        let unit = self.unit(id);
        unit.is_some_and(|unit| unit.abilities.contains(&Ability::Construct))
    }

    /// Checks work from what the owner knows, which is all there is on the unit's own tile, and
    /// returns the money to take now.
    pub(crate) fn check_work(
        &self,
        player: PlayerId,
        id: ActorId,
        job: Job<ActorId>,
    ) -> Result<u32, Reason> {
        let actor = self.actor(id).ok_or(Reason::NotYours)?;
        let here = self.building_at(actor.tile);
        let board = self.known_board(player);
        match job {
            Job::Capture(building) => {
                let foot = self.unit(id).is_some_and(|unit| unit.can_capture());
                let theirs =
                    here.is_some_and(|(at, site)| at == building && site.owner != Some(player));
                (foot && theirs)
                    .then_some(0)
                    .ok_or(Reason::NothingToCapture)
            }
            Job::Build(building) => {
                let price = self.setup.data.building(building).price;
                let price = price.filter(|_| self.builds(id) && here.is_none());
                let price = price.ok_or(Reason::CannotBuildHere)?;
                if !ground_fits(board, building, actor.tile) {
                    Err(Reason::CannotBuildHere)
                } else if self.finishes(id, job) {
                    Ok(0)
                } else if self.ledger(player).money < price {
                    Err(Reason::NotEnoughMoney)
                } else {
                    Ok(price)
                }
            }
            Job::Clear => {
                let land = board.terrain(actor.tile);
                (self.builds(id) && land.is_some_and(can_clear))
                    .then_some(0)
                    .ok_or(Reason::NothingToClear)
            }
            Job::Demolish(building) => {
                let own = here.is_some_and(|(at, site)| {
                    let hq = site.kind == Kind::Building(Building::Hq);
                    at == building && site.owner == Some(player) && !hq
                });
                (self.builds(id) && own)
                    .then_some(0)
                    .ok_or(Reason::NothingToDemolish)
            }
        }
    }

    /// Whether any work is possible where the unit stands.
    pub(crate) fn can_work(&self, player: PlayerId, id: ActorId) -> bool {
        let here = self.building_at(self.now.actors[&id].tile);
        let on_site = here.into_iter();
        let on_site = on_site.flat_map(|(at, _)| [Job::Capture(at), Job::Demolish(at)]);
        let build = Building::ALL.into_iter().map(Job::Build);
        let mut jobs = on_site.chain(build).chain([Job::Clear]);
        jobs.any(|job| self.check_work(player, id, job).is_ok())
    }

    pub(crate) fn order_work(
        &mut self,
        player: PlayerId,
        id: ActorId,
        job: Job<ActorId>,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        let paid = self.check_work(player, id, job)?;
        self.now.players[player.index()].ledger.spend(paid);
        let action = self.next_action();
        let ordered = EventKind::WorkOrdered {
            player,
            action,
            actor: id,
            job,
            paid,
        };
        self.push(events, ordered);
        self.pend(id, before, action, Effect::Work { job, paid }, events);
        Ok(())
    }

    /// Whether the unit could take the Oil Well it stands on.
    pub(crate) fn can_claim(&self, id: ActorId) -> bool {
        let actor = &self.now.actors[&id];
        holds_wells(&self.setup.data, actor.placed())
            && !actor.claims
            && self.now.board.has_well(actor.tile)
    }

    pub(crate) fn order_claim(
        &mut self,
        player: PlayerId,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        if !self.can_claim(id) {
            return Err(Reason::NothingToClaim);
        }
        let action = self.next_action();
        let ordered = EventKind::ClaimOrdered {
            player,
            action,
            actor: id,
        };
        self.push(events, ordered);
        self.pend(id, before, action, Effect::Claim, events);
        Ok(())
    }

    /// Adds an action that spends everything left, so nothing shortens the wait, and that waits
    /// for the end of the group.
    fn pend(
        &mut self,
        id: ActorId,
        before: Member,
        number: rules::command::ActionNumber,
        effect: Effect,
        events: &mut Vec<Event>,
    ) {
        let after = Member { ap: 0, ..before };
        self.group_mut().members.insert(id, after);
        let action = Action {
            number,
            actor: id,
            before,
            held: self.now.actors[&id].claims,
            lock: None,
            effect,
        };
        self.stand(action, events);
    }

    /// Whether a repair is possible, from what the owner knows. Both are their own.
    pub(crate) fn check_repair(
        &self,
        player: PlayerId,
        id: ActorId,
        target: ActorId,
    ) -> Result<(), Reason> {
        let provider = self.actor(id).ok_or(Reason::NotYours)?;
        let hurt = self
            .actor(target)
            .filter(|hurt| hurt.owner == Some(player))
            .ok_or(Reason::NotYours)?;
        let data = &self.setup.data;
        let full = full_health(data, hurt.kind);
        let fits = id != target
            && repairs(data, provider.placed(), hurt.placed())
            && full.is_some_and(|full| hurt.health < full);
        fits.then_some(()).ok_or(Reason::CannotRepair)
    }

    pub(crate) fn can_repair(&self, player: PlayerId, id: ActorId) -> bool {
        let tile = self.now.actors[&id].tile;
        let near = self.now.actors.iter();
        let mut near = near.filter(|(_, actor)| actor.tile.distance(tile) <= 1);
        near.any(|(&target, _)| self.check_repair(player, id, target).is_ok())
    }

    /// Repairs at once with all the AP left. Only a building can lose it again by undo.
    pub(crate) fn order_repair(
        &mut self,
        player: PlayerId,
        id: ActorId,
        target: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        self.check_repair(player, id, target)?;
        let hurt = &self.now.actors[&target];
        let (placed, health) = (hurt.placed(), hurt.health);
        let (kind, at) = (placed.kind, placed.spot);
        let full = full_health(&self.setup.data, kind).expect("checked above");
        let whole = repair_amount(&self.setup.data, before.ap);
        let amount = whole.min(full - health);
        self.actor_mut(target).health = health + amount;
        let repaired = Repaired {
            player,
            action: self.next_action(),
            actor: id,
            target,
            target_kind: kind,
            at,
            amount,
            health: health + amount,
            cut: amount < whole,
            seen: self.others_seeing(player, placed),
        };
        self.push(events, EventKind::Repaired(repaired.clone()));
        let after = Member { ap: 0, ..before };
        self.group_mut().members.insert(id, after);
        let action = Action {
            number: repaired.action,
            actor: id,
            before,
            held: self.now.actors[&id].claims,
            lock: kind.is_unit().then_some(Lock::Repair),
            effect: Effect::Repaired(repaired),
        };
        self.stand(action, events);
        Ok(())
    }

    /// Commits work and claims, then occupation, once the group has set its delays.
    pub(crate) fn settle_work(&mut self, events: &mut Vec<Event>) {
        let mut before: Vec<_> = self.players().map(|id| self.known(id).clone()).collect();
        let player = self.group().player;
        // What a scan showed is over with the group.
        let group = self.group_mut();
        group
            .actions
            .retain(|action| !matches!(action.effect, Effect::Scanned(_)));
        let members: Vec<ActorId> = self.members().map(|(id, _)| id).collect();
        for id in members {
            if !self.now.actors.contains_key(&id) {
                continue;
            }
            let left = self.has_left(id);
            let ordered = self.group().actions.iter().rev();
            let mut ordered = ordered.filter(|action| action.actor == id);
            let ordered = ordered.find_map(|action| match &action.effect {
                Effect::Work { job, .. } => Some(Some(*job)),
                Effect::Claim => Some(None),
                _ => None,
            });
            let begun = self.actor_mut(id).job.take();
            let target = ordered.flatten();
            // Leaving loses the first half, even if the unit came back.
            if let Some(begun) = begun
                && (left || target != Some(begun))
            {
                self.lose_work(player, id, begun, events);
            }
            match (ordered, begun.filter(|_| !left)) {
                (Some(None), _) => {
                    self.actor_mut(id).claims = true;
                    let seen = self.others_shown(player, self.now.actors[&id].placed());
                    let claimed = EventKind::Claimed {
                        player,
                        actor: id,
                        seen,
                    };
                    self.push(events, claimed);
                }
                (Some(Some(job)), Some(begun)) if job == begun => {
                    self.finish_work(player, id, job, &mut before, events);
                }
                (Some(Some(job)), _) => self.begin_work(player, id, job, events),
                (None, _) => {}
            }
        }
        self.settle_occupation(events);
        self.everyone_looks(before, events);
    }

    /// Half the price of a construction comes back (7.12).
    pub(crate) fn lose_work(
        &mut self,
        player: PlayerId,
        id: ActorId,
        job: Job<ActorId>,
        events: &mut Vec<Event>,
    ) {
        let price = match job {
            Job::Build(building) => self.setup.data.building(building).price,
            _ => None,
        };
        let refund = price.unwrap_or(0) / 2;
        self.now.players[player.index()].ledger.refund(refund);
        if job.shows() {
            let lost = EventKind::WorkLost {
                player,
                actor: id,
                refund,
            };
            self.push(events, lost);
        }
    }

    fn begin_work(
        &mut self,
        player: PlayerId,
        id: ActorId,
        job: Job<ActorId>,
        events: &mut Vec<Event>,
    ) {
        if let Job::Capture(building) | Job::Demolish(building) = job
            && !self.now.actors.contains_key(&building)
        {
            // Destroyed later in the same group.
            return;
        }
        self.actor_mut(id).job = Some(job);
        let started = match job {
            Job::Capture(building) => EventKind::CaptureStarted {
                player,
                actor: id,
                building,
                owner: self.now.actors[&building].owner,
            },
            _ => EventKind::WorkStarted {
                player,
                actor: id,
                job,
                seen: self.others_shown(player, self.now.actors[&id].placed()),
            },
        };
        self.push(events, started);
    }

    fn finish_work(
        &mut self,
        player: PlayerId,
        id: ActorId,
        job: Job<ActorId>,
        before: &mut [BTreeMap<ActorId, Known>],
        events: &mut Vec<Event>,
    ) {
        let placed = self.now.actors[&id].placed();
        let tile = placed.spot.tile;
        match job {
            Job::Capture(building) => self.take(player, building, before, events),
            Job::Build(kind) => {
                let kind = Kind::Building(kind);
                let number = self.next_number(tile);
                let building = ActorId::Built { at: tile, number };
                let tick = self.now.tick;
                let spot = Spot::ground(tile);
                let actor = Actor::new(&self.setup.data, tick, Some(player), kind, spot);
                self.now.actors.insert(building, actor);
                let built = EventKind::Built {
                    player,
                    actor: id,
                    building,
                    kind,
                    tile,
                };
                self.push(events, built);
            }
            Job::Clear => {
                self.now.board.set_terrain(tile, Terrain::Plains);
                self.now.cleared.insert(tile);
                let cleared = EventKind::Cleared {
                    player,
                    tile,
                    seen: self.others_shown(player, placed),
                };
                self.push(events, cleared);
            }
            Job::Demolish(building) => {
                if self.now.actors.contains_key(&building) {
                    let seen = self.others_shown(player, placed);
                    let event = EventKind::Demolished {
                        player,
                        building,
                        seen,
                    };
                    self.push(events, event);
                    self.remove(building, events);
                }
            }
        }
    }

    /// Gives a building to its capturer (7.24).
    fn take(
        &mut self,
        player: PlayerId,
        building: ActorId,
        before: &mut [BTreeMap<ActorId, Known>],
        events: &mut Vec<Event>,
    ) {
        let Some(site) = self.now.actors.get(&building) else {
            return;
        };
        let (owner, kind) = (site.owner, site.kind);
        let due = self.now.tick + crate::setup::first_delay(&self.setup.data, kind);
        let slots = core::mem::take(&mut self.actor_mut(building).slots);
        let taken = self.actor_mut(building);
        (taken.owner, taken.due) = (Some(player), Some(due));
        (taken.suspended, taken.rest, taken.news) = (None, false, false);
        let captured = EventKind::Captured {
            player,
            building,
            from: owner,
        };
        if let Some(loser) = owner {
            // They know it is gone, but not from here who has it.
            let mut known = Known::of(taken, false);
            known.owner = None;
            let loser_state = &mut self.now.players[loser.index()];
            loser_state.known.insert(building, known);
            before[loser.index()].insert(building, known);
        }
        self.push(events, captured);
        if let Some(loser) = owner {
            self.refund_slots(loser, building, &slots, events);
        }
    }

    /// Takes a destroyed unit or building away, with every refund that is due.
    pub(crate) fn remove(&mut self, id: ActorId, events: &mut Vec<Event>) {
        let Some(actor) = self.now.actors.remove(&id) else {
            return;
        };
        let Some(owner) = actor.owner else {
            return;
        };
        if let Some(group) = &mut self.now.open {
            group.members.remove(&id);
        }
        self.lose_cargo(id, &actor, owner, events);
        self.refund_slots(owner, id, &actor.slots, events);
        if let Some(job) = actor.job {
            self.lose_work(owner, id, job, events);
        }
        // Work that was never committed is paid back whole (D2).
        let actions = self.now.open.iter().flat_map(|group| &group.actions);
        let pending: u32 = actions
            .filter(|action| action.actor == id)
            .map(|action| match action.effect {
                Effect::Work { paid, .. } => paid,
                _ => 0,
            })
            .sum();
        self.now.players[owner.index()].ledger.unspend(pending);
    }

    /// Suspends every building with an enemy ground unit on it and releases the others.
    pub(crate) fn settle_occupation(&mut self, events: &mut Vec<Event>) {
        let tick = self.now.tick;
        let buildings: Vec<(ActorId, PlayerId)> = self
            .now
            .actors
            .iter()
            .filter(|(_, actor)| actor.kind.is_building())
            .filter_map(|(&id, actor)| Some((id, actor.owner?)))
            .collect();
        for (building, owner) in buildings {
            let tile = self.now.actors[&building].tile;
            let occupied = self.now.actors.values().any(|actor| {
                let unit = actor.kind.unit();
                let class = unit.map(|unit| self.setup.data.unit_values(unit).class);
                class.is_some_and(|class| class.is_land())
                    && actor.owner != Some(owner)
                    && actor.tile == tile
            });
            let seen = self.others_shown(owner, self.now.actors[&building].placed());
            let actor = self.actor_mut(building);
            match (occupied, actor.suspended) {
                (true, None) => {
                    let due = actor
                        .due
                        .take()
                        .expect("a working building has a countdown");
                    actor.suspended = Some(due - tick);
                    actor.rest = false;
                    for slot in &mut actor.slots {
                        if let Progress::Working(done) = slot.progress {
                            slot.progress = Progress::Frozen(done - tick);
                        }
                    }
                    let event = EventKind::Suspended {
                        building,
                        owner,
                        seen,
                    };
                    self.push(events, event);
                }
                (false, Some(left)) => {
                    // With nothing left it still acts on this tick, in the normal order.
                    (actor.due, actor.suspended) = (Some(tick + left), None);
                    for slot in &mut actor.slots {
                        if let Progress::Frozen(left) = slot.progress {
                            slot.progress = Progress::Working(tick + left);
                        }
                    }
                    self.push(events, EventKind::Released { building, owner });
                }
                _ => {}
            }
        }
    }
}

impl Actor {
    /// False for a building an enemy unit occupies.
    pub fn works(&self) -> bool {
        self.suspended.is_none()
    }
}
