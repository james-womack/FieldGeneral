//! Occupation and capture of buildings. Both change only when a group ends.

use alloc::vec::Vec;

use rules::{
    actor::Kind,
    command::{ActorId, PlayerId, Reason},
    numbers::delay,
};

use crate::{
    event::{Event, EventKind, Players},
    state::{Action, Actor, Effect, Known, Member, State},
};

impl Actor {
    /// False for a building an enemy unit occupies.
    pub fn works(&self) -> bool {
        self.suspended.is_none()
    }
}

impl State {
    /// The building a unit stands on, if it may capture it. The owner always sees that tile.
    pub(crate) fn capturable(&self, player: PlayerId, id: ActorId) -> Option<ActorId> {
        if !self.unit(id)?.can_capture() {
            return None;
        }
        let tile = self.actor(id)?.tile;
        let mut actors = self.now.actors.iter();
        let (&building, _) = actors.find(|(_, actor)| {
            actor.kind == Kind::Hq && actor.tile == tile && actor.owner != Some(player)
        })?;
        Some(building)
    }

    pub(crate) fn order_capture(
        &mut self,
        player: PlayerId,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        let building = self
            .capturable(player, id)
            .ok_or(Reason::NothingToCapture)?;
        // It spends everything left, so nothing shortens the wait.
        let after = Member { ap: 0, ..before };
        self.group_mut().members.insert(id, after);
        let action = self.next_action();
        let ordered = EventKind::CaptureOrdered {
            player,
            action,
            actor: id,
            building,
        };
        self.push(events, ordered);
        self.stand(
            Action {
                number: action,
                actor: id,
                before,
                lock: None,
                effect: Effect::Capture { building },
            },
            events,
        );
        Ok(())
    }

    /// Commits captures, then occupation, once the group has set its delays.
    pub(crate) fn settle_buildings(&mut self, events: &mut Vec<Event>) {
        let mut before: Vec<_> = self.players().map(|id| self.known(id).clone()).collect();
        let player = self.group().player;
        let members: Vec<ActorId> = self.members().map(|(id, _)| id).collect();
        for id in members {
            let mut left = false;
            let mut target = None;
            for action in &self.group().actions {
                match &action.effect {
                    _ if action.actor != id => {}
                    Effect::Moved(moved) => left |= !moved.steps.is_empty(),
                    Effect::Capture { building } => target = Some(*building),
                    Effect::Attacked(_) => {}
                }
            }
            // Leaving loses the first half, even if the unit came back.
            let started = self.actor_mut(id).capturing.take().filter(|_| !left);
            let Some(building) = target else {
                continue;
            };
            let owner = self.now.actors[&building].owner;
            if started != Some(building) {
                self.actor_mut(id).capturing = Some(building);
                let started = EventKind::CaptureStarted {
                    player,
                    actor: id,
                    building,
                    owner,
                };
                self.push(events, started);
                continue;
            }
            let values = self.setup.data.match_values;
            let wait = delay(
                values.base_cooldown,
                values.building_speed,
                values.building_discount,
                0,
                1,
            );
            let due = self.now.tick + wait;
            let taken = self.actor_mut(building);
            (taken.owner, taken.due) = (Some(player), Some(due));
            (taken.suspended, taken.rest) = (None, false);
            if let Some(loser) = owner {
                // They know it is gone, but not from here who has it.
                let mut known = Known::of(taken, taken.tile, false);
                known.owner = None;
                self.now.players[loser.index()]
                    .known
                    .insert(building, known);
                before[loser.index()].insert(building, known);
            }
            self.push(
                events,
                EventKind::Captured {
                    player,
                    building,
                    from: owner,
                },
            );
        }
        self.settle_occupation(events);
        self.everyone_looks(before, events);
    }

    /// Suspends every building with an enemy unit on it and releases the others.
    pub(crate) fn settle_occupation(&mut self, events: &mut Vec<Event>) {
        let tick = self.now.tick;
        let buildings: Vec<(ActorId, PlayerId)> = self
            .now
            .actors
            .iter()
            .filter(|(_, actor)| actor.kind == Kind::Hq)
            .filter_map(|(&id, actor)| Some((id, actor.owner?)))
            .collect();
        for (building, owner) in buildings {
            let tile = self.now.actors[&building].tile;
            let occupied = self.now.actors.values().any(|actor| {
                actor.kind != Kind::Hq && actor.owner != Some(owner) && actor.tile == tile
            });
            let actor = self.actor_mut(building);
            match (occupied, actor.suspended) {
                (true, None) => {
                    let due = actor
                        .due
                        .take()
                        .expect("a working building has a countdown");
                    actor.suspended = Some(due - tick);
                    actor.rest = false;
                    let mut seen = Players::default();
                    for other in self.players() {
                        if other != owner && self.sees(other, tile) {
                            seen.add(other);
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
                    self.push(events, EventKind::Released { building, owner });
                }
                _ => {}
            }
        }
    }
}
