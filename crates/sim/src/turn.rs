//! Ticks, groups, delays and results (13.8, 13.14).

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use core::{cmp::Reverse, mem};

use rules::{
    actor::{Opening, Outcome, Placed},
    command::{ActorId, GroupNumber, Lock, PlayerId},
    numbers::{Quarters, delay},
};

use crate::{
    event::{ClosedBy, Due, Event, EventKind, WakeCause},
    state::{Actor, Group, Member, State},
};

/// Order of actors with equal tick and speed, lowest first (13.9). It depends on nothing else, so
/// another actor never changes it.
pub fn priority(seed: &[u8; 32], tick: u32, actor: ActorId) -> [u8; 32] {
    let (tag, tile, number) = match actor {
        ActorId::StartUnit(tile) => (0, tile, None),
        ActorId::StartBuilding(tile) => (1, tile, None),
        ActorId::Trained { at, number } => (2, at, Some(number.0)),
        ActorId::Built { at, number } => (3, at, Some(number.0)),
    };
    let mut hasher = blake3::Hasher::new_keyed(seed);
    hasher.update(&tick.to_le_bytes());
    hasher.update(&[tag, tile.x, tile.y]);
    if let Some(number) = number {
        hasher.update(&number.to_le_bytes());
    }
    *hasher.finalize().as_bytes()
}

impl State {
    /// Plays until a group needs input or the match ends.
    ///
    /// This always stops. As long as somebody can act, a playable group comes, since Rest is
    /// ignored after a while. If nobody can, now or by waiting, such as Tanks shut in by mountains
    /// without money, nothing will ever change, and the match is a draw.
    pub(crate) fn advance(&mut self, events: &mut Vec<Event>) {
        while self.now.outcome.is_none() && self.now.open.is_none() {
            if !self.anything_can_happen() {
                self.end(Outcome::Stalemate, events);
                return;
            }
            let due = self.now.actors.values().filter_map(|actor| actor.due);
            let batch = self.next_batch();
            let next = due.chain(batch).min().expect("somebody can act one day");
            if next > self.now.tick {
                if self.setup.tick_limit.is_some_and(|limit| next > limit) {
                    self.end(Outcome::TickLimit, events);
                    return;
                }
                self.now.tick = next;
                self.expire_draw(events);
                if batch == Some(next) {
                    self.run_batch(events);
                    continue;
                }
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
        let order: Vec<ActorId> = self
            .in_order()
            .into_iter()
            .take_while(|id| self.now.actors[id].due == Some(tick))
            .collect();
        let Some(player) = order.first().and_then(|id| self.now.actors[id].owner) else {
            return;
        };
        self.refresh(player, events);
        let owner = |id: &ActorId| self.now.actors[id].owner;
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
        let waited = tick - this.last_playable;
        // Without units every building is needed (M1).
        let ignore_rest =
            waited >= self.setup.data.match_values.rest_limit || !self.has_units(player);
        // Every source pays before anybody looks for something to do.
        let paid = self.pay(player, &ids);

        let mut members = BTreeMap::new();
        let mut openings = Vec::new();
        for id in ids {
            let opening = match (self.can_act(player, id), self.now.actors[&id].rest) {
                (false, _) => Opening::Skipped,
                (true, true) => Opening::Resting,
                (true, false) => Opening::CanAct,
            };
            openings.push((id, opening));
            self.actor_mut(id).landed = false;
            let member = Member {
                opening,
                ap: self.full_ap(id),
                used: Quarters::default(),
                attacked: false,
            };
            members.insert(id, member);
        }
        let playable = openings.iter().any(|(id, opening)| match opening {
            Opening::CanAct => true,
            // A unit due to finish its work ignores Rest (M1).
            Opening::Resting => ignore_rest || self.now.actors[id].job.is_some(),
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
                self.refresh(viewer, events);
                self.push(events, self.forecast(viewer));
            }
        }
        let opened = EventKind::Opened {
            player,
            group: number,
            playable,
            members: openings,
            paid,
            money: self.ledger(player).money,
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
    pub(crate) fn visible_units(&self, player: PlayerId) -> BTreeMap<ActorId, Placed> {
        let known = self.known(player).iter();
        known
            .filter(|(_, seen)| seen.visible && seen.kind.is_unit())
            .map(|(&id, seen)| (id, seen.placed()))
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
        let own = self.now.actors.iter();
        let frozen = own
            .filter(|(_, actor)| actor.owner == Some(player))
            .filter_map(|(&id, actor)| Some((id, actor.suspended?)))
            .collect();
        let limit = self.setup.tick_limit;
        EventKind::Forecast {
            player,
            entries,
            frozen,
            ticks_left: limit.map(|limit| limit - self.now.tick),
            orders: self.orders(player),
        }
    }

    /// Before a player's countdowns refresh, they learn of their deployments, and producers with
    /// news wake.
    fn refresh(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        self.reveal(player, events);
        self.now.players[player.index()].refreshed = self.now.tick;
        let mut woken = Vec::new();
        for (&id, actor) in &mut self.now.actors {
            if actor.owner == Some(player) && mem::take(&mut actor.news) && actor.rest {
                actor.rest = false;
                woken.push(id);
            }
        }
        for actor in woken {
            let cause = WakeCause::Orders;
            let woke = EventKind::Woke {
                player,
                actor,
                cause,
            };
            self.push(events, woke);
        }
    }

    /// Ends the playable group, through **End** or the timer.
    pub(crate) fn close_group(&mut self, by: ClosedBy, events: &mut Vec<Event>) {
        let (player, group) = (self.group().player, self.group().number);
        let closed = EventKind::Closed {
            player,
            group,
            by,
            money: self.ledger(player).money,
        };
        self.push(events, closed);
        self.finish_group(events);
    }

    /// Enemy units an actor detects by itself.
    pub(crate) fn detected_by(&self, actor: &Actor) -> BTreeSet<ActorId> {
        let others = self.now.actors.iter();
        others
            .filter(|(_, other)| other.owner != actor.owner && other.kind.is_unit())
            .filter(|(_, other)| self.detects(actor, other.placed()))
            .map(|(&other, _)| other)
            .collect()
    }

    fn finish_group(&mut self, events: &mut Vec<Event>) {
        // Set delays first, so anyone who sees a unit now also gets its real countdown.
        let values = self.setup.data.match_values;
        let members: Vec<_> = self.members().collect();
        for &(id, member) in &members {
            let discount = match self.unit(id) {
                Some(_) => values.unit_discount,
                None => values.building_discount,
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
        self.settle_work(events);
        for (id, _) in members {
            let Some(actor) = self.now.actors.get(&id) else {
                continue;
            };
            let detected = self.detected_by(actor);
            self.actor_mut(id).detected = detected;
        }
        self.now.open = None;
        self.check_result(events);
    }
}
