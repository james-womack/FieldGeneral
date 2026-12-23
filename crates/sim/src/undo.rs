//! Undo and what stands in its way (13.13, 13.14).
//!
//! Every check replays the group on the player's own knowledge. A hidden fact never changes a
//! button or a reason.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

use rules::{
    actor::Kind,
    board::Tile,
    combat::sees_tile,
    command::{ActionNumber, ActorId, Lock, Reason},
};

use crate::{
    act::last_stop,
    event::{Bombarded, Event, EventKind, Moved},
    state::{Action, Effect, State},
};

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
                (actor.tile, actor.claims) = (moved.from, action.held);
            }
            // Nothing but AP and money changes before the group ends.
            Effect::Work { paid, .. } => {
                self.now.players[player.index()].ledger.unspend(paid);
            }
            Effect::Claim => {}
            Effect::Repaired(repaired) => {
                self.actor_mut(repaired.target).health -= repaired.amount;
            }
            Effect::Attacked(_) | Effect::Bombarded(_) | Effect::Scanned(_) => {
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
        let mut own: BTreeMap<ActorId, Tile> = self
            .now
            .actors
            .iter()
            .filter(|(_, actor)| actor.owner == Some(group.player) && actor.kind.is_unit())
            .map(|(&id, actor)| (id, actor.tile))
            .collect();
        for action in actions.iter().rev() {
            match &action.effect {
                Effect::Moved(moved) => {
                    own.insert(action.actor, moved.from);
                }
                // Those it destroyed stood there until then.
                Effect::Bombarded(fired) => {
                    let mine = fired.hits.iter();
                    let mine = mine.filter(|hit| hit.owner == group.player && hit.kind.is_unit());
                    own.extend(mine.map(|hit| (hit.target, hit.at)));
                }
                _ => {}
            }
        }

        // Repairs that would do more without the skipped one.
        let fixed = match &actions[skipped].effect {
            Effect::Repaired(repaired) => Some(repaired.target),
            _ => None,
        };
        let mut scanned = BTreeSet::new();
        let mut broken = Vec::new();
        for (index, action) in actions.iter().enumerate() {
            if index == skipped {
                continue;
            }
            let holds = index < skipped
                || action.actor != actions[skipped].actor
                    && match &action.effect {
                        Effect::Moved(moved) => self.same_move(moved, &mut own, &enemies, &scanned),
                        Effect::Attacked(shot) => {
                            fixed != Some(shot.target) && self.spotted(&own, &scanned, shot.at)
                        }
                        // Everyone it hit must stand there as they did.
                        Effect::Bombarded(fired) => {
                            let hit = |id| fired.hits.iter().any(|hit| hit.target == id);
                            !hit(actions[skipped].actor)
                                && !fixed.is_some_and(hit)
                                && self.ground_spotted(&own, &scanned, fired.at)
                                && self.same_hits(fired, &own)
                        }
                        // The limit of the target counts, and so does the way to it.
                        Effect::Repaired(repaired) => {
                            let place = |id| match own.get(&id) {
                                Some(&tile) => tile,
                                None => self.now.actors[&id].tile,
                            };
                            let (from, target) = (place(action.actor), place(repaired.target));
                            (fixed != Some(repaired.target) || !repaired.cut)
                                && target.distance(from) <= 1
                        }
                        // Needs only the tile the unit stands on, or nothing at all.
                        Effect::Work { .. } | Effect::Claim | Effect::Scanned(_) => true,
                    };
            if !holds {
                broken.push(index);
            }
            match &action.effect {
                Effect::Moved(moved) => {
                    own.insert(action.actor, moved.stop);
                }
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
                Effect::Scanned(tiles) => scanned.extend(tiles),
                Effect::Work { .. } | Effect::Claim | Effect::Repaired(_) => {}
            }
        }
        broken
    }

    /// Whether the player sees a tile with their units on these tiles and this much scanned.
    fn spotted(&self, own: &BTreeMap<ActorId, Tile>, scanned: &BTreeSet<Tile>, tile: Tile) -> bool {
        if scanned.contains(&tile) {
            return true;
        }
        self.now.actors.iter().any(|(id, actor)| {
            let at = match actor.kind {
                Kind::Building(_) => (actor.owner == Some(self.group().player) && actor.works())
                    .then_some(actor.tile),
                Kind::Unit(_) => own.get(id).copied(),
            };
            at.is_some_and(|at| self.detects_from(actor.kind, at, tile))
        })
    }

    /// The same for the ground of a tile.
    fn ground_spotted(
        &self,
        own: &BTreeMap<ActorId, Tile>,
        scanned: &BTreeSet<Tile>,
        tile: Tile,
    ) -> bool {
        let player = self.group().player;
        let (data, board) = (&self.setup.data, self.known_board(player));
        let sees = |kind, from| sees_tile(data, board, self.sight(kind), from, tile);
        let mut units = own.iter();
        let mut actors = self.now.actors.values();
        scanned.contains(&tile)
            || units.any(|(id, &at)| self.actor(*id).is_some_and(|it| sees(it.kind, at)))
            || actors.any(|it| {
                it.kind.is_building()
                    && it.owner == Some(player)
                    && it.works()
                    && sees(it.kind, it.tile)
            })
    }

    /// Whether the player's own units in a blast are the ones it hit.
    fn same_hits(&self, fired: &Bombarded, own: &BTreeMap<ActorId, Tile>) -> bool {
        let data = &self.setup.data;
        let radius = data.weapon(fired.weapon).blast.expect("an area weapon");
        let mut hit = fired.hits.iter();
        let mut own = own
            .iter()
            .filter(|(_, tile)| tile.distance(fired.at) <= radius);
        own.all(|(&id, &tile)| hit.clone().any(|hit| (hit.target, hit.at) == (id, tile)))
            && hit.all(|hit| {
                hit.owner != self.group().player || hit.kind.is_building() || {
                    let mut own = own.clone();
                    own.any(|(&id, &tile)| (hit.target, hit.at) == (id, tile))
                }
            })
    }

    /// Whether a move stops on the same tile and sights the same enemies on the same steps.
    fn same_move(
        &self,
        moved: &Moved,
        own: &mut BTreeMap<ActorId, Tile>,
        enemies: &BTreeMap<ActorId, Tile>,
        scanned: &BTreeSet<Tile>,
    ) -> bool {
        let visible = |own: &BTreeMap<ActorId, Tile>| -> Vec<ActorId> {
            let enemies = enemies.iter();
            let seen = enemies.filter(|(_, tile)| self.spotted(own, scanned, **tile));
            seen.map(|(&id, _)| id).collect()
        };
        let mut seen_so_far = visible(own);
        for step in &moved.steps {
            own.insert(moved.actor, step.tile);
            let mut sighted = visible(own);
            sighted.retain(|enemy| !seen_so_far.contains(enemy));
            if sighted != step.sighted {
                return false;
            }
            seen_so_far.extend(sighted);
        }
        let entered: Vec<Tile> = moved.steps.iter().map(|step| step.tile).collect();
        let taken = |tile| own.iter().any(|(&id, &at)| id != moved.actor && at == tile);
        last_stop(moved.from, &entered, taken) == moved.stop
    }
}
