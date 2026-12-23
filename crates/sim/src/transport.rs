//! Boarding, unloading and what is aboard (docs/rules/transport.md).
//!
//! Units aboard are no actors. Nothing sees them, hits them or gives them a turn.

use alloc::vec::Vec;

use rules::{
    actor::{Kind, Placed},
    board::{Direction, Layer, Spot, Tile},
    command::{ActorId, Lock, PlayerId, Reason},
    data::UnitId,
    economy::layer_on,
    numbers::delay,
    route::Occupant,
    transport::{has_room, reaches},
};

use crate::{
    event::{Boarded, Event, EventKind, Unloaded},
    state::{Action, Actor, Effect, Known, Member, Passenger, State},
};

impl State {
    /// Units aboard a craft, in the order they came.
    pub fn aboard(&self, craft: ActorId) -> &[Passenger] {
        self.now.cargo.get(&craft).map_or(&[], |cargo| cargo)
    }

    /// Every craft with someone aboard.
    pub fn cargo(&self) -> impl Iterator<Item = (ActorId, &[Passenger])> {
        let cargo = self.now.cargo.iter();
        cargo.map(|(&craft, aboard)| (craft, &aboard[..]))
    }

    /// Whether work or a claim of this unit waits for the end of the group.
    pub fn has_ordered(&self, id: ActorId) -> bool {
        let mut actions = self.now.open.iter().flat_map(|group| &group.actions);
        actions.any(|action| {
            action.actor == id && matches!(action.effect, Effect::Work { .. } | Effect::Claim)
        })
    }

    fn unit_kind(&self, id: ActorId) -> Option<UnitId> {
        match self.actor(id)?.kind {
            Kind::Unit(unit) => Some(unit),
            Kind::Building(_) => None,
        }
    }

    /// Both are the player's own, so there is nothing to give away.
    fn check_board(
        &self,
        player: PlayerId,
        passenger: ActorId,
        craft: ActorId,
    ) -> Result<(), Reason> {
        for id in [passenger, craft] {
            let mine = self.actor(id).filter(|it| it.owner == Some(player));
            if mine.is_none() || self.is_fresh(id) {
                return Err(Reason::NotYours);
            }
        }
        let units = self.unit_kind(passenger).zip(self.unit_kind(craft));
        let (unit, into) = units.ok_or(Reason::CannotBoard)?;
        let (rider, ride) = (&self.now.actors[&passenger], &self.now.actors[&craft]);
        let kinds: Vec<UnitId> = self.aboard(craft).iter().map(|it| it.unit).collect();
        let (data, board) = (&self.setup.data, self.known_board(player));
        if passenger == craft
            || rider.layer != Layer::Ground
            || !reaches(data, board, ride.placed(), rider.tile)
            || !self.aboard(passenger).is_empty()
            || self.has_ordered(passenger)
        {
            Err(Reason::CannotBoard)
        } else if !has_room(data, into, &kinds, unit) {
            Err(Reason::NoRoom)
        } else if rider.landed {
            Err(Reason::JustLanded)
        } else {
            Ok(())
        }
    }

    /// Checks a landing from what the player knows.
    fn check_unload(
        &self,
        player: PlayerId,
        craft: ActorId,
        passenger: ActorId,
        tile: Tile,
    ) -> Result<(), Reason> {
        let mut aboard = self.aboard(craft).iter();
        let rider = aboard.find(|it| it.id == passenger);
        let rider = rider.ok_or(Reason::CannotUnload)?;
        let (data, board) = (&self.setup.data, self.known_board(player));
        let class = data.unit_values(rider.unit).class;
        let fits = reaches(data, board, self.now.actors[&craft].placed(), tile)
            && layer_on(data, board, class, tile).is_some()
            && self.apparent(player, passenger, Spot::ground(tile)) == Occupant::None;
        fits.then_some(()).ok_or(Reason::CannotUnload)
    }

    /// Whether this unit could get on, take someone aboard or let someone off now.
    pub(crate) fn can_transfer(&self, player: PlayerId, id: ActorId) -> bool {
        let Some(actor) = self.actor(id).filter(|actor| actor.kind.is_unit()) else {
            return false;
        };
        let near = self.now.actors.iter();
        let mut near = near.filter(|(_, other)| other.tile.distance(actor.tile) == 1);
        near.any(|(&other, _)| {
            self.check_board(player, id, other).is_ok()
                || self.check_board(player, other, id).is_ok()
        }) || self.aboard(id).iter().any(|rider| {
            let mut tiles = Direction::ALL
                .into_iter()
                .filter_map(|side| actor.tile.step(side));
            tiles.any(|tile| self.check_unload(player, id, rider.id, tile).is_ok())
        })
    }

    pub(crate) fn order_board(
        &mut self,
        player: PlayerId,
        id: ActorId,
        passenger: ActorId,
        craft: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        if id != passenger && id != craft {
            return Err(Reason::CannotBoard);
        }
        let before = self.ready(player, id)?;
        self.check_board(player, passenger, craft)?;
        let knew = self.known(player).clone();
        let unit = self.unit_kind(passenger).expect("checked above");
        let (rider, ride) = (self.placed(passenger), self.placed(craft));
        let (from, at) = (rider.spot.tile, ride.spot);
        let from_seen = self.others_seeing(player, rider);
        let craft_seen = self.others_seeing(player, ride);
        // A member's turn ends here, and its own AP left count.
        let left = match self.group().members.get(&passenger) {
            Some(member) => {
                let values = &self.setup.data.match_values;
                let (speed, full) = (self.speed(passenger), self.full_ap(passenger));
                let ap = member.ap - u32::from(id == passenger);
                let (base, discount) = (values.base_cooldown, values.unit_discount);
                delay(base, speed, discount, ap, full)
            }
            None => {
                let due = self.now.actors[&passenger].due;
                due.expect("units always have a countdown") - self.now.tick
            }
        };
        let after = Member {
            ap: before.ap - 1,
            ..before
        };
        self.group_mut().members.insert(id, after);
        self.group_mut().members.remove(&passenger);
        let actor = self.now.actors.remove(&passenger).expect("checked above");
        self.now.cargo.entry(craft).or_default().push(Passenger {
            id: passenger,
            unit,
            owner: player,
            health: actor.health,
            left,
        });
        self.look(player);
        let boarded = Boarded {
            player,
            action: self.next_action(),
            passenger,
            kind: actor.kind,
            from,
            from_seen,
            craft,
            craft_kind: self.now.actors[&craft].kind,
            at,
            craft_seen,
        };
        self.push(events, EventKind::Boarded(boarded.clone()));
        self.tell(player, &knew, events);
        // Whatever it had begun is left behind.
        if let Some(job) = actor.job {
            self.lose_work(player, passenger, job, events);
        }
        let action = Action {
            number: boarded.action,
            actor: id,
            before,
            held: false,
            lock: Some(Lock::Transfer),
            effect: Effect::Boarded(boarded),
        };
        self.stand(action, events);
        Ok(())
    }

    fn placed(&self, id: ActorId) -> Placed {
        self.now.actors[&id].placed()
    }

    pub(crate) fn order_unload(
        &mut self,
        player: PlayerId,
        id: ActorId,
        passenger: ActorId,
        tile: Tile,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        self.check_unload(player, id, passenger, tile)?;
        let knew = self.known(player).clone();
        let ride = self.placed(id);
        let craft_seen = self.others_seeing(player, ride);
        let mut aboard = self.aboard(id).iter();
        let place = aboard.position(|it| it.id == passenger);
        let place = place.expect("checked above");
        let rider = self.aboard(id)[place];
        let left = rider.left.max(1);
        let landed = Placed {
            kind: Kind::Unit(rider.unit),
            spot: Spot::ground(tile),
        };
        let seen = self.others_seeing(player, landed);
        // Someone hidden there stops it, and it stays aboard.
        let contact = self.enemy_unit_at(player, landed.spot);
        if let Some(blocker) = contact {
            let revealed = Known::of(&self.now.actors[&blocker], true);
            self.group_mut().enemies.insert(blocker, revealed.placed());
            let known = &mut self.now.players[player.index()].known;
            known.insert(blocker, revealed);
        } else {
            let cargo = self.now.cargo.get_mut(&id).expect("checked above");
            cargo.remove(place);
            if cargo.is_empty() {
                self.now.cargo.remove(&id);
            }
            let actor = rider.land(tile, self.now.tick + left);
            self.now.actors.insert(passenger, actor);
        }
        self.look(player);
        if contact.is_none() {
            let detected = self.detected_by(&self.now.actors[&passenger]);
            self.actor_mut(passenger).detected = detected;
        }
        let visible = self.visible_units(player);
        self.group_mut().enemies.extend(visible);
        let after = Member {
            ap: before.ap - 1,
            ..before
        };
        self.group_mut().members.insert(id, after);
        let unloaded = Unloaded {
            player,
            action: self.next_action(),
            craft: id,
            craft_kind: self.now.actors[&id].kind,
            at: ride.spot,
            craft_seen,
            passenger,
            kind: landed.kind,
            health: rider.health,
            tile,
            seen,
            left,
            speed: self.setup.data.unit_values(rider.unit).speed,
            contact,
        };
        self.push(events, EventKind::Unloaded(unloaded.clone()));
        self.tell(player, &knew, events);
        let action = Action {
            number: unloaded.action,
            actor: id,
            before,
            held: self.now.actors[&id].claims,
            lock: Some(Lock::Transfer),
            effect: Effect::Unloaded(unloaded),
        };
        self.stand(action, events);
        Ok(())
    }

    /// Everyone aboard goes down with a craft or a Carrier. Only the owner is told.
    pub(crate) fn lose_cargo(
        &mut self,
        craft: ActorId,
        was: &Actor,
        player: PlayerId,
        events: &mut Vec<Event>,
    ) {
        let lost = self.now.cargo.remove(&craft).unwrap_or_default();
        let mut units: Vec<_> = lost.iter().map(|it| (it.id, Kind::Unit(it.unit))).collect();
        let holds = |unit| self.setup.data.unit_values(unit).hangar() > 0;
        if was.kind.unit().is_some_and(holds) {
            let aboard: Vec<ActorId> = self.hangar(was.tile).collect();
            for id in aboard {
                let actor = self.now.actors.remove(&id).expect("just found");
                if let Some(group) = &mut self.now.open {
                    group.members.remove(&id);
                }
                units.push((id, actor.kind));
            }
        }
        if units.is_empty() {
            return;
        }
        let lost = EventKind::CargoLost {
            player,
            craft,
            units,
        };
        self.push(events, lost);
    }
}
