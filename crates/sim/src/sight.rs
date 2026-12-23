//! What each player sees and remembers.
//!
//! The player in control learns at once. Everyone else learns when an action is committed, from
//! who saw each part when it happened. Until then a moved unit still stands where they last saw it.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use core::mem;

use rules::{
    actor::Kind,
    board::Tile,
    combat::detects,
    command::{ActorId, PlayerId},
};

use crate::{
    event::{Event, EventKind, Players, SightChange, WakeCause},
    setup::Setup,
    state::{Action, Actor, Effect, Known, State},
};

impl State {
    pub(crate) fn sight(&self, kind: Kind) -> u32 {
        match kind {
            Kind::Unit(unit) => self.setup.data.unit_values(unit).sight,
            Kind::Hq => self.setup.data.match_values.building_sight,
        }
    }

    /// Whether this actor alone sees who is on a tile. A suspended building sees nothing.
    pub(crate) fn detects(&self, actor: &Actor, tile: Tile) -> bool {
        actor.works() && self.detects_from(actor.kind, actor.tile, tile)
    }

    /// The same for an actor of this kind on any tile.
    pub(crate) fn detects_from(&self, kind: Kind, from: Tile, tile: Tile) -> bool {
        let Setup { data, board, .. } = &self.setup;
        detects(data, board, self.sight(kind), from, tile)
    }

    /// Whether a player sees who is on a tile now. Trees show their ground from farther away, but
    /// that never clears a marker.
    pub fn sees(&self, player: PlayerId, tile: Tile) -> bool {
        let mut actors = self.now.actors.values();
        actors.any(|actor| actor.owner == Some(player) && self.detects(actor, tile))
    }

    /// Everyone but `player` who sees a tile now.
    pub(crate) fn others_seeing(&self, player: PlayerId, tile: Tile) -> Players {
        let mut seen = Players::default();
        for other in self.players() {
            if other != player && self.sees(other, tile) {
                seen.add(other);
            }
        }
        seen
    }

    /// Where opponents may know an actor to be, before moves that can still be undone.
    fn committed_tile(&self, id: ActorId, actor: &Actor) -> Tile {
        let mut actions = self.now.open.iter().flat_map(|group| &group.actions);
        actions
            .find_map(|action| match &action.effect {
                Effect::Moved(moved) if action.actor == id && action.lock.is_none() => {
                    Some(moved.from)
                }
                _ => None,
            })
            .unwrap_or(actor.tile)
    }

    /// Updates a player's knowledge from what they see now. Markers on empty tiles in sight go.
    pub(crate) fn look(&mut self, player: PlayerId) {
        let mut known = mem::take(&mut self.now.players[player.index()].known);
        for seen in known.values_mut() {
            seen.visible = false;
        }
        for (&id, actor) in &self.now.actors {
            if actor.owner != Some(player) {
                let tile = self.committed_tile(id, actor);
                if self.sees(player, tile) {
                    known.insert(id, Known::of(actor, tile, true));
                }
            }
        }
        known.retain(|_, seen| seen.visible || !self.sees(player, seen.tile));
        self.now.players[player.index()].known = known;
    }

    /// Reports how a player's knowledge changed.
    pub(crate) fn tell(
        &self,
        player: PlayerId,
        before: &BTreeMap<ActorId, Known>,
        events: &mut Vec<Event>,
    ) {
        let after = self.known(player);
        let ids: BTreeSet<ActorId> = before.keys().chain(after.keys()).copied().collect();
        for actor in ids {
            let old = before.get(&actor);
            let change = match after.get(&actor) {
                Some(new) if new.visible => {
                    if old.is_some_and(|old| old.visible && old.owner == new.owner) {
                        continue;
                    }
                    let due = self.now.actors[&actor].due;
                    SightChange::Gained {
                        known: *new,
                        due: due.map(|due| (due - self.now.tick, self.speed(actor))),
                    }
                }
                Some(marker) if old != Some(marker) => SightChange::Lost {
                    marker: Some(*marker),
                },
                Some(_) => continue,
                // Captured, so it is no enemy any more.
                None if self
                    .actor(actor)
                    .is_some_and(|now| now.owner == Some(player)) =>
                {
                    continue;
                }
                None if old.is_some_and(|old| old.visible) => SightChange::Lost { marker: None },
                None => SightChange::Cleared,
            };
            self.push(
                events,
                EventKind::Sight {
                    player,
                    actor,
                    change,
                },
            );
        }
    }

    /// Shows newly permanent actions to every opponent, in the order they happened.
    pub(crate) fn release(&mut self, actions: &[Action], events: &mut Vec<Event>) {
        if actions.is_empty() {
            return;
        }
        let player = self.group().player;
        for action in actions {
            let action = action.number;
            self.push(events, EventKind::Committed { player, action });
        }
        for other in self.players().filter(|&other| other != player) {
            let before = self.known(other).clone();
            for action in actions {
                self.learn(other, action);
            }
            self.look(other);
            self.tell(other, &before, events);
        }
        for action in actions {
            self.wake_resting(player, action, events);
        }
    }

    /// Adds what one opponent saw of an action at the time.
    fn learn(&mut self, viewer: PlayerId, action: &Action) {
        let health = self.now.actors.get(&action.actor).map(|actor| actor.health);
        let known = &mut self.now.players[viewer.index()].known;
        let mut place = |id, owner, kind, tile, health| {
            let visible = false;
            let seen = Known {
                owner: Some(owner),
                kind,
                tile,
                health,
                visible,
            };
            known.insert(id, seen);
        };
        match &action.effect {
            Effect::Moved(moved) => {
                // Nobody else moves during a move, so whoever saw the unit leave a tile also saw
                // that tile empty. It leaves no marker, even if the watcher is gone by now.
                let mut steps = moved.steps.iter();
                if moved.stop_seen.has(viewer) {
                    let health = health.expect("nothing hits a unit in its own group");
                    place(moved.actor, moved.player, moved.kind, moved.stop, health);
                } else if moved.from_seen.has(viewer) || steps.any(|step| step.seen.has(viewer)) {
                    known.remove(&moved.actor);
                }
            }
            Effect::Attacked(shot) => {
                if shot.shooter_seen.has(viewer) {
                    let health = health.expect("nothing hits a unit in its own group");
                    place(
                        shot.shooter,
                        shot.player,
                        shot.shooter_kind,
                        shot.from,
                        health,
                    );
                }
                if shot.target_seen.has(viewer) && shot.target_owner != viewer {
                    if shot.health_left > 0 {
                        let (owner, kind) = (shot.target_owner, shot.target_kind);
                        place(shot.target, owner, kind, shot.at, shot.health_left);
                    } else {
                        known.remove(&shot.target);
                    }
                }
            }
            Effect::Capture { .. } => {}
        }
    }

    /// Ends Rest for actors an action hit, or that newly detected the unit that moved.
    fn wake_resting(&mut self, player: PlayerId, action: &Action, events: &mut Vec<Event>) {
        let mut woken = Vec::new();
        for (&id, actor) in &self.now.actors {
            let Some(owner) = actor.owner.filter(|&owner| owner != player) else {
                continue;
            };
            let cause = match &action.effect {
                Effect::Attacked(shot) => (shot.target == id).then_some(WakeCause::Damaged),
                Effect::Moved(moved) => {
                    let steps = moved.steps.iter().map(|step| step.tile);
                    let mut before = self.detects(actor, moved.from);
                    let enters = steps.chain([moved.stop]).any(|tile| {
                        let now = self.detects(actor, tile);
                        let new = now && !before;
                        before = now;
                        new
                    });
                    (enters && !actor.detected.contains(&moved.actor))
                        .then_some(WakeCause::Detected(moved.actor))
                }
                Effect::Capture { .. } => None,
            };
            if actor.rest
                && let Some(cause) = cause
            {
                woken.push((owner, id, cause));
            }
        }
        for (player, actor, cause) in woken {
            self.actor_mut(actor).rest = false;
            let woke = EventKind::Woke {
                player,
                actor,
                cause,
            };
            self.push(events, woke);
        }
    }
}
