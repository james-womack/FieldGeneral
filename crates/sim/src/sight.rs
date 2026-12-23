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
    board::{Board, Tile},
    combat::{detects, line, sees_tile},
    command::{ActorId, Job, PlayerId},
    data::Terrain,
};

use crate::{
    event::{Event, EventKind, Hit, Players, SightChange, WakeCause},
    state::{Action, Actor, Effect, Known, State},
};

impl State {
    pub(crate) fn sight(&self, kind: Kind) -> u32 {
        match kind {
            Kind::Unit(unit) => self.setup.data.unit_values(unit).sight,
            Kind::Building(_) => self.setup.data.match_values.building_sight,
        }
    }

    /// Whether this actor alone sees who is on a tile. A suspended building sees nothing.
    pub(crate) fn detects(&self, actor: &Actor, tile: Tile) -> bool {
        actor.works() && self.detects_from(actor.kind, actor.tile, tile)
    }

    /// The same for an actor of this kind on any tile.
    pub(crate) fn detects_from(&self, kind: Kind, from: Tile, tile: Tile) -> bool {
        let (data, board) = (&self.setup.data, &self.now.board);
        detects(data, board, self.sight(kind), from, tile)
    }

    /// Whether a player sees who is on a tile now, as far as they were shown. Trees show their
    /// ground from farther away, but that never clears a marker.
    pub fn sees(&self, player: PlayerId, tile: Tile) -> bool {
        let fresh = &self.now.players[player.index()].fresh;
        self.scanned(player, tile)
            || self.now.actors.iter().any(|(&id, actor)| {
                actor.owner == Some(player)
                    && self.detects(actor, tile)
                    && !fresh.iter().any(|fresh| fresh.unit == id)
            })
    }

    /// The same with deployed units the player does not know about yet.
    fn really_sees(&self, player: PlayerId, tile: Tile) -> bool {
        let mut actors = self.now.actors.values();
        self.scanned(player, tile)
            || actors.any(|actor| actor.owner == Some(player) && self.detects(actor, tile))
    }

    /// Whether a Radar scan of the open group shows a tile to a player.
    fn scanned(&self, player: PlayerId, tile: Tile) -> bool {
        let group = self
            .now
            .open
            .as_ref()
            .filter(|group| group.player == player);
        let mut actions = group.into_iter().flat_map(|group| &group.actions);
        actions
            .any(|action| matches!(&action.effect, Effect::Scanned(tiles) if tiles.contains(&tile)))
    }

    /// Every tile the player in control sees only because of a scan.
    pub fn scans(&self) -> BTreeSet<Tile> {
        let actions = self.now.open.iter().flat_map(|group| &group.actions);
        let scans = actions.filter_map(|action| match &action.effect {
            Effect::Scanned(tiles) => Some(tiles),
            _ => None,
        });
        scans.flatten().copied().collect()
    }

    /// Whether a player sees the ground of a tile as far as they know the land.
    pub(crate) fn knows_ground(&self, player: PlayerId, tile: Tile) -> bool {
        let (data, board) = (&self.setup.data, self.known_board(player));
        self.scanned(player, tile)
            || self.now.actors.iter().any(|(&id, actor)| {
                actor.owner == Some(player)
                    && actor.works()
                    && !self.is_fresh(id)
                    && sees_tile(data, board, self.sight(actor.kind), actor.tile, tile)
            })
    }

    /// The same on the true land, with deployed units the player does not know about yet.
    pub(crate) fn really_sees_ground(&self, player: PlayerId, tile: Tile) -> bool {
        let (data, board) = (&self.setup.data, &self.now.board);
        let mut actors = self.now.actors.values();
        self.scanned(player, tile)
            || actors.any(|actor| {
                actor.owner == Some(player)
                    && actor.works()
                    && sees_tile(data, board, self.sight(actor.kind), actor.tile, tile)
            })
    }

    /// Whether a player sees the ground of a tile.
    fn sees_ground(&self, player: PlayerId, tile: Tile) -> bool {
        let (data, board) = (&self.setup.data, &self.now.board);
        self.sees(player, tile)
            || self.now.actors.iter().any(|(&id, actor)| {
                actor.owner == Some(player)
                    && actor.works()
                    && !self.is_fresh(id)
                    && sees_tile(data, board, self.sight(actor.kind), actor.tile, tile)
            })
    }

    /// Whether a player sees something only because this cleared tile has no trees any more, which
    /// tells them so.
    fn sees_past(&self, player: PlayerId, cleared: Tile) -> bool {
        let (data, board) = (&self.setup.data, &self.now.board);
        let known = self.known_board(player);
        let mut rock = Board::filled(board.width(), board.height(), Terrain::Plains);
        rock.set_terrain(cleared, Terrain::Mountain);
        let mut actors = self.now.actors.iter().filter(|(id, actor)| {
            actor.owner == Some(player) && actor.works() && !self.is_fresh(**id)
        });
        actors.any(|(_, actor)| {
            let (sight, from) = (self.sight(actor.kind), actor.tile);
            let sees = |board, tile| sees_tile(data, board, sight, from, tile);
            let behind = from.distance(cleared) + 1..=sight;
            !behind.is_empty()
                && board.tiles().any(|(tile, _)| {
                    behind.contains(&from.distance(tile))
                        && line(data, &rock, from, tile).blocked
                        && sees(board, tile)
                        && !sees(known, tile)
                })
        })
    }

    /// Everyone but `player` who is shown a tile now.
    pub(crate) fn others_shown(&self, player: PlayerId, tile: Tile) -> Players {
        let mut seen = Players::default();
        for other in self.players() {
            if other != player && self.sees(other, tile) {
                seen.add(other);
            }
        }
        seen
    }

    /// Tells a player about their deployments, the oldest first, and what those units see.
    pub(crate) fn reveal(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        while !self.now.players[player.index()].fresh.is_empty() {
            self.reveal_one(player, events);
        }
    }

    fn reveal_one(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        let before = self.known(player).clone();
        let fresh = self.now.players[player.index()].fresh.remove(0);
        let deployed = EventKind::Deployed {
            player,
            producer: fresh.producer,
            number: fresh.order,
            unit: fresh.unit,
            kind: fresh.kind,
            tile: fresh.tile,
        };
        self.push(events, deployed);
        self.look(player);
        self.tell(player, &before, events);
    }

    /// Whether what a player sees of an action makes no sense without a unit they do not know
    /// about yet.
    fn needs_news(&self, player: PlayerId, action: &Action) -> bool {
        let fresh = &self.now.players[player.index()].fresh;
        if fresh.is_empty() {
            return false;
        }
        let only_fresh = |seen: Players, tile| seen.has(player) && !self.sees(player, tile);
        match &action.effect {
            Effect::Moved(moved) => {
                only_fresh(moved.from_seen, moved.from)
                    || only_fresh(moved.stop_seen, moved.stop)
                    || moved
                        .steps
                        .iter()
                        .any(|step| only_fresh(step.seen, step.tile))
            }
            Effect::Attacked(shot) if shot.target_owner == player => {
                fresh.iter().any(|fresh| fresh.unit == shot.target)
            }
            Effect::Attacked(shot) => {
                only_fresh(shot.shooter_seen, shot.from) || only_fresh(shot.target_seen, shot.at)
            }
            Effect::Bombarded(fired) => {
                let news = |hit: &Hit| match hit.owner == player {
                    true => fresh.iter().any(|fresh| fresh.unit == hit.target),
                    false => only_fresh(hit.seen, hit.at),
                };
                only_fresh(fired.shooter_seen, fired.from)
                    || fired.at_seen.has(player) && !self.sees_ground(player, fired.at)
                    || fired.hits.iter().any(news)
            }
            Effect::Repaired(repaired) => only_fresh(repaired.seen, repaired.at),
            Effect::Boarded(boarded) => only_fresh(boarded.from_seen, boarded.from),
            Effect::Unloaded(unloaded) => {
                unloaded.contact.is_none() && only_fresh(unloaded.seen, unloaded.tile)
            }
            Effect::Work { .. } | Effect::Claim | Effect::Scanned(_) => false,
        }
    }

    /// Everyone but `player` who sees a tile now.
    pub(crate) fn others_seeing(&self, player: PlayerId, tile: Tile) -> Players {
        let mut seen = Players::default();
        for other in self.players() {
            if other != player && self.really_sees(other, tile) {
                seen.add(other);
            }
        }
        seen
    }

    /// An actor as opponents may know it, before actions that can still be undone.
    fn committed(&self, id: ActorId, actor: &Actor) -> Known {
        let mut known = Known::of(actor, actor.tile, true);
        let actions = self.now.open.iter().flat_map(|group| &group.actions);
        let open = actions.filter(|action| action.lock.is_none()).rev();
        // From the last to the first, so what stood before all of them remains.
        for action in open {
            match &action.effect {
                Effect::Moved(moved) if action.actor == id => {
                    (known.tile, known.claims) = (moved.from, action.held);
                }
                Effect::Repaired(repaired) if repaired.target == id => {
                    known.health -= repaired.amount;
                }
                _ => {}
            }
        }
        known
    }

    /// Updates a player's knowledge from what they see now. Markers on empty tiles in sight go.
    pub(crate) fn look(&mut self, player: PlayerId) {
        let mut known = mem::take(&mut self.now.players[player.index()].known);
        for seen in known.values_mut() {
            seen.visible = false;
            // What it does is only known while it is in sight.
            (seen.claims, seen.working) = (false, false);
        }
        for (&id, actor) in &self.now.actors {
            if actor.owner != Some(player) {
                let seen = self.committed(id, actor);
                if self.sees(player, seen.tile) {
                    known.insert(id, seen);
                }
            }
        }
        known.retain(|_, seen| seen.visible || !self.sees(player, seen.tile));
        let cleared: Vec<Tile> = self
            .now
            .cleared
            .iter()
            .copied()
            .filter(|&tile| self.known_board(player).terrain(tile) != self.now.board.terrain(tile))
            .filter(|&tile| self.sees_ground(player, tile) || self.sees_past(player, tile))
            .collect();
        let this = &mut self.now.players[player.index()];
        for tile in cleared {
            this.board.set_terrain(tile, Terrain::Plains);
        }
        this.known = known;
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
        for other in self.players().filter(|&other| other != player) {
            // A deployment is told before what depends on it, and no other one (M8).
            while actions.iter().any(|action| self.needs_news(other, action)) {
                self.reveal_one(other, events);
            }
        }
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
        let actor = self.now.actors.get(&action.actor);
        let health = actor.map(|actor| actor.health);
        let claims = actor.is_some_and(|actor| actor.claims);
        let working = actor.is_some_and(|actor| actor.job.is_some_and(Job::shows));
        let known = &mut self.now.players[viewer.index()].known;
        let mut place = |id, owner, kind, tile, health| {
            let seen = Known {
                owner: Some(owner),
                kind,
                tile,
                health,
                claims: claims && id == action.actor,
                advanced: false,
                working: working && id == action.actor,
                visible: false,
            };
            known.insert(id, seen);
        };
        match &action.effect {
            Effect::Moved(moved) => {
                // Nobody else moves during a move, so whoever saw the unit leave a tile also saw
                // that tile empty. It leaves no marker, even if the watcher is gone by now.
                let mut steps = moved.steps.iter();
                if moved.stop_seen.has(viewer) {
                    // A blast of its own side may have destroyed it since. That comes next.
                    let health = health.unwrap_or(1);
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
            Effect::Bombarded(fired) => {
                if fired.shooter_seen.has(viewer) {
                    let (shooter, health) = (fired.shooter, health.unwrap_or(1));
                    place(
                        shooter,
                        fired.player,
                        fired.shooter_kind,
                        fired.from,
                        health,
                    );
                }
                let hits = fired.hits.iter();
                let hits = hits.filter(|hit| hit.seen.has(viewer) && hit.owner != viewer);
                let (alive, dead): (Vec<&Hit>, Vec<&Hit>) =
                    hits.partition(|hit| hit.health_left > 0);
                for hit in alive {
                    place(hit.target, hit.owner, hit.kind, hit.at, hit.health_left);
                }
                known.retain(|id, _| dead.iter().all(|hit| hit.target != *id));
            }
            Effect::Boarded(boarded) => {
                if boarded.from_seen.has(viewer) {
                    known.remove(&boarded.passenger);
                }
            }
            Effect::Unloaded(unloaded) => {
                if unloaded.contact.is_none() && unloaded.seen.has(viewer) {
                    let (owner, kind) = (unloaded.player, unloaded.kind);
                    let health = unloaded.health;
                    place(unloaded.passenger, owner, kind, unloaded.tile, health);
                }
            }
            // What changed is still there for everyone who sees it.
            Effect::Work { .. } | Effect::Claim | Effect::Repaired(_) | Effect::Scanned(_) => {}
        }
    }

    /// Ends Rest for actors an action hit, or that newly detected the unit that moved.
    fn wake_resting(&mut self, player: PlayerId, action: &Action, events: &mut Vec<Event>) {
        let mut woken = Vec::new();
        for (&id, actor) in &self.now.actors {
            let Some(owner) = actor.owner else {
                continue;
            };
            if owner == player && !matches!(action.effect, Effect::Bombarded(_)) {
                continue;
            }
            let cause = match &action.effect {
                Effect::Attacked(shot) => (shot.target == id).then_some(WakeCause::Damaged),
                Effect::Bombarded(fired) => {
                    let mut hits = fired.hits.iter();
                    hits.any(|hit| hit.target == id)
                        .then_some(WakeCause::Damaged)
                }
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
                Effect::Unloaded(unloaded) if unloaded.contact.is_none() => self
                    .detects(actor, unloaded.tile)
                    .then_some(WakeCause::Detected(unloaded.passenger)),
                _ => None,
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
