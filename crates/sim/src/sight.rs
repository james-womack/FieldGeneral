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
    actor::Placed,
    board::{Board, Layer, Spot, Tile},
    combat::{detects, line, radar_shows, sees_tile, sight},
    command::{ActorId, Job, PlayerId},
    data::Terrain,
};

use crate::{
    event::{Event, EventKind, Hit, Players, SightChange, WakeCause},
    state::{Action, Actor, Effect, Known, Scan, State},
};

impl State {
    /// Whether this actor alone sees someone. A suspended building sees nothing.
    pub(crate) fn detects(&self, actor: &Actor, target: Placed) -> bool {
        actor.works() && self.detects_from(actor.placed(), target)
    }

    /// The same for an eye anywhere.
    pub(crate) fn detects_from(&self, eye: Placed, target: Placed) -> bool {
        detects(&self.setup.data, &self.now.board, eye, target)
    }

    /// Whether a player sees someone who is or would be there now, as far as they were shown. Trees
    /// show their ground from farther away, but that never clears a marker.
    pub fn sees(&self, player: PlayerId, target: Placed) -> bool {
        self.scanned(player, target.spot)
            || self.now.actors.iter().any(|(&id, actor)| {
                actor.owner == Some(player) && self.detects(actor, target) && !self.is_fresh(id)
            })
    }

    /// The same with deployed units the player does not know about yet.
    fn really_sees(&self, player: PlayerId, target: Placed) -> bool {
        let mut actors = self.now.actors.values();
        self.scanned(player, target.spot)
            || actors.any(|actor| actor.owner == Some(player) && self.detects(actor, target))
    }

    /// Scans of the open group, if it is this player's.
    fn scans_of(&self, player: PlayerId) -> impl Iterator<Item = &Scan> {
        let group = self.now.open.iter();
        let group = group.filter(move |group| group.player == player);
        let actions = group.flat_map(|group| &group.actions);
        actions.filter_map(|action| match &action.effect {
            Effect::Scanned(scan) => Some(scan),
            _ => None,
        })
    }

    /// Whether a scan of the open group shows a player who is there.
    fn scanned(&self, player: PlayerId, spot: Spot) -> bool {
        self.scans_of(player).any(|scan| scan.shows(spot))
    }

    /// Every tile that Radar scans, or sonar scans, show the player in control.
    pub fn scans(&self, sonar: bool) -> BTreeSet<Tile> {
        let player = self.now.open.as_ref().map(|group| group.player);
        let scans = player.into_iter().flat_map(|player| self.scans_of(player));
        let scans = scans.filter(|scan| scan.sonar == sonar);
        scans.flat_map(|scan| &scan.tiles).copied().collect()
    }

    /// Whether a player sees the ground of a tile as far as they know the land.
    pub(crate) fn knows_ground(&self, player: PlayerId, tile: Tile) -> bool {
        self.sees_ground_on(self.known_board(player), player, tile)
    }

    /// Whether a player sees the ground of a tile.
    fn sees_ground(&self, player: PlayerId, tile: Tile) -> bool {
        self.sees_ground_on(&self.now.board, player, tile)
    }

    fn sees_ground_on(&self, board: &Board, player: PlayerId, tile: Tile) -> bool {
        let data = &self.setup.data;
        self.scanned(player, Spot::ground(tile))
            || self.now.actors.iter().any(|(&id, actor)| {
                actor.owner == Some(player)
                    && actor.works()
                    && !self.is_fresh(id)
                    && sees_tile(data, board, actor.placed(), tile)
            })
    }

    /// The same on the true land, with deployed units the player does not know about yet.
    pub(crate) fn really_sees_ground(&self, player: PlayerId, tile: Tile) -> bool {
        let (data, board) = (&self.setup.data, &self.now.board);
        let mut actors = self.now.actors.values();
        self.scanned(player, Spot::ground(tile))
            || actors.any(|actor| {
                actor.owner == Some(player)
                    && actor.works()
                    && sees_tile(data, board, actor.placed(), tile)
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
            let eye = actor.placed();
            let Some(sight) = sight(data, eye) else {
                return false;
            };
            let from = eye.spot.tile;
            let sees = |board, tile| sees_tile(data, board, eye, tile);
            let behind = from.distance(cleared) + 1..=sight;
            !behind.is_empty()
                && board.tiles().any(|(tile, _)| {
                    behind.contains(&from.distance(tile))
                        && line(data, &rock, eye.spot, Spot::ground(tile)).blocked
                        && sees(board, tile)
                        && !sees(known, tile)
                })
        })
    }

    /// Everyone but `player` who is shown someone there now.
    pub(crate) fn others_shown(&self, player: PlayerId, target: Placed) -> Players {
        let mut seen = Players::default();
        for other in self.players() {
            if other != player && self.sees(other, target) {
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
            spot: fresh.spot,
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
        let only_fresh = |seen: Players, kind, spot| {
            seen.has(player) && !self.sees(player, Placed { kind, spot })
        };
        match &action.effect {
            Effect::Moved(moved) => {
                only_fresh(moved.from_seen, moved.kind, moved.from)
                    || only_fresh(moved.stop_seen, moved.kind, moved.stop)
                    || moved
                        .steps
                        .iter()
                        .any(|step| only_fresh(step.seen, moved.kind, step.spot))
            }
            Effect::Attacked(shot) if shot.target_owner == player => {
                fresh.iter().any(|fresh| fresh.unit == shot.target)
            }
            Effect::Attacked(shot) => {
                only_fresh(shot.shooter_seen, shot.shooter_kind, shot.from)
                    || only_fresh(shot.target_seen, shot.target_kind, shot.at)
            }
            Effect::Bombarded(fired) => {
                let news = |hit: &Hit| match hit.owner == player {
                    true => fresh.iter().any(|fresh| fresh.unit == hit.target),
                    false => only_fresh(hit.seen, hit.kind, hit.at),
                };
                only_fresh(fired.shooter_seen, fired.shooter_kind, fired.from)
                    || fired.at_seen.has(player) && !self.sees_ground(player, fired.at)
                    || fired.hits.iter().any(news)
            }
            Effect::Repaired(it) => only_fresh(it.seen, it.target_kind, it.at),
            Effect::Boarded(it) => only_fresh(it.from_seen, it.kind, Spot::ground(it.from)),
            Effect::Unloaded(it) => {
                it.contact.is_none() && only_fresh(it.seen, it.kind, Spot::ground(it.tile))
            }
            Effect::Work { .. } | Effect::Claim | Effect::Scanned(_) => false,
        }
    }

    /// Everyone but `player` who sees someone there now.
    pub(crate) fn others_seeing(&self, player: PlayerId, target: Placed) -> Players {
        let mut seen = Players::default();
        for other in self.players() {
            if other != player && self.really_sees(other, target) {
                seen.add(other);
            }
        }
        seen
    }

    /// An actor as opponents may know it, before actions that can still be undone.
    fn committed(&self, id: ActorId, actor: &Actor) -> Known {
        let mut known = Known::of(actor, true);
        let actions = self.now.open.iter().flat_map(|group| &group.actions);
        let open = actions.filter(|action| action.lock.is_none()).rev();
        // From the last to the first, so what stood before all of them remains.
        for action in open {
            match &action.effect {
                Effect::Moved(moved) if action.actor == id => {
                    (known.tile, known.layer) = (moved.from.tile, moved.from.layer);
                    known.claims = action.held;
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
                if self.sees(player, seen.placed()) {
                    known.insert(id, seen);
                }
            }
        }
        known.retain(|_, seen| seen.visible || !self.sees(player, seen.placed()));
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
        let owner = actor.and_then(|actor| actor.owner);
        let claims = actor.is_some_and(|actor| actor.claims);
        let working = actor.is_some_and(|actor| actor.job.is_some_and(Job::shows));
        let known = &mut self.now.players[viewer.index()].known;
        let mut place = |id, owner, kind, spot: Spot, health| {
            let seen = Known {
                owner: Some(owner),
                kind,
                tile: spot.tile,
                layer: spot.layer,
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
                    let spot = Spot::ground(unloaded.tile);
                    place(unloaded.passenger, owner, kind, spot, health);
                }
            }
            // A submarine that sonar finds hears where it came from.
            Effect::Scanned(scan) => {
                if let (true, Some(owner)) = (scan.heard.has(viewer), owner) {
                    let Placed { kind, spot } = scan.from;
                    place(action.actor, owner, kind, spot, health.unwrap_or(1));
                }
            }
            // What changed is still there for everyone who sees it.
            Effect::Work { .. } | Effect::Claim | Effect::Repaired(_) => {}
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
                    let steps = moved.steps.iter().map(|step| step.spot);
                    let kind = moved.kind;
                    let sees = |spot| self.detects(actor, Placed { kind, spot });
                    let mut before = sees(moved.from);
                    let enters = steps.chain([moved.stop]).any(|spot| {
                        let now = sees(spot);
                        let new = now && !before;
                        before = now;
                        new
                    });
                    (enters && !actor.detected.contains(&moved.actor))
                        .then_some(WakeCause::Detected(moved.actor))
                }
                Effect::Unloaded(unloaded) if unloaded.contact.is_none() => {
                    let kind = unloaded.kind;
                    let spot = Spot::ground(unloaded.tile);
                    self.detects(actor, Placed { kind, spot })
                        .then_some(WakeCause::Detected(unloaded.passenger))
                }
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

impl Scan {
    pub(crate) fn shows(&self, spot: Spot) -> bool {
        let reached = match self.sonar {
            true => spot.layer == Layer::Submerged,
            false => radar_shows(spot.layer),
        };
        reached && self.tiles.contains(&spot.tile)
    }
}
