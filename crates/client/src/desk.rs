//! The match as this device knows it. One player's screen exists only while they may see it.

use std::collections::{BTreeMap, VecDeque};

use bevy::prelude::*;
use rules::{
    actor::{Kind, Outcome},
    board::Board,
    command::{Command, GroupNumber, GroupOrder, Handle, Job, Order, PlayerId, Reason},
    data::Data,
};
use view::{
    Forecast, Shown, ShownEvent, View, Woken,
    message::{Clock, Color as Side, FromDevice, Match, ToDevice},
};

use crate::{
    bench::colors,
    camera::Rig,
    hand::Hand,
    link::Link,
    menu::Menu,
    playback::{Burst, Flight, PAUSE, PAUSE_BUTTON, Piece, Playback, Puff, Signal, Spot, launches},
    settings::Speed,
    sound::{self, Cue},
    text::{Text, fill},
};

const NOTE_TIME: f32 = 12.;
const MOST_NOTES: usize = 6;
const MOST_SINCE: usize = 10;
const MARK_TIME: f32 = 3.;

#[derive(Default, Resource)]
pub struct Desk {
    pub info: Option<Match>,
    pub screen: Option<Screen>,
    /// Set while the board is covered, with the player who is next here.
    pub cover: Option<Option<PlayerId>>,
    pub clock: Option<Clock>,
    /// Milliseconds since the clock arrived.
    since: f32,
    /// The match waits for another device.
    pub away: bool,
    /// This device lost the host and is trying again.
    pub lost: bool,
    pub over: Option<Outcome>,
    /// Camera and selection of each player, which come back with them (12.37).
    kept: BTreeMap<PlayerId, (Rig, Option<Handle>)>,
    /// The screen behind the menu, with what is still to be played. Only its own player gets it
    /// back.
    paused: Option<Screen>,
    /// Who last looked at this device. In a network match that never changes.
    pub you: Option<PlayerId>,
}

/// What stands on the board: a match, or the map in the editor.
pub struct Scene<'a> {
    pub board: &'a Board,
    pub pieces: &'a BTreeMap<Handle, Piece>,
    pub data: &'a Data,
    colors: Vec<Side>,
}

impl Scene<'_> {
    pub fn side(&self, owner: Option<PlayerId>) -> Option<Side> {
        owner.map(|owner| self.colors[owner.index()])
    }
}

pub fn scene<'a>(desk: &'a Desk, menu: &'a Menu) -> Option<Scene<'a>> {
    if let Some(bench) = menu.editor() {
        return Some(Scene {
            board: &bench.board,
            pieces: &bench.pieces,
            data: bench.data(),
            colors: colors(),
        });
    }
    let (screen, info) = (desk.drawn(menu)?, desk.info.as_ref()?);
    Some(Scene {
        board: &screen.known.board,
        pieces: &screen.play.pieces,
        data: &info.data,
        colors: info.players.iter().map(|player| player.color).collect(),
    })
}

/// Everything one player may see. Covering the device drops it whole.
pub struct Screen {
    /// What panels show and orders use.
    pub known: View,
    /// The view after everything that still has to be played.
    next: Option<View>,
    pub play: Playback,
    pub hand: Hand,
    pub forecast: Forecast,
    pub notes: VecDeque<Note>,
    pub bursts: Vec<Burst>,
    pub flights: Vec<Flight>,
    pub puffs: Vec<(Spot, Puff)>,
    /// What the player should hear.
    pub cues: Vec<Cue>,
    /// Where the camera should go.
    pub look: Option<Look>,
    /// The last group for which the session was told that playback is over.
    told: Option<GroupNumber>,
    /// Some of what is being watched was not played.
    skipped: bool,
    pub undo_open: bool,
    /// The opened stack of the timeline.
    pub stack: Option<Handle>,
    /// Notices of what was watched, for **Since your last turn**.
    pub since: Vec<Note>,
    pub since_open: bool,
    /// Tiles where a skipped event happened, with the seconds they stay marked.
    pub marks: Vec<(Spot, f32)>,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub at: Spot,
    /// Only if it is off screen, as on the player's own turn (12.7).
    pub if_hidden: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
    pub at: Option<Spot>,
    pub alarm: bool,
    age: f32,
}

impl Desk {
    /// What the board shows: the player's screen, or while the menu pauses the match on this device,
    /// what was on it before.
    pub fn drawn(&self, menu: &Menu) -> Option<&Screen> {
        let paused = self.paused.as_ref().filter(|_| menu.covers());
        self.screen.as_ref().or(paused)
    }

    pub fn receive(&mut self, message: ToDevice, text: &Text, rig: &mut Rig) {
        match message {
            ToDevice::Match { info, .. } => self.info = Some(*info),
            ToDevice::Cover { next } => {
                // Gone from memory before the next name is known to the screen.
                self.put_away(rig);
                self.cover = Some(next);
                // Nobody else may be on this device while it is kept.
                let you = |screen: &Screen| Some(screen.known.you);
                self.paused = self.paused.take().filter(|it| you(it) == next);
            }
            ToDevice::Show {
                before,
                events,
                now,
            } => {
                self.put_away(rig);
                self.cover = None;
                self.you = Some(now.you);
                let paused = self.paused.take();
                if let Some(mut screen) = paused.filter(|it| it.continues(&now, &events)) {
                    if let Some((kept, _)) = self.kept.remove(&now.you) {
                        *rig = kept;
                    }
                    // The clock and playback go on where they stopped.
                    screen.look = None;
                    self.screen = Some(screen);
                    return;
                }
                let mut screen = Screen::new(*before);
                if let Some((kept, selected)) = self.kept.remove(&now.you) {
                    *rig = kept;
                    screen.hand.select(selected);
                } else {
                    let own = now.own.iter().find(|own| own.kind.is_building());
                    rig.start(own.map(|own| own.tile), &now.board);
                }
                screen.watch(events, *now);
                self.screen = Some(screen);
            }
            ToDevice::Update { events, now } => {
                if let Some(screen) = &mut self.screen {
                    screen.update(events, *now);
                }
            }
            ToDevice::Refused { reason, .. } => {
                let words = &text.words;
                let said = match reason {
                    Some(reason) => why(text, reason).unwrap_or(&words.refused),
                    None => &words.refused_waiting,
                };
                self.refuse(said.to_owned());
            }
            ToDevice::Clock(clock) => (self.clock, self.since) = (Some(clock), 0.),
            ToDevice::Waiting(away) => self.away = away,
            ToDevice::SaveFailed => self.note(text.words.save_failed.clone(), None, true),
            ToDevice::Over(outcome) => {
                self.put_away(rig);
                (self.cover, self.over) = (None, Some(outcome));
            }
        }
    }

    /// The menu covers the board. What was still playing waits for the same player.
    pub fn pause(&mut self, rig: &Rig) {
        if let Some(screen) = self.screen.take() {
            let kept = (rig.clone(), screen.hand.selected);
            self.kept.insert(screen.known.you, kept);
            self.paused = Some(screen);
            (self.cover, self.clock) = (Some(None), None);
        }
    }

    fn put_away(&mut self, rig: &Rig) {
        self.clock = None;
        if let Some(screen) = self.screen.take() {
            let kept = (rig.clone(), screen.hand.selected);
            self.kept.insert(screen.known.you, kept);
        }
    }

    pub fn note(&mut self, text: String, at: Option<Spot>, alarm: bool) {
        if let Some(screen) = &mut self.screen {
            screen.note(text, at, alarm);
        }
    }

    /// The same sound for every reason (12.55).
    pub fn refuse(&mut self, text: String) {
        self.note(text, None, false);
        if let Some(screen) = &mut self.screen {
            screen.cues.push(Cue::Error);
        }
    }

    /// The result, once everything before it has been watched.
    pub fn result(&self) -> Option<Outcome> {
        self.over.or_else(|| {
            let screen = self.screen.as_ref().filter(|screen| !screen.watching())?;
            screen.known.outcome
        })
    }

    /// Whole seconds left, rounded so that it never shows more than the session has.
    pub fn seconds(&self) -> Option<u32> {
        let clock = self.clock?;
        let used = if clock.running { self.since } else { 0. };
        Some((clock.left? as f32 - used).max(0.) as u32 / 1000)
    }

    pub fn pass(&mut self, seconds: f32, speed: Speed, text: &Text, link: &Link) {
        self.since += seconds * 1000.;
        let Self { info, screen, .. } = self;
        let (Some(info), Some(screen)) = (info, screen) else {
            return;
        };
        for note in &mut screen.notes {
            note.age += seconds;
        }
        screen.notes.retain(|note| note.age < NOTE_TIME);
        for (_, left) in &mut screen.marks {
            *left -= seconds;
        }
        screen.marks.retain(|(_, left)| *left > 0.);
        if screen.play.launches.is_empty() {
            let weapons = info.data.weapons.iter();
            screen.play.launches = weapons.map(|it| launches(&it.id)).collect();
        }
        // Only what needs no input can be faster.
        let signals = match (screen.watching(), speed) {
            (true, Speed::Instant) => {
                screen.skipped = true;
                screen.play.skip(false)
            }
            (true, speed) => screen.play.play(seconds, speed.factor()),
            (false, _) => screen.play.play(seconds, 1.),
        };
        screen.take(signals, info, text, link);
        screen.finish(info, link);
    }

    /// The same, unless a pause has only just begun (12.33).
    pub fn go_on_in_time(&mut self, text: &Text, link: &Link) {
        let pause = self.screen.as_ref().and_then(|screen| screen.play.pause());
        if pause.is_none_or(|left| left <= PAUSE - PAUSE_BUTTON) {
            self.go_on(text, link);
        }
    }

    /// Ends a pause, or skips what is being watched.
    pub fn go_on(&mut self, text: &Text, link: &Link) {
        let Self { info, screen, .. } = self;
        let (Some(info), Some(screen)) = (info, screen) else {
            return;
        };
        let paused = screen.play.pause().is_some();
        let signals = match paused {
            true => screen.play.go_on(),
            false => {
                screen.skipped = screen.watching();
                screen.play.skip(screen.next.is_none())
            }
        };
        screen.take(signals, info, text, link);
        screen.finish(info, link);
    }

    /// Sends an order. It skips the rest of the last animation but never a pause (M10).
    pub fn order(&mut self, order: GroupOrder<Handle>, text: &Text, link: &Link) {
        let Self { info, screen, .. } = self;
        let (Some(info), Some(screen)) = (info, screen) else {
            return;
        };
        let Some(turn) = screen.known.turn.as_ref().filter(|_| screen.ready()) else {
            return;
        };
        let group = turn.group;
        let signals = screen.play.skip(true);
        screen.take(signals, info, text, link);
        screen.send(Order::InGroup { group, order }, link);
    }

    pub fn rest(&mut self, link: &Link) {
        if let Some(screen) = &self.screen
            && let Some(own) = screen.hand.own(&screen.known)
            && own.kind.is_unit()
        {
            let (actor, on) = (own.actor, !own.rest);
            screen.send(Order::Rest { actor, on }, link);
        }
    }
}

impl Screen {
    fn new(before: View) -> Self {
        let mut play = Playback::default();
        play.settle(&before);
        Self {
            forecast: before.forecast.clone(),
            known: before,
            next: None,
            play,
            hand: Hand::default(),
            notes: VecDeque::new(),
            bursts: Vec::new(),
            flights: Vec::new(),
            puffs: Vec::new(),
            cues: Vec::new(),
            look: None,
            told: None,
            skipped: false,
            undo_open: false,
            stack: None,
            since: Vec::new(),
            since_open: false,
            marks: Vec::new(),
        }
    }

    /// Whether this screen, put aside by the menu, still leads to what is known now.
    fn continues(&self, now: &View, events: &[Shown]) -> bool {
        events.is_empty() && self.next.as_ref().unwrap_or(&self.known) == now
    }

    /// Whether orders can be given now.
    pub fn ready(&self) -> bool {
        self.next.is_none() && self.known.turn.is_some() && !self.play.must_pause()
    }

    /// Whether the player only watches at the moment.
    pub fn watching(&self) -> bool {
        self.next.is_some()
    }

    /// Whether the player's own turn begins after what they are watching.
    pub fn catching_up(&self) -> bool {
        let next = self.next.as_ref();
        next.is_some_and(|next| next.turn.is_some())
    }

    /// Plays events before the panels change.
    fn watch(&mut self, events: Vec<Shown>, now: View) {
        if self.next.is_none() {
            self.since.clear();
            (self.since_open, self.skipped) = (false, false);
        }
        self.play.add(events, &now);
        self.next = Some(now);
    }

    fn update(&mut self, events: Vec<Shown>, now: View) {
        let group = |view: &View| view.turn.as_ref().map(|turn| turn.group);
        let same = group(&now).is_some() && group(&now) == group(&self.known);
        if !same || self.next.is_some() {
            return self.watch(events, now);
        }
        // The result of an own order counts at once, whatever is still moving (13.42).
        self.play.add(events, &now);
        self.forecast = now.forecast.clone();
        self.known = now;
        self.hand.refresh(&self.known);
        if self
            .known
            .turn
            .as_ref()
            .is_none_or(|turn| turn.actions.is_empty())
        {
            self.undo_open = false;
        }
    }

    /// Once nothing is left to play, shows the board exactly as known.
    fn finish(&mut self, info: &Match, link: &Link) {
        if !self.play.done() {
            return;
        }
        if let Some(next) = self.next.take() {
            self.forecast = next.forecast.clone();
            self.known = next;
            self.hand.refresh(&self.known);
            (self.undo_open, self.stack) = (false, None);
            if std::mem::take(&mut self.skipped) && !self.since.is_empty() {
                self.since_open = true;
                self.notes.clear();
            }
        }
        self.play.settle(&self.known);
        let group = self.known.turn.as_ref().map(|turn| turn.group);
        if group.is_some() && group != self.told {
            self.told = group;
            self.cues.push(Cue::YourTurn);
            self.hand.begin(&info.data, &self.known);
            if let Some(own) = self.hand.own(&self.known) {
                self.look = Some(Look {
                    at: (own.tile.x.into(), own.tile.y.into()),
                    if_hidden: true,
                });
            }
            link.send(FromDevice::Played);
        }
    }

    fn take(&mut self, signals: Vec<Signal>, info: &Match, text: &Text, link: &Link) {
        for signal in signals {
            match signal {
                Signal::Look(at) if self.next.is_some() => {
                    let if_hidden = false;
                    self.look = Some(Look { at, if_hidden });
                }
                Signal::Look(at) if self.play.pause().is_some() => {
                    let if_hidden = true;
                    self.look = Some(Look { at, if_hidden });
                }
                Signal::Look(_) => {}
                Signal::Burst(burst) => self.bursts.push(burst),
                Signal::Flight(flight) => self.flights.push(flight),
                Signal::Puff(at, puff) => self.puffs.push((at, puff)),
                Signal::Paused(on) => link.send(FromDevice::Pause(on)),
                Signal::Forecast(forecast) => self.forecast = forecast,
                Signal::Note(event) => {
                    let own = |building| self.known.own.iter().any(|own| own.actor == building);
                    self.cues.extend(sound::table(&event, self.known.you, own));
                    if let Some((said, actor, alarm)) = self.describe(&event, info, text) {
                        let at = actor.and_then(|actor| self.place(actor));
                        if self.watching() {
                            if self.skipped {
                                self.marks.extend(at.map(|at| (at, MARK_TIME)));
                            }
                            self.since.push(Note {
                                text: said.clone(),
                                at,
                                alarm,
                                age: 0.,
                            });
                            let extra = self.since.len().saturating_sub(MOST_SINCE);
                            self.since.drain(..extra);
                        }
                        self.note(said, at, alarm);
                    }
                }
            }
        }
    }

    fn note(&mut self, text: String, at: Option<Spot>, alarm: bool) {
        self.notes.push_back(Note {
            text,
            at,
            alarm,
            age: 0.,
        });
        while self.notes.len() > MOST_NOTES {
            self.notes.pop_front();
        }
    }

    pub fn send(&self, order: Order<Handle>, link: &Link) {
        link.send(FromDevice::Order(Command {
            player: self.known.you,
            number: self.known.next_command,
            order,
        }));
    }

    pub fn place(&self, actor: Handle) -> Option<Spot> {
        self.play.pieces.get(&actor).map(|piece| piece.at)
    }

    fn name(&self, actor: Handle, text: &Text) -> String {
        let piece = self.play.pieces.get(&actor).map(|piece| piece.kind);
        let known = || {
            let next = self.next.as_ref().unwrap_or(&self.known);
            let mut others = next.others.iter();
            others.find(|other| other.actor == actor).map(|it| it.kind)
        };
        piece
            .or_else(known)
            .map_or_else(String::new, |kind| kind_name(text, kind).to_owned())
    }

    /// A notice for an event, with its place and whether it is bad news.
    fn describe(
        &self,
        event: &ShownEvent,
        info: &Match,
        text: &Text,
    ) -> Option<(String, Option<Handle>, bool)> {
        let words = &text.words;
        let me = self.known.you;
        let plain = |text: &str, actor| Some((text.to_owned(), actor, false));
        match event {
            ShownEvent::Blast(blast) => {
                let said = blast.hits.iter().map(|(seen, damage, left)| {
                    let name = kind_name(text, seen.kind);
                    match (seen.owner == Some(me), left) {
                        (true, 0) => fill(&words.note_your_loss, &[&name]),
                        (true, _) => fill(&words.note_your_hit, &[&name, damage]),
                        (false, 0) => fill(&words.note_kill, &[&name]),
                        (false, _) => fill(&words.note_hit, &[&name, damage]),
                    }
                });
                let mut mine = blast
                    .hits
                    .iter()
                    .filter(|(seen, ..)| seen.owner == Some(me));
                let mine = mine.next();
                let actor = mine.or(blast.hits.first()).map(|(seen, ..)| seen.actor);
                let said = said.collect::<Vec<_>>().join(". ");
                if !said.is_empty() {
                    return Some((said, actor, mine.is_some()));
                }
                let fired = blast.shooter.is_some_and(|it| it.owner == Some(me));
                let said = if fired {
                    &words.note_blast_nobody
                } else {
                    &words.note_blast_seen
                };
                Some((said.clone(), None, false))
            }
            ShownEvent::Shot(shot) => {
                let (seen, damage, left) = shot.target?;
                let name = kind_name(text, seen.kind);
                let mine = seen.owner == Some(me);
                let said = match (mine, left) {
                    (true, 0) => fill(&words.note_your_loss, &[&name]),
                    (true, _) => fill(&words.note_your_hit, &[&name, &damage]),
                    (false, 0) => fill(&words.note_kill, &[&name]),
                    (false, _) => fill(&words.note_hit, &[&name, &damage]),
                };
                Some((said, Some(seen.actor), mine))
            }
            ShownEvent::Moved { contact, .. } => {
                let enemy = (*contact)?;
                let said = fill(&words.note_contact, &[&self.name(enemy, text)]);
                Some((said, Some(enemy), true))
            }
            ShownEvent::Spotted { seen, .. } if seen.kind.is_unit() => {
                let said = fill(&words.note_sighted, &[&kind_name(text, seen.kind)]);
                plain(&said, Some(seen.actor))
            }
            ShownEvent::TurnStarted { received, .. } if !received.is_empty() => {
                let from = received.iter().map(|(actor, money)| {
                    let name = self.name(*actor, text);
                    format!("{name} {money}")
                });
                let sum: u32 = received.iter().map(|(_, money)| money).sum();
                let from = from.collect::<Vec<_>>().join(", ");
                plain(&fill(&words.note_received, &[&sum, &from]), None)
            }
            ShownEvent::WorkOrdered { actor, job, .. } => match job {
                Job::Capture(building) => plain(&words.note_capture_ordered, Some(*building)),
                _ => plain(&words.note_work_ordered, Some(*actor)),
            },
            ShownEvent::WorkStarted { actor, .. } => plain(&words.note_work_started, Some(*actor)),
            ShownEvent::WorkLost { actor, refund } => {
                let name = self.name(*actor, text);
                let said = match refund {
                    0 => fill(&words.note_work_lost, &[&name]),
                    _ => fill(&words.note_work_refund, &[&name, refund]),
                };
                Some((said, Some(*actor), true))
            }
            ShownEvent::Built { building, .. } => {
                let said = fill(&words.note_built, &[&kind_name(text, building.kind)]);
                plain(&said, Some(building.actor))
            }
            ShownEvent::Cleared { .. } => plain(&words.note_cleared, None),
            ShownEvent::Demolished { building } => {
                let said = fill(&words.note_demolished, &[&self.name(*building, text)]);
                plain(&said, Some(*building))
            }
            ShownEvent::ClaimOrdered { actor, .. } => {
                plain(&words.note_claim_ordered, Some(*actor))
            }
            ShownEvent::Claimed { actor } => {
                let said = fill(&words.note_claimed, &[&self.name(*actor, text)]);
                plain(&said, Some(*actor))
            }
            ShownEvent::Repaired { target, amount, .. } => {
                let said = fill(&words.note_repaired, &[&self.name(*target, text), amount]);
                plain(&said, Some(*target))
            }
            ShownEvent::Ordered {
                producer, order, ..
            } => {
                let name = &text.names.units[order.unit.0];
                let said = fill(&words.note_ordered, &[name, &order.left]);
                plain(&said, Some(*producer))
            }
            ShownEvent::OrderCanceled {
                producer, refund, ..
            } => plain(
                &fill(&words.note_order_canceled, &[refund]),
                Some(*producer),
            ),
            ShownEvent::OrdersLost { producer, refund } => {
                let said = fill(&words.note_orders_lost, &[refund]);
                Some((said, Some(*producer), true))
            }
            ShownEvent::Deployed { unit, .. } => {
                let said = fill(&words.note_deployed, &[&kind_name(text, unit.kind)]);
                plain(&said, Some(unit.actor))
            }
            ShownEvent::Upgraded { building, .. } => {
                let said = fill(&words.note_upgraded, &[&self.name(*building, text)]);
                plain(&said, Some(*building))
            }
            ShownEvent::Scanned { actor, found } => {
                let said = match found.len() {
                    0 => words.note_scan_nothing.clone(),
                    count => fill(&words.note_scan_found, &[&count]),
                };
                plain(&said, Some(*actor))
            }
            ShownEvent::SeenScan { scanner } => {
                let name = kind_name(text, scanner.kind);
                let said = fill(&words.note_sonar_found, &[&name]);
                Some((said, Some(scanner.actor), true))
            }
            ShownEvent::Unloaded {
                contact: Some(enemy),
                ..
            } => {
                let said = fill(&words.note_unload_blocked, &[&self.name(*enemy, text)]);
                Some((said, Some(*enemy), true))
            }
            ShownEvent::SeenBoarding { passenger, .. } => {
                let said = fill(&words.note_boarded, &[&kind_name(text, passenger.kind)]);
                plain(&said, None)
            }
            ShownEvent::SeenUnloading { passenger, .. } => {
                let said = fill(&words.note_unloaded, &[&kind_name(text, passenger.kind)]);
                plain(&said, Some(passenger.actor))
            }
            ShownEvent::CargoLost { units, .. } => {
                let names: Vec<&str> = units
                    .iter()
                    .map(|(_, kind)| kind_name(text, *kind))
                    .collect();
                let said = fill(&words.note_cargo_lost, &[&names.join(", ")]);
                Some((said, None, true))
            }
            ShownEvent::DrawOffered { by } => {
                let name = &info.players[by.index()].name;
                plain(&fill(&words.note_draw_offered, &[name]), None)
            }
            ShownEvent::DrawClosed => plain(&words.note_draw_closed, None),
            ShownEvent::Surrendered => plain(&words.note_surrendered, None),
            ShownEvent::CaptureStarted { building, .. } => {
                plain(&words.note_capture_started, Some(*building))
            }
            ShownEvent::CaptureWarning { building } => {
                let said = fill(&words.note_capture_warning, &[&self.name(*building, text)]);
                Some((said, Some(*building), true))
            }
            ShownEvent::Captured { building } => {
                let said = fill(&words.note_captured, &[&self.name(*building, text)]);
                plain(&said, Some(*building))
            }
            ShownEvent::BuildingLost { building } => {
                let said = fill(&words.note_lost_building, &[&self.name(*building, text)]);
                Some((said, Some(*building), true))
            }
            ShownEvent::Suspended { building } => {
                let mine = self.known.own.iter().any(|own| own.actor == *building);
                let name = self.name(*building, text);
                match mine {
                    true => {
                        let said = fill(&words.note_occupied, &[&name]);
                        Some((said, Some(*building), true))
                    }
                    false => plain(&fill(&words.note_occupying, &[&name]), Some(*building)),
                }
            }
            ShownEvent::Released { building } => {
                let said = fill(&words.note_released, &[&self.name(*building, text)]);
                plain(&said, Some(*building))
            }
            ShownEvent::Woke { actor, cause } => {
                let name = self.name(*actor, text);
                let said = match cause {
                    Woken::Damaged => fill(&words.note_woke_hit, &[&name]),
                    Woken::Orders => fill(&words.note_woke_orders, &[&name]),
                    Woken::Detected(enemy) => {
                        fill(&words.note_woke_seen, &[&name, &self.name(*enemy, text)])
                    }
                };
                plain(&said, Some(*actor))
            }
            // Buildings with nothing to do come by often, so nobody needs to hear about it.
            ShownEvent::TurnSkipped { members } => {
                let mut units = members.iter().map(|(actor, _)| *actor).collect::<Vec<_>>();
                let next = self.next.as_ref().unwrap_or(&self.known);
                units.retain(|actor| {
                    let mut own = next.own.iter();
                    own.any(|own| own.actor == *actor && own.kind.is_unit())
                });
                let names: Vec<String> = units.iter().map(|it| self.name(*it, text)).collect();
                let said = fill(&words.note_skipped, &[&names.join(", ")]);
                (!names.is_empty()).then_some((said, None, false))
            }
            ShownEvent::TurnEnded { timer: true } => Some((words.note_timer.clone(), None, true)),
            ShownEvent::Eliminated { player } => {
                let name = &info.players[player.index()].name;
                plain(&fill(&words.note_eliminated, &[name]), None)
            }
            _ => None,
        }
    }
}

pub fn kind_name(text: &Text, kind: Kind) -> &str {
    match kind {
        Kind::Unit(unit) => &text.names.units[unit.0],
        Kind::Building(building) => &text.names.buildings[building as usize],
    }
}

/// Why something was refused, in words the player can use.
pub fn why(text: &Text, reason: Reason) -> Option<&str> {
    use rules::{combat::AttackLimit, command::Lock, route::RouteError};
    let words = &text.words;
    Some(match reason {
        Reason::Locked(lock) => match lock {
            Lock::Sighting => &words.lock_sighting,
            Lock::Contact => &words.lock_contact,
            Lock::Attack => &words.lock_attack,
            Lock::Repair => &words.lock_repair,
            Lock::Scan => &words.lock_scan,
            Lock::Transfer => &words.lock_transfer,
            Lock::Needed => &words.lock_needed,
            Lock::Ended => &words.lock_ended,
        },
        Reason::Attack(AttackLimit::OutOfRange) => &words.limit_range,
        Reason::Attack(AttackLimit::Blocked) => &words.limit_blocked,
        Reason::Attack(AttackLimit::WrongTarget | AttackLimit::Area | AttackLimit::NoArea) => {
            &words.limit_target
        }
        Reason::Attack(AttackLimit::Immune) => &words.limit_immune,
        Reason::Attack(AttackLimit::Parked) => &words.limit_parked,
        Reason::CannotLand => &words.block_land,
        Reason::CannotDive => &words.block_dive,
        Reason::NotInSight => &words.limit_sight,
        Reason::Indestructible => &words.limit_hq,
        Reason::Finished => &words.limit_ap,
        Reason::NotEnoughMoney => &words.block_money,
        Reason::NotEnoughSupply => &words.block_supply,
        Reason::NotUpgraded => &words.block_upgrade,
        Reason::SlotsFull => &words.block_slots,
        Reason::NotEnoughAp => &words.block_ap,
        Reason::NoExit => &words.block_exit,
        Reason::CannotUnload => &words.block_unload,
        Reason::CannotBoard => &words.block_board,
        Reason::NoRoom => &words.block_room,
        Reason::JustLanded => &words.block_landed,
        Reason::OfferTooSoon | Reason::OfferOpen => &words.block_offer,
        Reason::Route(RouteError::TooFar) => &words.route_far,
        Reason::Route(RouteError::StopTaken) => &words.route_taken,
        Reason::Route(_) => &words.route_blocked,
        _ => return None,
    })
}
