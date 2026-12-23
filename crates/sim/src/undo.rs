//! Undo and what stands in its way (13.13, 13.14).
//!
//! Every check replays the group on the player's own knowledge. A hidden fact never changes a
//! button or a reason.

use alloc::{collections::BTreeMap, vec::Vec};

use rules::{
    actor::Placed,
    board::{Layer, Spot, Tile},
    combat::{can_target, sees_tile},
    command::{ActionNumber, ActorId, Lock, Reason},
    economy::repairs,
};

use crate::{
    act::last_stop,
    event::{Bombarded, Event, EventKind, Moved},
    state::{Action, Actor, Effect, Scan, State},
};

/// Own units by where they stood at one moment of the group. Some may be gone by now.
type Places = BTreeMap<ActorId, Placed>;

impl State {
    /// Why a standing action cannot be undone now.
    pub(crate) fn undo_block(&self, index: usize) -> Option<Reason> {
        let actions = &self.group().actions;
        if let Some(lock) = actions[index].lock {
            return Some(Reason::Locked(lock));
        }
        let broken = self.broken_without(index);
        let first = broken.first()?;
        Some(Reason::NeededBy(actions[*first].number))
    }

    /// Restores the unit exactly. What the player has seen stays seen.
    pub(crate) fn undo(
        &mut self,
        number: ActionNumber,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let mut actions = self.group().actions.iter();
        let index = actions.position(|action| action.number == number);
        let index = index.ok_or(Reason::NoSuchAction)?;
        if let Some(reason) = self.undo_block(index) {
            return Err(reason);
        }
        let action = self.group_mut().actions.remove(index);
        let player = self.group().player;
        let knew = self.known(player).clone();
        match action.effect {
            Effect::Moved(moved) => {
                let actor = self.actor_mut(action.actor);
                actor.put(moved.from);
                actor.claims = action.held;
                if moved.from.layer == Layer::Surface {
                    self.shift_hangar(moved.stop.tile, moved.from.tile, action.actor);
                }
            }
            // Nothing but AP and money changes before the group ends.
            Effect::Work { paid, .. } => {
                self.now.players[player.index()].ledger.unspend(paid);
            }
            Effect::Claim => {}
            Effect::Repaired(repaired) => {
                self.actor_mut(repaired.target).health -= repaired.amount;
            }
            Effect::Attacked(_)
            | Effect::Bombarded(_)
            | Effect::Boarded(_)
            | Effect::Unloaded(_)
            | Effect::Scanned(_) => {
                unreachable!("always locked")
            }
        }
        self.group_mut().members.insert(action.actor, action.before);
        self.look(player);
        let undone = EventKind::Undone {
            player,
            action: number,
            actor: action.actor,
        };
        self.push(events, undone);
        self.tell(player, &knew, events);
        // With this action gone, another may have become the only one a permanent action relies on.
        let locked = self.lock_needed();
        self.release(&locked, events);
        Ok(())
    }

    /// Locks every action that a permanent one needs, directly or through others, and returns the
    /// newly locked ones in order.
    pub(crate) fn lock_needed(&mut self) -> Vec<Action> {
        let mut locked = Vec::new();
        loop {
            let actions = &self.group().actions;
            let needed = (0..actions.len()).find(|&index| {
                actions[index].lock.is_none()
                    && self
                        .broken_without(index)
                        .iter()
                        .any(|&later| actions[later].lock.is_some())
            });
            let Some(index) = needed else {
                break;
            };
            self.group_mut().actions[index].lock = Some(Lock::Needed);
            locked.push(index);
        }
        locked.sort_unstable();
        let actions = &self.group().actions;
        locked.iter().map(|&index| actions[index].clone()).collect()
    }

    /// Later standing actions that would fail or turn out differently without this one.
    fn broken_without(&self, skipped: usize) -> Vec<usize> {
        let group = self.group();
        let actions = &group.actions;
        let mut enemies = group.enemies.clone();
        // Own units where they stood when the group opened.
        let mut own: Places = self
            .now
            .actors
            .iter()
            .filter(|(_, actor)| actor.owner == Some(group.player) && actor.kind.is_unit())
            .map(|(&id, actor)| (id, actor.placed()))
            .collect();
        for action in actions.iter().rev() {
            match &action.effect {
                Effect::Moved(moved) => {
                    self.replay_step(&mut own, moved, moved.stop, moved.from);
                }
                // Those it destroyed stood there until then.
                Effect::Bombarded(fired) => {
                    let mine = fired.hits.iter();
                    let mine = mine.filter(|hit| hit.owner == group.player && hit.kind.is_unit());
                    own.extend(mine.map(|hit| {
                        let (kind, spot) = (hit.kind, hit.at);
                        (hit.target, Placed { kind, spot })
                    }));
                }
                Effect::Boarded(boarded) => {
                    let (kind, spot) = (boarded.kind, Spot::ground(boarded.from));
                    own.insert(boarded.passenger, Placed { kind, spot });
                }
                Effect::Unloaded(unloaded) => {
                    own.remove(&unloaded.passenger);
                }
                _ => {}
            }
        }

        // Repairs that would do more without the skipped one.
        let fixed = match &actions[skipped].effect {
            Effect::Repaired(repaired) => Some(repaired.target),
            _ => None,
        };
        let mut scans = Vec::new();
        let mut broken = Vec::new();
        for (index, action) in actions.iter().enumerate() {
            if index == skipped {
                continue;
            }
            let holds = index < skipped
                || action.actor != actions[skipped].actor
                    && match &action.effect {
                        Effect::Moved(moved) => {
                            !relies_on_ship(moved, &actions[skipped].effect)
                                && self.same_move(moved, &mut own, &enemies, &scans)
                        }
                        Effect::Attacked(shot) => {
                            let (kind, spot) = (shot.target_kind, shot.at);
                            fixed != Some(shot.target)
                                && self.spotted(&own, &scans, Placed { kind, spot })
                        }
                        // Everyone it hit must stand there as they did.
                        Effect::Bombarded(fired) => {
                            let hit = |id| fired.hits.iter().any(|hit| hit.target == id);
                            !hit(actions[skipped].actor)
                                && !fixed.is_some_and(hit)
                                && self.ground_spotted(&own, &scans, fired.at)
                                && self.same_hits(fired, &own)
                        }
                        // The limit of the target counts, and so does the way to it.
                        Effect::Repaired(repaired) => {
                            let place = |id| {
                                let stands = || self.actor(id).map(Actor::placed);
                                own.get(&id).copied().or_else(stands)
                            };
                            let both = place(action.actor).zip(place(repaired.target));
                            (fixed != Some(repaired.target) || !repaired.cut)
                                && both.is_none_or(|(provider, target)| {
                                    repairs(&self.setup.data, provider, target)
                                })
                        }
                        // Whatever either of them did led to this.
                        Effect::Boarded(boarded) => {
                            let two = [boarded.passenger, boarded.craft];
                            !two.contains(&actions[skipped].actor)
                        }
                        Effect::Unloaded(unloaded) => {
                            let mut own = own.values();
                            own.all(|it| it.spot != Spot::ground(unloaded.tile))
                        }
                        // Needs only the tile the unit stands on, or nothing at all.
                        Effect::Work { .. } | Effect::Claim | Effect::Scanned(_) => true,
                    };
            if !holds {
                broken.push(index);
            }
            match &action.effect {
                Effect::Moved(moved) => self.replay_step(&mut own, moved, moved.from, moved.stop),
                Effect::Attacked(shot) => {
                    if shot.health_left == 0 {
                        enemies.remove(&shot.target);
                    }
                }
                Effect::Bombarded(fired) => {
                    for hit in fired.hits.iter().filter(|hit| hit.health_left == 0) {
                        if hit.seen.has(group.player) {
                            enemies.remove(&hit.target);
                        }
                        own.remove(&hit.target);
                    }
                }
                Effect::Boarded(boarded) => {
                    own.remove(&boarded.passenger);
                }
                Effect::Unloaded(unloaded) => {
                    if unloaded.contact.is_none() {
                        let (kind, spot) = (unloaded.kind, Spot::ground(unloaded.tile));
                        own.insert(unloaded.passenger, Placed { kind, spot });
                    }
                }
                Effect::Scanned(scan) => scans.push(scan),
                Effect::Work { .. } | Effect::Claim | Effect::Repaired(_) => {}
            }
        }
        broken
    }

    /// Moves a unit in a replay, and everyone aboard with a Carrier.
    fn replay_step(&self, own: &mut Places, moved: &Moved, from: Spot, to: Spot) {
        let kind = moved.kind;
        let ship = kind.unit().map(|unit| self.setup.data.unit_values(unit));
        if ship.is_some_and(|ship| ship.hangar() > 0) {
            let aboard = Spot::new(from.tile, Layer::Aboard);
            for place in own.values_mut().filter(|place| place.spot == aboard) {
                place.spot.tile = to.tile;
            }
        }
        own.insert(moved.actor, Placed { kind, spot: to });
    }

    /// Whether the player sees someone with their units in these places and these scans.
    fn spotted(&self, own: &Places, scans: &[&Scan], target: Placed) -> bool {
        if scans.iter().any(|scan| scan.shows(target.spot)) {
            return true;
        }
        let mine = self.now.actors.values().filter(|actor| {
            actor.kind.is_building() && actor.owner == Some(self.group().player) && actor.works()
        });
        let mut mine = mine.map(|actor| actor.placed());
        let sees = |eye| self.detects_from(eye, target);
        mine.any(sees) || own.values().copied().any(sees)
    }

    /// The same for the ground of a tile.
    fn ground_spotted(&self, own: &Places, scans: &[&Scan], tile: Tile) -> bool {
        let player = self.group().player;
        let (data, board) = (&self.setup.data, self.known_board(player));
        let sees = |eye| sees_tile(data, board, eye, tile);
        let mut units = own.values().copied();
        let mut actors = self.now.actors.values();
        scans.iter().any(|scan| scan.shows(Spot::ground(tile)))
            || units.any(sees)
            || actors.any(|it| {
                it.kind.is_building() && it.owner == Some(player) && it.works() && sees(it.placed())
            })
    }

    /// Whether the player's own units in a blast are the ones it hit.
    fn same_hits(&self, fired: &Bombarded, own: &Places) -> bool {
        let data = &self.setup.data;
        let weapon = data.weapon(fired.weapon);
        let radius = weapon.blast.expect("an area weapon");
        let mut hit = fired.hits.iter();
        let mut own = own.iter().filter(|(_, it)| {
            it.spot.tile.distance(fired.at) <= radius && can_target(data, weapon, **it)
        });
        own.all(|(&id, it)| hit.clone().any(|hit| (hit.target, hit.at) == (id, it.spot)))
            && hit.all(|hit| {
                hit.owner != self.group().player || hit.kind.is_building() || {
                    let mut own = own.clone();
                    own.any(|(&id, it)| (hit.target, hit.at) == (id, it.spot))
                }
            })
    }

    /// Whether a move stops on the same tile and sights the same enemies on the same steps.
    fn same_move(
        &self,
        moved: &Moved,
        own: &mut Places,
        enemies: &BTreeMap<ActorId, Placed>,
        scans: &[&Scan],
    ) -> bool {
        let visible = |own: &Places| -> Vec<ActorId> {
            let enemies = enemies.iter();
            let seen = enemies.filter(|(_, it)| self.spotted(own, scans, **it));
            seen.map(|(&id, _)| id).collect()
        };
        let mut seen_so_far = visible(own);
        for step in &moved.steps {
            let (kind, spot) = (moved.kind, step.spot);
            own.insert(moved.actor, Placed { kind, spot });
            let mut sighted = visible(own);
            sighted.retain(|enemy| !seen_so_far.contains(enemy));
            if sighted != step.sighted {
                return false;
            }
            seen_so_far.extend(sighted);
        }
        let entered: Vec<Spot> = moved.steps.iter().map(|step| step.spot).collect();
        let taken = |spot: Spot| {
            let mut own = own.iter();
            let mut there = enemies.values();
            match spot.layer {
                // Whoever is aboard already may leave no room.
                Layer::Aboard => {
                    let held = own.filter(|&(&id, it)| id != moved.actor && it.spot == spot);
                    held.count() >= self.most_aboard()
                }
                _ => {
                    own.any(|(&id, it)| id != moved.actor && it.spot == spot)
                        || there.any(|it| it.spot == spot)
                }
            }
        };
        last_stop(moved.from, &entered, taken) == moved.stop
    }

    /// How many aircraft the largest Carrier type holds.
    fn most_aboard(&self) -> usize {
        let units = self.setup.data.units.iter();
        units.map(|unit| unit.hangar()).max().unwrap_or(0) as usize
    }
}

/// Whether an aircraft took off from or landed on a Carrier that only this move brought there.
fn relies_on_ship(moved: &Moved, ship: &Effect) -> bool {
    let Effect::Moved(ship) = ship else {
        return false;
    };
    let mut ends = [moved.from, moved.stop].into_iter();
    ship.stop.layer == Layer::Surface
        && ends.any(|end| end.layer == Layer::Aboard && end.tile == ship.stop.tile)
}
