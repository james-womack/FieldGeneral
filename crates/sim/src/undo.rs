//! Undo and what stands in its way (13.13, 13.14).
//!
//! Every check replays the group on the player's own knowledge. A hidden fact never changes a
//! button or a reason.

use alloc::{collections::BTreeMap, vec::Vec};

use rules::{
    actor::Kind,
    board::Tile,
    combat::in_sight,
    command::{ActionNumber, ActorId, Lock, Reason},
};

use crate::{
    act::last_stop,
    event::{Event, EventKind, Moved},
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
            Effect::Moved(moved) => self.actor_mut(action.actor).tile = moved.from,
            // Nothing but AP changes before the group ends.
            Effect::Capture { .. } => {}
            Effect::Attacked(_) => unreachable!("attacks are always locked"),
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
            .filter(|(_, actor)| actor.owner == Some(group.player) && actor.kind != Kind::Hq)
            .map(|(&id, actor)| (id, actor.tile))
            .collect();
        for action in actions.iter().rev() {
            if let Effect::Moved(moved) = &action.effect {
                own.insert(action.actor, moved.from);
            }
        }

        let mut broken = Vec::new();
        for (index, action) in actions.iter().enumerate() {
            if index == skipped {
                continue;
            }
            let holds = index < skipped
                || action.actor != actions[skipped].actor
                    && match &action.effect {
                        Effect::Moved(moved) => self.same_move(moved, &mut own, &enemies),
                        Effect::Attacked(shot) => self.spotted(&own, shot.at),
                        // Needs only the tile the unit stands on.
                        Effect::Capture { .. } => true,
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
                Effect::Capture { .. } => {}
            }
        }
        broken
    }

    /// Whether the player sees a tile with their units on these tiles.
    fn spotted(&self, own: &BTreeMap<ActorId, Tile>, tile: Tile) -> bool {
        self.now.actors.iter().any(|(id, actor)| {
            let at = match actor.kind {
                Kind::Hq => (actor.owner == Some(self.group().player) && actor.works())
                    .then_some(actor.tile),
                Kind::Unit(_) => own.get(id).copied(),
            };
            at.is_some_and(|at| in_sight(self.sight(actor.kind), at, tile))
        })
    }

    /// Whether a move stops on the same tile and sights the same enemies on the same steps.
    fn same_move(
        &self,
        moved: &Moved,
        own: &mut BTreeMap<ActorId, Tile>,
        enemies: &BTreeMap<ActorId, Tile>,
    ) -> bool {
        let visible = |own: &BTreeMap<ActorId, Tile>| -> Vec<ActorId> {
            let seen = enemies.iter().filter(|(_, tile)| self.spotted(own, **tile));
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
