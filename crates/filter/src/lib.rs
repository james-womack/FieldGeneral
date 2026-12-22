//! Turns the true state and its events into what each player may know (13.16, 13.17).
//!
//! Everything here is built by copying allowed facts in, never by removing secret ones, so a new
//! field stays hidden until someone allows it. Who saw what is read from the events.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::{collections::BTreeMap, vec::Vec};
use serde::{Deserialize, Serialize};

use rules::{
    actor::Kind,
    board::Tile,
    command::{ActionNumber, ActorId, Command, Handle, PlayerId},
};
use sim::{Attacked, ClosedBy, Event, EventKind, Moved, SightChange, State, WakeCause};
use view::{
    Activation, Entry, Forecast, Other, Own, Seen, SeenShot, Shown, ShownEvent, ShownStep,
    Standing, Turn, View, Woken,
};

/// One player's side of the filter. The session keeps one for every seat.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Viewer {
    player: PlayerId,
    /// True IDs in the order this viewer first saw them. A handle is a position in this list.
    names: Vec<ActorId>,
    forecast: Forecast,
    /// An opponent's actions that can still be undone.
    held: BTreeMap<ActionNumber, EventKind>,
    /// Events shown so far.
    shown: u32,
}

impl Viewer {
    pub fn new(player: PlayerId) -> Self {
        Self {
            player,
            names: Vec::new(),
            forecast: Forecast::default(),
            held: BTreeMap::new(),
            shown: 0,
        }
    }

    /// Takes every new event in order and returns what this player is shown now.
    pub fn release(&mut self, events: &[Event]) -> Vec<Shown> {
        let mut found = Vec::new();
        for event in events {
            if let Some(event) = self.show(&event.kind) {
                found.push(Shown {
                    number: self.shown,
                    event,
                });
                self.shown += 1;
            }
        }
        found
    }

    /// Replaces this player's handles with true IDs. `None` for a handle they never got.
    pub fn resolve(&self, command: &Command<Handle>) -> Option<Command<ActorId>> {
        command.rename(|handle| self.names.get(handle.0 as usize).copied())
    }

    fn name(&mut self, actor: ActorId) -> Handle {
        let known = self.names.iter().position(|&name| name == actor);
        let place = known.unwrap_or_else(|| {
            self.names.push(actor);
            self.names.len() - 1
        });
        Handle(place as u32)
    }

    fn seen(&mut self, actor: ActorId, owner: Option<PlayerId>, kind: Kind, tile: Tile) -> Seen {
        let actor = self.name(actor);
        Seen {
            actor,
            owner,
            kind,
            tile,
        }
    }

    fn show(&mut self, event: &EventKind) -> Option<ShownEvent> {
        let me = self.player;
        Some(match event {
            EventKind::Placed { player, own, known } => {
                if *player == me {
                    for &actor in own.iter().chain(known.keys()) {
                        self.name(actor);
                    }
                }
                return None;
            }
            EventKind::Opened {
                player,
                group,
                playable,
                members,
            } => {
                if *player != me {
                    return None;
                }
                let members = members
                    .iter()
                    .map(|&(actor, opening)| (self.name(actor), opening))
                    .collect();
                match playable {
                    true => ShownEvent::TurnStarted {
                        group: *group,
                        members,
                    },
                    false => ShownEvent::TurnSkipped { members },
                }
            }
            EventKind::Forecast {
                player,
                entries,
                frozen,
                ticks_left,
            } => {
                if *player != me {
                    return None;
                }
                let entries = entries
                    .iter()
                    .map(|due| Entry {
                        actor: self.name(due.actor),
                        owner: due.owner,
                        remaining: due.remaining,
                        speed: due.speed,
                    })
                    .collect();
                let frozen = frozen
                    .iter()
                    .map(|&(id, left)| (self.name(id), left))
                    .collect();
                self.forecast = Forecast {
                    entries,
                    frozen,
                    ticks_left: *ticks_left,
                };
                ShownEvent::Forecast(self.forecast.clone())
            }
            EventKind::Moved(moved) if moved.player == me => self.own_move(moved),
            EventKind::Attacked(shot) if shot.player == me => self.shot(shot, true, true),
            EventKind::Moved(Moved { action, .. })
            | EventKind::Attacked(Attacked { action, .. }) => {
                self.held.insert(*action, event.clone());
                return None;
            }
            EventKind::CaptureOrdered {
                player,
                action,
                actor,
                building,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::CaptureOrdered {
                    action: *action,
                    actor: self.name(*actor),
                    building: self.name(*building),
                }
            }
            EventKind::CaptureStarted {
                player,
                actor,
                building,
                owner,
            } => {
                if *player == me {
                    ShownEvent::CaptureStarted {
                        actor: self.name(*actor),
                        building: self.name(*building),
                    }
                } else if *owner == Some(me) {
                    ShownEvent::CaptureWarning {
                        building: self.name(*building),
                    }
                } else {
                    return None;
                }
            }
            EventKind::Captured {
                player,
                building,
                from,
            } => {
                if *player == me {
                    ShownEvent::Captured {
                        building: self.name(*building),
                    }
                } else if *from == Some(me) {
                    let building = self.name(*building);
                    self.forecast
                        .frozen
                        .retain(|(frozen, _)| *frozen != building);
                    ShownEvent::BuildingLost { building }
                } else {
                    return None;
                }
            }
            EventKind::Suspended {
                building,
                owner,
                seen,
            } => {
                if *owner != me && !seen.has(me) {
                    return None;
                }
                let building = self.name(*building);
                self.forecast.remove(building);
                ShownEvent::Suspended { building }
            }
            // The countdown returns with the next refresh, so it cannot show hidden ticks.
            EventKind::Released { building, owner } => {
                if *owner != me {
                    return None;
                }
                let building = self.name(*building);
                self.forecast
                    .frozen
                    .retain(|(frozen, _)| *frozen != building);
                ShownEvent::Released { building }
            }
            EventKind::Undone {
                player,
                action,
                actor,
            } => {
                if *player != me {
                    self.held.remove(action);
                    return None;
                }
                ShownEvent::Undone {
                    action: *action,
                    actor: self.name(*actor),
                }
            }
            EventKind::Committed { action, .. } => match self.held.remove(action)? {
                EventKind::Moved(moved) => self.seen_move(&moved)?,
                EventKind::Attacked(shot) => {
                    let (shooter, target) = (shot.shooter_seen.has(me), shot.target_seen.has(me));
                    if !shooter && !target {
                        return None;
                    }
                    self.shot(&shot, shooter, target)
                }
                _ => return None,
            },
            EventKind::Sight {
                player,
                actor,
                change,
            } => {
                if *player != me {
                    return None;
                }
                self.sight(*actor, *change)
            }
            EventKind::RestSet { player, actor, on } => {
                if *player != me {
                    return None;
                }
                ShownEvent::RestSet {
                    actor: self.name(*actor),
                    on: *on,
                }
            }
            EventKind::Woke {
                player,
                actor,
                cause,
            } => {
                if *player != me {
                    return None;
                }
                ShownEvent::Woke {
                    actor: self.name(*actor),
                    cause: match cause {
                        WakeCause::Damaged => Woken::Damaged,
                        WakeCause::Detected(enemy) => Woken::Detected(self.name(*enemy)),
                    },
                }
            }
            EventKind::Closed { player, by, .. } => {
                if *player != me {
                    return None;
                }
                ShownEvent::TurnEnded {
                    timer: *by == ClosedBy::Timer,
                }
            }
            EventKind::Eliminated { player } => {
                if *player == me {
                    self.forecast.entries.retain(|entry| entry.owner != me);
                    self.forecast.frozen.clear();
                }
                ShownEvent::Eliminated { player: *player }
            }
            EventKind::Ended(outcome) => ShownEvent::Ended(*outcome),
        })
    }

    fn own_move(&mut self, moved: &Moved) -> ShownEvent {
        let steps = moved
            .steps
            .iter()
            .map(|step| ShownStep {
                tile: step.tile,
                sighted: step.sighted.iter().map(|&enemy| self.name(enemy)).collect(),
            })
            .collect();
        ShownEvent::Moved {
            action: moved.action,
            actor: self.name(moved.actor),
            steps,
            contact: moved.contact.map(|enemy| self.name(enemy)),
            stop: moved.stop,
        }
    }

    /// The parts of an opponent's move this player saw when it happened.
    fn seen_move(&mut self, moved: &Moved) -> Option<ShownEvent> {
        let start = (moved.from, moved.from_seen);
        let steps = moved.steps.iter().map(|step| (step.tile, step.seen));
        let mut places: Vec<_> = [start].into_iter().chain(steps).collect();
        if places.last().is_some_and(|last| last.0 != moved.stop) {
            places.push((moved.stop, moved.stop_seen));
        }
        let parts: Vec<Vec<Tile>> = places
            .split(|(_, seen)| !seen.has(self.player))
            .filter(|part| !part.is_empty())
            .map(|part| part.iter().map(|(tile, _)| *tile).collect())
            .collect();
        if parts.is_empty() {
            return None;
        }
        Some(ShownEvent::SeenMove {
            actor: self.name(moved.actor),
            owner: moved.player,
            kind: moved.kind,
            parts,
        })
    }

    fn shot(&mut self, shot: &Attacked, shooter: bool, target: bool) -> ShownEvent {
        let shooter = shooter.then(|| {
            self.seen(
                shot.shooter,
                Some(shot.player),
                shot.shooter_kind,
                shot.from,
            )
        });
        let target = target.then(|| {
            let owner = Some(shot.target_owner);
            let seen = self.seen(shot.target, owner, shot.target_kind, shot.at);
            (seen, shot.damage, shot.health_left)
        });
        if let Some((seen, _, 0)) = target {
            self.forecast.remove(seen.actor);
        }
        ShownEvent::Shot(SeenShot {
            shooter,
            weapon: shot.weapon,
            target,
        })
    }

    fn sight(&mut self, actor: ActorId, change: SightChange) -> ShownEvent {
        let handle = self.name(actor);
        self.forecast.remove(handle);
        match change {
            SightChange::Gained { known, due } => {
                let entry = known
                    .owner
                    .zip(due)
                    .map(|(owner, (remaining, speed))| Entry {
                        actor: handle,
                        owner,
                        remaining,
                        speed,
                    });
                if let Some(entry) = entry {
                    self.forecast.insert(entry);
                }
                ShownEvent::Spotted {
                    seen: self.seen(actor, known.owner, known.kind, known.tile),
                    health: health(known.kind, known.health),
                    entry,
                }
            }
            SightChange::Lost { marker } => ShownEvent::LostSight {
                actor: handle,
                marker: marker.map(|known| self.seen(actor, known.owner, known.kind, known.tile)),
            },
            SightChange::Cleared => ShownEvent::MarkerCleared { actor: handle },
        }
    }

    /// Everything the player may know, as last shown to them. Release every event first.
    pub fn view(&self, state: &State) -> View {
        let me = self.player;
        // Handles exist for everything a player owns, sees or remembers.
        let name = |actor: ActorId| {
            let place = self.names.iter().position(|&name| name == actor);
            Handle(place.expect("release every event before asking for a view") as u32)
        };
        let turn = state.open_group().filter(|&(player, _)| player == me);
        let members: BTreeMap<ActorId, _> = match turn {
            Some(_) => state.members().collect(),
            None => BTreeMap::new(),
        };
        let own = state.actors().iter();
        let mut own: Vec<Own> = own
            .filter(|(_, actor)| actor.owner == Some(me))
            .map(|(&id, actor)| Own {
                actor: name(id),
                kind: actor.kind,
                tile: actor.tile,
                health: health(actor.kind, actor.health),
                rest: actor.rest,
                suspended: !actor.works(),
                capturing: actor.capturing.map(name),
                activation: members.get(&id).map(|member| Activation {
                    opening: member.opening,
                    ap: member.ap,
                    used: member.used,
                    attacked: member.attacked,
                }),
            })
            .collect();
        let mut others: Vec<Other> = state
            .known(me)
            .iter()
            .map(|(&id, known)| Other {
                actor: name(id),
                owner: known.owner,
                kind: known.kind,
                tile: known.tile,
                health: health(known.kind, known.health).filter(|_| known.visible),
                in_sight: known.visible,
            })
            .collect();
        // The order of true IDs would hint at where something started.
        own.sort_by_key(|own| own.actor);
        others.sort_by_key(|other| other.actor);
        View {
            you: me,
            board: state.board().clone(),
            own,
            others,
            forecast: self.forecast.clone(),
            turn: turn.map(|(_, group)| Turn {
                group,
                actions: state
                    .undo_list()
                    .into_iter()
                    .map(|(action, actor, blocked)| Standing {
                        action,
                        actor: name(actor),
                        blocked,
                    })
                    .collect(),
            }),
            next_command: state.next_command(me),
            eliminated: state
                .players()
                .filter(|&player| state.is_eliminated(player))
                .collect(),
            outcome: state.outcome(),
        }
    }
}

/// HQs cannot be damaged, so they show no health.
fn health(kind: Kind, health: u32) -> Option<u32> {
    match kind {
        Kind::Unit(_) => Some(health),
        Kind::Hq => None,
    }
}
