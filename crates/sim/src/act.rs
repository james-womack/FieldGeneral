//! Checking and carrying out commands (13.6).
//!
//! Every check here uses only what the player knows, so a rejection reveals nothing. The true board
//! decides what happens afterwards, and a hidden blocker ends a move in contact.

use alloc::{collections::BTreeSet, vec::Vec};

use rules::{
    actor::{Kind, Opening, Placed},
    board::{Board, Layer, Spot, Tile},
    combat::{aim, attack_ap, blast_tiles, shot, splash},
    command::{ActionNumber, ActorId, Command, GroupOrder, Lock, Order, PlayerId, Reason},
    data::{Ability, Building, MovementClass, WeaponId},
    numbers::Quarters,
    route::{Occupant, RouteError, Walker},
};

use crate::{
    event::{
        Attacked, Bombarded, ClosedBy, Event, EventKind, Hit, MatchCommand, Moved, Players, Step,
    },
    state::{Action, Effect, Known, Member, State},
};

impl State {
    /// Carries out one command completely, then plays on to the next group that needs input.
    /// A rejected command changes nothing.
    pub fn apply(&mut self, command: &MatchCommand) -> Result<Vec<Event>, Reason> {
        if self.now.outcome.is_some() {
            return Err(Reason::MatchOver);
        }
        let mut events = Vec::new();
        match command {
            MatchCommand::GroupClosed { player, group } => {
                match self.open_group() {
                    Some((current, _)) if current != *player => return Err(Reason::NotYourTurn),
                    Some((_, number)) if number != *group => return Err(Reason::OldGroup),
                    None => return Err(Reason::NotYourTurn),
                    Some(_) => {}
                }
                self.close_group(ClosedBy::Timer, &mut events);
            }
            MatchCommand::Player(command) => {
                self.order(command, &mut events)?;
                self.now.players[command.player.index()].commands += 1;
            }
        }
        self.advance(&mut events);
        Ok(events)
    }

    fn order(&mut self, command: &Command<ActorId>, events: &mut Vec<Event>) -> Result<(), Reason> {
        let player = command.player;
        let this = self.now.players.get(player.index());
        let this = this
            .filter(|this| !this.eliminated)
            .ok_or(Reason::NotPlaying)?;
        if this.commands != command.number {
            return Err(Reason::WrongNumber);
        }
        let (group, order) = match &command.order {
            Order::Rest { actor, on } => return self.set_rest(player, *actor, *on, events),
            Order::Surrender => {
                self.surrender(player, events);
                return Ok(());
            }
            Order::OfferDraw => return self.offer_draw(player, events),
            Order::AnswerDraw { agree } => {
                self.answer_draw(player, *agree, events);
                return Ok(());
            }
            Order::InGroup { group, order } => (group, order),
        };
        match self.open_group() {
            Some((current, _)) if current != player => return Err(Reason::NotYourTurn),
            None => return Err(Reason::NotYourTurn),
            Some((_, number)) if number != *group => return Err(Reason::OldGroup),
            Some(_) => {}
        }
        match order {
            GroupOrder::Move { actor, route } => self.order_move(player, *actor, route, events),
            GroupOrder::Land { actor, route } => self.order_land(player, *actor, route, events),
            GroupOrder::Dive { actor } => {
                self.order_depth(player, *actor, Layer::Submerged, events)
            }
            GroupOrder::Surface { actor } => {
                self.order_depth(player, *actor, Layer::Surface, events)
            }
            GroupOrder::Attack {
                actor,
                weapon,
                target,
            } => self.order_attack(player, *actor, *weapon, *target, events),
            GroupOrder::Bombard { actor, weapon, at } => {
                self.order_bombard(player, *actor, *weapon, *at, events)
            }
            GroupOrder::Work { actor, job } => self.order_work(player, *actor, *job, events),
            GroupOrder::Claim { actor } => self.order_claim(player, *actor, events),
            GroupOrder::Repair { actor, target } => {
                self.order_repair(player, *actor, *target, events)
            }
            GroupOrder::Board {
                actor,
                passenger,
                craft,
            } => self.order_board(player, *actor, *passenger, *craft, events),
            GroupOrder::Unload {
                actor,
                passenger,
                at,
            } => self.order_unload(player, *actor, *passenger, *at, events),
            GroupOrder::Produce { actor, unit, exit } => {
                self.order_unit(player, *actor, *unit, *exit, events)
            }
            GroupOrder::Cancel { producer, order } => {
                self.cancel_order(player, *producer, *order, events)
            }
            GroupOrder::Upgrade { actor } => self.order_upgrade(player, *actor, events),
            GroupOrder::Scan { actor } => self.order_scan(player, *actor, events),
            GroupOrder::Undo { action } => self.undo(*action, events),
            GroupOrder::End => {
                self.close_group(ClosedBy::End, events);
                Ok(())
            }
        }
    }

    /// Changes nothing before the actor's next group, apart from letting it act in an open one.
    fn set_rest(
        &mut self,
        player: PlayerId,
        id: ActorId,
        on: bool,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let actor = self.now.actors.get_mut(&id);
        let actor = actor.filter(|actor| actor.owner == Some(player));
        actor.ok_or(Reason::NotYours)?.rest = on;
        let event = EventKind::RestSet {
            player,
            actor: id,
            on,
        };
        self.push(events, event);
        Ok(())
    }

    /// The member, if it can act now.
    pub(crate) fn ready(&self, player: PlayerId, id: ActorId) -> Result<Member, Reason> {
        let actor = self.actor(id).filter(|actor| actor.owner == Some(player));
        let actor = actor.ok_or(Reason::NotYours)?;
        let member = self.group().members.get(&id).copied();
        let member = member.filter(|member| member.opening != Opening::Skipped);
        let member = member.ok_or(Reason::CannotAct)?;
        if actor.rest {
            Err(Reason::Resting)
        } else if member.attacked || member.ap == 0 {
            Err(Reason::Finished)
        } else {
            Ok(member)
        }
    }

    /// Whom the player knows to be in a spot, besides the moving unit itself.
    pub(crate) fn apparent(&self, player: PlayerId, mover: ActorId, spot: Spot) -> Occupant {
        if self.own_unit_at(player, mover, spot) {
            return Occupant::Friend;
        }
        let mut known = self.known(player).values();
        match known.any(|seen| {
            let placed = seen.placed();
            seen.visible && placed.kind.is_unit() && placed.spot == spot
        }) {
            true => Occupant::Enemy,
            false => Occupant::None,
        }
    }

    fn own_unit_at(&self, player: PlayerId, except: ActorId, spot: Spot) -> bool {
        self.now.actors.iter().any(|(&id, actor)| {
            id != except
                && actor.owner == Some(player)
                && actor.kind.is_unit()
                && actor.spot() == spot
        })
    }

    /// A unit about to move over this land, the true one or what its owner knows.
    fn walker<'a>(&'a self, board: &'a Board, id: ActorId, used: Quarters) -> Option<Walker<'a>> {
        let unit = self.unit(id)?;
        Some(Walker {
            data: &self.setup.data,
            board,
            unit,
            used,
        })
    }

    /// The opening check: whether anything seems possible to the owner.
    pub(crate) fn can_act(&self, player: PlayerId, id: ActorId) -> bool {
        let actor = &self.now.actors[&id];
        if self.can_repair(player, id)
            || self.can_transfer(player, id)
            || self.can_scan(id)
            || self.can_change_depth(player, id)
            || self.check_landing(player, id, actor.tile).is_ok() && actor.layer == Layer::Air
        {
            return true;
        }
        let board = self.known_board(player);
        let Some(walker) = self.walker(board, id, Quarters::default()) else {
            return self.can_manage(player, id);
        };
        let weapons = 0..self.unit(id).map_or(0, |unit| unit.weapons.len());
        self.can_claim(id)
            || self.can_work(player, id)
            || walker.can_move(actor.spot(), |spot| self.apparent(player, id, spot))
            || weapons.into_iter().any(|weapon| {
                let mut targets = self.known(player).keys();
                let mut tiles = board.tiles();
                targets.any(|&target| self.damage(player, id, weapon, target, board).is_ok())
                    || tiles.any(|(tile, _)| self.can_aim(player, id, weapon, tile).is_ok())
            })
    }

    /// The damage of an attack over this land, or the known limit that stops it.
    fn damage(
        &self,
        player: PlayerId,
        shooter: ActorId,
        weapon: usize,
        target: ActorId,
        board: &Board,
    ) -> Result<u32, Reason> {
        let weapons = &self.unit(shooter).ok_or(Reason::NoSuchWeapon)?.weapons;
        let data = &self.setup.data;
        let weapon = data.weapon(*weapons.get(weapon).ok_or(Reason::NoSuchWeapon)?);
        let seen = self.known(player).get(&target).filter(|seen| seen.visible);
        let seen = seen.ok_or(Reason::NotInSight)?;
        let building = seen.kind.is_building();
        if building && seen.owner.is_none() || seen.kind == Kind::Building(Building::Hq) {
            return Err(Reason::Indestructible);
        }
        let from = self.now.actors[&shooter].placed();
        shot(data, board, weapon, from, seen.placed()).map_err(Reason::Attack)
    }

    /// The AP that an attack takes from a member.
    fn attack_cost(&self, id: ActorId, weapon: usize, member: Member) -> Result<u32, Reason> {
        let data = &self.setup.data;
        let weapons = &self.unit(id).ok_or(Reason::NoSuchWeapon)?.weapons;
        let weapon = data.weapon(*weapons.get(weapon).ok_or(Reason::NoSuchWeapon)?);
        let layer = self.now.actors[&id].layer;
        attack_ap(data, weapon, layer, member.ap).ok_or(Reason::NotEnoughAp)
    }

    /// Whether an area weapon can fire at a tile, by what the player knows.
    fn can_aim(
        &self,
        player: PlayerId,
        shooter: ActorId,
        weapon: usize,
        at: Tile,
    ) -> Result<(), Reason> {
        let weapons = &self.unit(shooter).ok_or(Reason::NoSuchWeapon)?.weapons;
        let data = &self.setup.data;
        let weapon = data.weapon(*weapons.get(weapon).ok_or(Reason::NoSuchWeapon)?);
        let from = self.now.actors[&shooter].placed();
        aim(data, self.known_board(player), weapon, from, at).map_err(Reason::Attack)?;
        match self.knows_ground(player, at) {
            true => Ok(()),
            false => Err(Reason::NotInSight),
        }
    }

    pub(crate) fn next_action(&mut self) -> ActionNumber {
        let group = self.group_mut();
        group.last_action += 1;
        ActionNumber(group.last_action)
    }

    fn order_move(
        &mut self,
        player: PlayerId,
        id: ActorId,
        route: &[Tile],
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        let board = self.known_board(player);
        let walker = self.walker(board, id, before.used);
        let walker = walker.ok_or(Reason::CannotAct)?;
        let from = self.now.actors[&id].spot();
        walker
            .check(from, route, |spot| self.apparent(player, id, spot))
            .map_err(Reason::Route)?;
        self.travel(player, id, route, None, (1, 1), events);
        Ok(())
    }

    /// Where this unit could touch down on a tile, by what its owner knows.
    pub(crate) fn check_landing(
        &self,
        player: PlayerId,
        id: ActorId,
        tile: Tile,
    ) -> Result<Layer, Reason> {
        let unit = self.unit(id).ok_or(Reason::CannotLand)?;
        if unit.class != MovementClass::Air {
            return Err(Reason::CannotLand);
        }
        let own = |actor: &crate::Actor| actor.owner == Some(player);
        if let Some((_, site)) = self.building_at(tile) {
            let open = site.kind == Kind::Building(Building::Airfield) && own(site) && site.works();
            let free = self.apparent(player, id, Spot::ground(tile)) == Occupant::None;
            let fits = open && free;
            return fits.then_some(Layer::Ground).ok_or(Reason::CannotLand);
        }
        let deck = Spot::new(tile, Layer::Surface);
        let mut actors = self.now.actors.iter();
        let ship = actors.find(|(ship, actor)| {
            own(actor) && actor.spot() == deck && actor.kind.is_unit() && !self.is_fresh(**ship)
        });
        let room = ship.map_or(0, |(&ship, _)| self.unit(ship).map_or(0, |it| it.hangar()));
        let held = self.hangar(tile).filter(|&held| held != id).count();
        let fits =
            unit.can(Ability::LandOnCarrier) && self.aboard(id).is_empty() && held < room as usize;
        fits.then_some(Layer::Aboard).ok_or(Reason::CannotLand)
    }

    /// Aircraft aboard the Carrier on a tile.
    pub(crate) fn hangar(&self, tile: Tile) -> impl Iterator<Item = ActorId> + '_ {
        let deck = Spot::new(tile, Layer::Aboard);
        let actors = self.now.actors.iter();
        actors
            .filter(move |(_, actor)| actor.spot() == deck)
            .map(|(&id, _)| id)
    }

    /// Flies somewhere and lands there, with all the AP left.
    fn order_land(
        &mut self,
        player: PlayerId,
        id: ActorId,
        route: &[Tile],
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        let board = self.known_board(player);
        let walker = self.walker(board, id, before.used);
        let walker = walker.ok_or(Reason::CannotLand)?;
        let from = self.now.actors[&id].spot();
        let (end, _) = walker
            .follow(from, route, |spot| self.apparent(player, id, spot))
            .map_err(Reason::Route)?;
        if end.layer != Layer::Air {
            return Err(Reason::CannotLand);
        }
        let layer = self.check_landing(player, id, end.tile)?;
        self.travel(player, id, route, Some(layer), (before.ap, 1), events);
        Ok(())
    }

    /// Checks a dive or a way up by what the player knows, and returns its AP.
    fn check_depth(&self, player: PlayerId, id: ActorId, to: Layer) -> Result<u32, Reason> {
        let values = &self.setup.data.match_values;
        let (from, cost) = match to {
            Layer::Submerged => (Layer::Surface, values.dive_ap),
            _ => (Layer::Submerged, values.surface_ap),
        };
        let dives = self.unit(id).is_some_and(|unit| unit.can(Ability::Dive));
        let actor = &self.now.actors[&id];
        if !dives || actor.layer != from {
            return Err(Reason::CannotDive);
        }
        match self.apparent(player, id, Spot::new(actor.tile, to)) {
            Occupant::None => Ok(cost),
            _ => Err(Reason::Route(RouteError::StopTaken)),
        }
    }

    fn can_change_depth(&self, player: PlayerId, id: ActorId) -> bool {
        let mut depths = [Layer::Submerged, Layer::Surface].into_iter();
        depths.any(|to| self.check_depth(player, id, to).is_ok())
    }

    fn order_depth(
        &mut self,
        player: PlayerId,
        id: ActorId,
        to: Layer,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        let cost = self.check_depth(player, id, to)?;
        if before.ap < cost {
            return Err(Reason::NotEnoughAp);
        }
        self.travel(player, id, &[], Some(to), (cost, cost), events);
        Ok(())
    }

    /// Follows a checked route on the true board, and then changes the layer where it ends. `ap` is
    /// what it costs if everything goes well, and if someone hidden stops it.
    fn travel(
        &mut self,
        player: PlayerId,
        id: ActorId,
        route: &[Tile],
        change: Option<Layer>,
        ap: (u32, u32),
        events: &mut Vec<Event>,
    ) {
        let before = self.group().members[&id];
        let (from, kind) = (self.now.actors[&id].spot(), self.now.actors[&id].kind);
        let knew = self.known(player).clone();
        let held = self.now.actors[&id].claims;
        let from_seen = self.others_seeing(player, Placed { kind, spot: from });
        let mut seen_so_far: BTreeSet<ActorId> = self.visible_units(player).into_keys().collect();
        let mut used = before.used;
        let mut at = from;
        let mut steps: Vec<Step> = Vec::new();
        let mut contact = None;
        for index in 0..route.len() + usize::from(change.is_some()) {
            let (spot, points) = match route.get(index) {
                Some(&tile) => {
                    // Land cleared unseen is never harder to cross than the land the player knows.
                    let walker = self.walker(&self.now.board, id, used);
                    let walker = walker.expect("checked before");
                    walker.enter(used, at, tile).expect("checked before")
                }
                None => {
                    let layer = change.expect("there is one step more");
                    (Spot::new(at.tile, layer), used)
                }
            };
            // Aircraft meet nobody on the way, only where they would stay.
            let last = index + 1 == route.len() && change.is_none();
            if spot.layer != Layer::Air || last {
                contact = self.enemy_unit_at(player, spot);
                if contact.is_some() {
                    break;
                }
            }
            (at, used) = (spot, points);
            let actor = self.actor_mut(id);
            actor.put(spot);
            actor.claims = false;
            self.look(player);
            let visible = self.visible_units(player);
            let sighted: Vec<ActorId> = visible
                .keys()
                .copied()
                .filter(|&enemy| seen_so_far.insert(enemy))
                .collect();
            self.group_mut().enemies.extend(visible);
            steps.push(Step {
                spot,
                seen: self.others_seeing(player, Placed { kind, spot }),
                sighted,
            });
        }
        let entered: Vec<Spot> = steps.iter().map(|step| step.spot).collect();
        let taken = |spot: Spot| {
            spot.layer != Layer::Aboard
                && (self.own_unit_at(player, id, spot)
                    || self.enemy_unit_at(player, spot).is_some())
        };
        let stop = last_stop(from, &entered, taken);
        self.actor_mut(id).put(stop);
        // Whatever is aboard a Carrier comes along.
        if from.layer == Layer::Surface {
            self.shift_hangar(from.tile, stop.tile, id);
        }
        if let Some(blocker) = contact {
            // Contact shows even a concealed blocker, then ordinary sight decides again.
            let revealed = Known::of(&self.now.actors[&blocker], true);
            self.group_mut().enemies.insert(blocker, revealed.placed());
            let known = &mut self.now.players[player.index()].known;
            known.insert(blocker, revealed);
        }
        self.look(player);

        let cost = match contact {
            None => ap.0,
            Some(_) => ap.1,
        };
        let after = Member {
            ap: before.ap - cost,
            used,
            ..before
        };
        self.group_mut().members.insert(id, after);
        let lock = if steps.iter().any(|step| !step.sighted.is_empty()) {
            Some(Lock::Sighting)
        } else {
            contact.map(|_| Lock::Contact)
        };
        let moved = Moved {
            player,
            action: self.next_action(),
            actor: id,
            kind,
            from,
            from_seen,
            steps,
            contact,
            stop,
            stop_seen: self.others_seeing(player, Placed { kind, spot: stop }),
        };
        self.push(events, EventKind::Moved(moved.clone()));
        self.tell(player, &knew, events);
        self.stand(
            Action {
                number: moved.action,
                actor: id,
                before,
                held,
                lock,
                effect: Effect::Moved(moved),
            },
            events,
        );
    }

    /// Aircraft aboard follow their Carrier.
    pub(crate) fn shift_hangar(&mut self, from: Tile, to: Tile, ship: ActorId) {
        if self.unit(ship).is_none_or(|unit| unit.hangar() == 0) {
            return;
        }
        let aboard: Vec<ActorId> = self.hangar(from).collect();
        for id in aboard {
            self.actor_mut(id).tile = to;
        }
    }

    pub(crate) fn enemy_unit_at(&self, player: PlayerId, spot: Spot) -> Option<ActorId> {
        let mut actors = self.now.actors.iter();
        actors
            .find(|(_, actor)| {
                actor.owner != Some(player) && actor.kind.is_unit() && actor.spot() == spot
            })
            .map(|(&id, _)| id)
    }

    fn order_attack(
        &mut self,
        player: PlayerId,
        id: ActorId,
        weapon: usize,
        target: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        self.damage(player, id, weapon, target, self.known_board(player))?;
        let cost = self.attack_cost(id, weapon, before)?;
        // The land may have been cleared unseen, which never helps the target.
        let damage = self.damage(player, id, weapon, target, &self.now.board);
        let damage = damage.expect("open land stops no shot");
        let weapon = self.unit(id).expect("only units have weapons").weapons[weapon];

        let knew = self.known(player).clone();
        let shooter = self.now.actors[&id].placed();
        let (from, shooter_kind) = (shooter.spot, shooter.kind);
        let hit = &self.now.actors[&target];
        let (at, target_kind) = (hit.spot(), hit.kind);
        let target_owner = hit.owner.expect("neutral buildings are protected");
        let health_left = hit.health.saturating_sub(damage);
        // A direct shot shows its shooter to the defender.
        let mut shooter_seen = self.others_seeing(player, shooter);
        shooter_seen.add(target_owner);
        let mut target_seen = self.others_seeing(player, self.now.actors[&target].placed());
        target_seen.add(target_owner);

        let mut lost = Vec::new();
        if health_left == 0 {
            self.remove(target, &mut lost);
            self.now.players[player.index()].known.remove(&target);
        } else {
            self.actor_mut(target).health = health_left;
        }
        self.look(player);
        let after = Member {
            ap: before.ap - cost,
            attacked: true,
            ..before
        };
        self.group_mut().members.insert(id, after);
        let shot = Attacked {
            player,
            action: self.next_action(),
            shooter: id,
            shooter_kind,
            from,
            shooter_seen,
            weapon,
            target,
            target_kind,
            target_owner,
            at,
            target_seen,
            damage,
            health_left,
        };
        self.push(events, EventKind::Attacked(shot.clone()));
        self.tell(player, &knew, events);
        let held = self.now.actors[&id].claims;
        self.stand(
            Action {
                number: shot.action,
                actor: id,
                before,
                held,
                lock: Some(Lock::Attack),
                effect: Effect::Attacked(shot),
            },
            events,
        );
        // The owner sees the loss before what it paid back.
        events.append(&mut lost);
        Ok(())
    }

    fn order_bombard(
        &mut self,
        player: PlayerId,
        id: ActorId,
        weapon: usize,
        at: Tile,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        self.can_aim(player, id, weapon, at)?;
        let cost = self.attack_cost(id, weapon, before)?;
        let weapon = self.unit(id).expect("only units have weapons").weapons[weapon];

        let knew = self.known(player).clone();
        let shooter = self.now.actors[&id].placed();
        let (from, shooter_kind) = (shooter.spot, shooter.kind);
        let mut at_seen = Players::default();
        for other in self.players().filter(|&other| other != player) {
            if self.really_sees_ground(other, at) {
                at_seen.add(other);
            }
        }
        let hits = self.hits(player, weapon, at);
        let shooter_seen = self.others_seeing(player, shooter);
        let mut lost = Vec::new();
        for hit in &hits {
            if hit.health_left > 0 {
                self.actor_mut(hit.target).health = hit.health_left;
                continue;
            }
            self.remove(hit.target, &mut lost);
            // Nobody hears of a loss they did not see.
            if hit.seen.has(player) {
                let known = &mut self.now.players[player.index()].known;
                known.remove(&hit.target);
            }
        }
        self.look(player);
        // A bomb can hit its own unit too, if it falls close enough.
        if self.group().members.contains_key(&id) {
            let after = Member {
                ap: before.ap - cost,
                attacked: true,
                ..before
            };
            self.group_mut().members.insert(id, after);
        }
        let fired = Bombarded {
            player,
            action: self.next_action(),
            shooter: id,
            shooter_kind,
            from,
            shooter_seen,
            weapon,
            at,
            at_seen,
            hits,
        };
        self.push(events, EventKind::Bombarded(fired.clone()));
        self.tell(player, &knew, events);
        let held = self.actor(id).is_some_and(|actor| actor.claims);
        self.stand(
            Action {
                number: fired.action,
                actor: id,
                before,
                held,
                lock: Some(Lock::Attack),
                effect: Effect::Bombarded(fired),
            },
            events,
        );
        events.append(&mut lost);
        Ok(())
    }

    /// Everything a blast hits, whoever owns it. HQs and neutral buildings are protected.
    fn hits(&self, player: PlayerId, weapon: WeaponId, at: Tile) -> Vec<Hit> {
        let data = &self.setup.data;
        let (weapon, board) = (data.weapon(weapon), &self.now.board);
        let radius = weapon.blast.expect("an area weapon");
        let area: BTreeSet<Tile> = blast_tiles(board, radius, at).collect();
        let actors = self.now.actors.iter();
        let hit = actors.filter(|(_, actor)| area.contains(&actor.tile));
        hit.filter_map(|(&target, actor)| {
            let owner = actor.owner?;
            if actor.kind == Kind::Building(Building::Hq) {
                return None;
            }
            let damage = splash(data, board, weapon, at, actor.placed());
            if damage == 0 {
                return None;
            }
            let mut seen = self.others_seeing(player, actor.placed());
            seen.add(owner);
            let known = self.known(player).get(&target);
            if known.is_some_and(|known| known.visible) {
                seen.add(player);
            }
            Some(Hit {
                target,
                kind: actor.kind,
                owner,
                at: actor.spot(),
                seen,
                damage,
                health_left: actor.health.saturating_sub(damage),
            })
        })
        .collect()
    }

    /// Adds an action to the open group. A permanent one also locks what it needed.
    pub(crate) fn stand(&mut self, action: Action, events: &mut Vec<Event>) {
        let permanent = action.lock.is_some();
        self.group_mut().actions.push(action);
        if permanent {
            let mut locked = self.lock_needed();
            locked.extend(self.group().actions.last().cloned());
            self.release(&locked, events);
        }
    }
}

/// The last spot entered that nobody holds, or the start.
pub(crate) fn last_stop(from: Spot, entered: &[Spot], taken: impl Fn(Spot) -> bool) -> Spot {
    let mut back = entered.iter().rev();
    back.find(|&&spot| !taken(spot)).copied().unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Happens when own units stand between the start and an enemy hidden in trees.
    #[test]
    fn contact_falls_back_past_taken_tiles() {
        let tiles = [1, 2, 3].map(|x| Spot::ground(Tile::new(x, 0)));
        let start = Spot::ground(Tile::new(0, 0));
        assert_eq!(last_stop(start, &tiles, |it| it.tile.x == 3), tiles[1]);
        assert_eq!(last_stop(start, &tiles, |it| it.tile.x > 0), start);
        assert_eq!(last_stop(start, &[], |_| false), start);
    }
}
