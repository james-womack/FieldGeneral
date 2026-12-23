//! Checking and carrying out commands (13.6).
//!
//! Every check here uses only what the player knows, so a rejection reveals nothing. The true board
//! decides what happens afterwards, and a hidden blocker ends a move in contact.

use alloc::{collections::BTreeSet, vec::Vec};

use rules::{
    actor::{Kind, Opening},
    board::{Board, Tile},
    combat::{Body, aim, blast_tiles, shot, splash},
    command::{ActionNumber, ActorId, Command, GroupOrder, Lock, Order, PlayerId, Reason},
    data::{Building, WeaponId},
    numbers::Quarters,
    route::{Occupant, Walker},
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

    /// What the player knows to stand on a tile, besides the moving unit itself.
    pub(crate) fn apparent(&self, player: PlayerId, mover: ActorId, tile: Tile) -> Occupant {
        if self.own_unit_at(player, mover, tile) {
            return Occupant::Friend;
        }
        let mut known = self.known(player).values();
        match known.any(|seen| seen.visible && seen.kind.is_unit() && seen.tile == tile) {
            true => Occupant::Enemy,
            false => Occupant::None,
        }
    }

    fn own_unit_at(&self, player: PlayerId, except: ActorId, tile: Tile) -> bool {
        self.now.actors.iter().any(|(&id, actor)| {
            id != except
                && actor.owner == Some(player)
                && actor.kind.is_unit()
                && actor.tile == tile
        })
    }

    /// A unit about to move over this land, the true one or what its owner knows.
    fn walker<'a>(&'a self, board: &'a Board, id: ActorId, used: Quarters) -> Option<Walker<'a>> {
        let unit = self.unit(id)?;
        Some(Walker {
            data: &self.setup.data,
            board,
            class: unit.class,
            allowance: unit.movement,
            used,
        })
    }

    /// The opening check: whether anything seems possible to the owner.
    pub(crate) fn can_act(&self, player: PlayerId, id: ActorId) -> bool {
        let actor = &self.now.actors[&id];
        if self.can_repair(player, id) || self.can_transfer(player, id) {
            return true;
        }
        let board = self.known_board(player);
        let Some(walker) = self.walker(board, id, Quarters::default()) else {
            return self.can_manage(player, id);
        };
        let weapons = 0..self.unit(id).map_or(0, |unit| unit.weapons.len());
        self.can_claim(id)
            || self.can_work(player, id)
            || walker.can_move(actor.tile, |tile| self.apparent(player, id, tile))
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
        let body = match seen.kind {
            Kind::Unit(unit) => Body::Unit(data.unit_values(unit)),
            Kind::Building(Building::Hq) => return Err(Reason::Indestructible),
            Kind::Building(_) if seen.owner.is_none() => return Err(Reason::Indestructible),
            Kind::Building(_) => Body::Building,
        };
        let from = self.now.actors[&shooter].tile;
        shot(data, board, weapon, body, from, seen.tile).map_err(Reason::Attack)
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
        let from = self.now.actors[&shooter].tile;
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
        let from = self.now.actors[&id].tile;
        walker
            .check(from, route, |tile| self.apparent(player, id, tile))
            .map_err(Reason::Route)?;

        // From here on the true board decides.
        let knew = self.known(player).clone();
        let held = self.now.actors[&id].claims;
        let from_seen = self.others_seeing(player, from);
        let mut seen_so_far: BTreeSet<ActorId> = self.visible_units(player).into_keys().collect();
        let mut used = before.used;
        let mut steps: Vec<Step> = Vec::new();
        let mut contact = None;
        for &tile in route {
            contact = self.enemy_unit_at(player, tile);
            if contact.is_some() {
                break;
            }
            // Land cleared unseen is never harder to cross than the land the player knows.
            let walker = self.walker(&self.now.board, id, used);
            let walker = walker.expect("checked above");
            used = walker.enter(used, tile).expect("checked above");
            let actor = self.actor_mut(id);
            (actor.tile, actor.claims) = (tile, false);
            self.look(player);
            let visible = self.visible_units(player);
            let sighted: Vec<ActorId> = visible
                .keys()
                .copied()
                .filter(|&enemy| seen_so_far.insert(enemy))
                .collect();
            self.group_mut().enemies.extend(visible);
            steps.push(Step {
                tile,
                seen: self.others_seeing(player, tile),
                sighted,
            });
        }
        let entered: Vec<Tile> = steps.iter().map(|step| step.tile).collect();
        let stop = last_stop(from, &entered, |tile| self.own_unit_at(player, id, tile));
        self.actor_mut(id).tile = stop;
        if let Some(blocker) = contact {
            // Contact shows even a concealed blocker, then ordinary sight decides again.
            let actor = &self.now.actors[&blocker];
            let revealed = Known::of(actor, actor.tile, true);
            self.group_mut().enemies.insert(blocker, revealed.tile);
            let known = &mut self.now.players[player.index()].known;
            known.insert(blocker, revealed);
        }
        self.look(player);

        let after = Member {
            ap: before.ap - 1,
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
            kind: self.now.actors[&id].kind,
            from,
            from_seen,
            steps,
            contact,
            stop,
            stop_seen: self.others_seeing(player, stop),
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
        Ok(())
    }

    pub(crate) fn enemy_unit_at(&self, player: PlayerId, tile: Tile) -> Option<ActorId> {
        let mut actors = self.now.actors.iter();
        actors
            .find(|(_, actor)| {
                actor.owner != Some(player) && actor.kind.is_unit() && actor.tile == tile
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
        // The land may have been cleared unseen, which never helps the target.
        let damage = self.damage(player, id, weapon, target, &self.now.board);
        let damage = damage.expect("open land stops no shot");
        let weapon = self.unit(id).expect("only units have weapons").weapons[weapon];

        let knew = self.known(player).clone();
        let (from, shooter_kind) = (self.now.actors[&id].tile, self.now.actors[&id].kind);
        let hit = &self.now.actors[&target];
        let (at, target_kind) = (hit.tile, hit.kind);
        let target_owner = hit.owner.expect("neutral buildings are protected");
        let health_left = hit.health.saturating_sub(damage);
        // A direct shot shows its shooter to the defender.
        let mut shooter_seen = self.others_seeing(player, from);
        shooter_seen.add(target_owner);
        let mut target_seen = self.others_seeing(player, at);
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
            ap: before.ap - 1,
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
        let weapon = self.unit(id).expect("only units have weapons").weapons[weapon];

        let knew = self.known(player).clone();
        let (from, shooter_kind) = (self.now.actors[&id].tile, self.now.actors[&id].kind);
        let mut at_seen = Players::default();
        for other in self.players().filter(|&other| other != player) {
            if self.really_sees_ground(other, at) {
                at_seen.add(other);
            }
        }
        let hits = self.hits(player, weapon, at);
        let shooter_seen = self.others_seeing(player, from);
        let mut lost = Vec::new();
        for hit in &hits {
            if hit.health_left > 0 {
                self.actor_mut(hit.target).health = hit.health_left;
                continue;
            }
            self.remove(hit.target, &mut lost);
            self.group_mut().members.remove(&hit.target);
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
                ap: before.ap - 1,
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
            let body = match actor.kind {
                Kind::Unit(unit) => Body::Unit(data.unit_values(unit)),
                Kind::Building(Building::Hq) => return None,
                Kind::Building(_) => Body::Building,
            };
            let damage = splash(data, board, weapon, body, at, actor.tile);
            if damage == 0 {
                return None;
            }
            let mut seen = self.others_seeing(player, actor.tile);
            seen.add(owner);
            let known = self.known(player).get(&target);
            if known.is_some_and(|known| known.visible) {
                seen.add(player);
            }
            Some(Hit {
                target,
                kind: actor.kind,
                owner,
                at: actor.tile,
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

/// The last tile entered that no own unit holds, or the start.
pub(crate) fn last_stop(from: Tile, entered: &[Tile], taken: impl Fn(Tile) -> bool) -> Tile {
    let mut back = entered.iter().rev();
    back.find(|&&tile| !taken(tile)).copied().unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Happens when own units stand between the start and an enemy hidden in trees.
    #[test]
    fn contact_falls_back_past_taken_tiles() {
        let tiles = [1, 2, 3].map(|x| Tile::new(x, 0));
        let start = Tile::new(0, 0);
        assert_eq!(last_stop(start, &tiles, |tile| tile.x == 3), tiles[1]);
        assert_eq!(last_stop(start, &tiles, |tile| tile.x > 0), start);
        assert_eq!(last_stop(start, &[], |_| false), start);
    }
}
