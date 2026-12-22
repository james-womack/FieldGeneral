//! Ticks, groups, delays and results (13.8, 13.14).

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use core::cmp::Reverse;

use rules::{
    actor::{Kind, Opening, Outcome},
    command::{ActorId, GroupNumber, Lock, PlayerId},
    numbers::{Quarters, delay},
};

use crate::{
    event::{ClosedBy, Due, Event, EventKind},
    state::{Group, Known, Member, State},
};

/// Order of actors with equal tick and speed, lowest first (13.9). It depends on nothing else, so
/// another actor never changes it.
pub fn priority(seed: &[u8; 32], tick: u32, actor: ActorId) -> [u8; 32] {
    let (tag, tile) = match actor {
        ActorId::StartUnit(tile) => (0, tile),
        ActorId::StartBuilding(tile) => (1, tile),
    };
    let mut hasher = blake3::Hasher::new_keyed(seed);
    hasher.update(&tick.to_le_bytes());
    hasher.update(&[tag, tile.x, tile.y]);
    *hasher.finalize().as_bytes()
}

impl State {
    /// Plays until a group needs input or the match ends.
    ///
    /// This always stops. On open ground some unit can act: one beside a free tile can step there,
    /// and on a full board two enemies stand side by side. Rest is ignored after a while, and
    /// a player without units is out.
    pub(crate) fn advance(&mut self, events: &mut Vec<Event>) {
        while self.now.outcome.is_none() && self.now.open.is_none() {
            let due = self.now.actors.values().filter_map(|actor| actor.due);
            let next = due.min().expect("two players still have units");
            if next > self.now.tick {
                if self.setup.tick_limit.is_some_and(|limit| next > limit) {
                    self.end(Outcome::TickLimit, events);
                    return;
                }
                self.now.tick = next;
            }
            self.start_group(events);
        }
    }

    /// Actors with a due tick in order: tick, speed, seeded priority, then ID.
    fn in_order(&self) -> Vec<ActorId> {
        let mut order: Vec<_> = self
            .now
            .actors
            .iter()
            .filter_map(|(&id, actor)| {
                let due = actor.due?;
                let tie = priority(&self.setup.seed, due, id);
                Some((due, Reverse(self.speed(id)), tie, id))
            })
            .collect();
        order.sort_unstable();
        order.into_iter().map(|(.., id)| id).collect()
    }

    /// Starts the first group due on this tick, and closes it at once if nobody in it acts.
    fn start_group(&mut self, events: &mut Vec<Event>) {
        let tick = self.now.tick;
        let owner = |id: &ActorId| self.now.actors[id].owner;
        let order: Vec<ActorId> = self
            .in_order()
            .into_iter()
            .take_while(|id| self.now.actors[id].due == Some(tick))
            .collect();
        let player = owner(&order[0]).expect("only owned actors are due");
        // An opponent in between ends the group only if the player sees it (B9).
        let ids: Vec<ActorId> = order
            .into_iter()
            .take_while(|id| {
                owner(id) == Some(player)
                    || !self.known(player).get(id).is_some_and(|seen| seen.visible)
            })
            .filter(|id| owner(id) == Some(player))
            .collect();

        let this = &mut self.now.players[player.index()];
        this.groups += 1;
        let number = GroupNumber(this.groups);
        let ignore_rest = tick - this.last_playable >= self.setup.data.match_values.rest_limit;

        let mut members = BTreeMap::new();
        let mut openings = Vec::new();
        for id in ids {
            let opening = match (self.can_act(player, id), self.now.actors[&id].rest) {
                (false, _) => Opening::Skipped,
                (true, true) => Opening::Resting,
                (true, false) => Opening::CanAct,
            };
            openings.push((id, opening));
            let member = Member {
                opening,
                ap: self.full_ap(id),
                used: Quarters::default(),
                attacked: false,
            };
            members.insert(id, member);
        }
        let playable = openings.iter().any(|(_, opening)| match opening {
            Opening::CanAct => true,
            Opening::Resting => ignore_rest,
            Opening::Skipped => false,
        });

        // Opponents get no cue for a group that closes at once, or for members that skip or rest.
        for viewer in self.players() {
            let sees_activation = playable
                && openings.iter().any(|(id, opening)| {
                    let known = self.known(viewer).get(id);
                    *opening == Opening::CanAct && known.is_some_and(|seen| seen.visible)
                });
            if viewer == player || sees_activation {
                self.push(events, self.forecast(viewer));
            }
        }
        let opened = EventKind::Opened {
            player,
            group: number,
            playable,
            members: openings,
        };
        self.push(events, opened);

        self.now.open = Some(Group {
            player,
            number,
            members,
            actions: Vec::new(),
            last_action: 0,
            enemies: self.visible_units(player),
        });
        if playable {
            self.now.players[player.index()].last_playable = tick;
        } else {
            self.finish_group(events);
        }
    }

    /// Enemy units a player sees.
    pub(crate) fn visible_units(&self, player: PlayerId) -> BTreeMap<ActorId, rules::board::Tile> {
        let known = self.known(player).iter();
        known
            .filter(|(_, seen)| seen.visible && seen.kind != Kind::Hq)
            .map(|(&id, seen)| (id, seen.tile))
            .collect()
    }

    fn forecast(&self, player: PlayerId) -> EventKind {
        let entries = self
            .in_order()
            .into_iter()
            .filter_map(|id| {
                let actor = &self.now.actors[&id];
                let owner = actor.owner?;
                let visible =
                    owner == player || self.known(player).get(&id).is_some_and(|seen| seen.visible);
                visible.then_some(Due {
                    actor: id,
                    owner,
                    remaining: actor.due? - self.now.tick,
                    speed: self.speed(id),
                })
            })
            .collect();
        let limit = self.setup.tick_limit;
        EventKind::Forecast {
            player,
            entries,
            ticks_left: limit.map(|limit| limit - self.now.tick),
        }
    }

    /// Ends the playable group, through **End** or the timer.
    pub(crate) fn close_group(&mut self, by: ClosedBy, events: &mut Vec<Event>) {
        let (player, group) = (self.group().player, self.group().number);
        self.push(events, EventKind::Closed { player, group, by });
        self.finish_group(events);
    }

    fn finish_group(&mut self, events: &mut Vec<Event>) {
        // Set delays first, so anyone who sees a unit now also gets its real countdown.
        let values = self.setup.data.match_values;
        let members: Vec<_> = self.members().collect();
        for &(id, member) in &members {
            let discount = match id {
                ActorId::StartUnit(_) => values.unit_discount,
                ActorId::StartBuilding(_) => values.building_discount,
            };
            let full = self.full_ap(id);
            let wait = delay(
                values.base_cooldown,
                self.speed(id),
                discount,
                member.ap,
                full,
            );
            self.actor_mut(id).due = Some(self.now.tick + wait);
        }
        let mut committed = Vec::new();
        for action in &mut self.group_mut().actions {
            if action.lock.is_none() {
                action.lock = Some(Lock::Ended);
                committed.push(action.clone());
            }
        }
        self.release(&committed, events);
        for (id, _) in members {
            let actor = &self.now.actors[&id];
            let detected: BTreeSet<ActorId> = self
                .now
                .actors
                .iter()
                .filter(|(_, other)| other.owner != actor.owner && other.kind != Kind::Hq)
                .filter(|(_, other)| self.detects(actor, other.tile))
                .map(|(&other, _)| other)
                .collect();
            self.actor_mut(id).detected = detected;
        }
        self.now.open = None;
        self.check_result(events);
    }

    /// A player without units is out, since nobody can produce any before stage 5a.
    fn check_result(&mut self, events: &mut Vec<Event>) {
        let playing = |state: &Self| -> Vec<PlayerId> {
            let players = state.players();
            players
                .filter(|&player| !state.is_eliminated(player))
                .collect()
        };
        for player in playing(self) {
            let mut actors = self.now.actors.values();
            if actors.any(|actor| actor.owner == Some(player) && actor.kind != Kind::Hq) {
                continue;
            }
            self.now.players[player.index()].eliminated = true;
            for (&id, actor) in &mut self.now.actors {
                if actor.owner == Some(player) {
                    (actor.owner, actor.due, actor.rest) = (None, None, false);
                    // They still know what became of their own HQ.
                    let known = &mut self.now.players[player.index()].known;
                    known.insert(id, Known::of(actor, actor.tile, false));
                }
            }
            self.push(events, EventKind::Eliminated { player });
            for viewer in self.players() {
                let before = self.known(viewer).clone();
                self.look(viewer);
                self.tell(viewer, &before, events);
            }
        }
        match playing(self)[..] {
            [] => self.end(Outcome::NobodyLeft, events),
            [winner] => self.end(Outcome::Won(winner), events),
            _ => {}
        }
    }

    fn end(&mut self, outcome: Outcome, events: &mut Vec<Event>) {
        self.now.outcome = Some(outcome);
        self.push(events, EventKind::Ended(outcome));
    }
}
