//! Runs one match: who is asked, what each device is shown, the clocks and saving.
//!
//! This part has no thread and no clock of its own. It is told how much time passed, so tests can
//! play whole matches in an instant. `run` puts it on a thread with a real clock.
#![forbid(unsafe_code)]

mod clock;
mod host;
mod saved;
pub mod skirmish;

pub use host::{Input, run};
pub use saved::{ResumeError, new_name, new_seed, resume};
pub use store::{Entry, library, list};

use filter::Viewer;
use rules::command::{Command, Handle, Order, PlayerId, Reason};
use serde::{Deserialize, Serialize};
use sim::{Event, EventKind, MatchCommand, Setup, StartError, State};
use store::Save;
use view::{
    Shown, View,
    message::{FromDevice, Match, ToDevice},
};

use clock::{Stage, TurnClock};

/// Position in the list of devices. The host's own is 0.
pub type DeviceId = usize;

#[derive(Debug)]
pub struct Session {
    info: Match,
    state: State,
    viewers: Vec<Viewer>,
    seats: Vec<Seat>,
    clock: Option<TurnClock>,
    devices: Vec<Device>,
    menu: bool,
    /// Who was at the screen when the menu opened, and may offer a draw or surrender in it.
    opened: Option<PlayerId>,
    save: Option<Save>,
    save_failed: bool,
    out: Vec<(DeviceId, ToDevice)>,
}

/// What one player has been shown.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Seat {
    /// The screen as they last saw it.
    seen: View,
    /// Everything since then.
    waiting: Vec<Shown>,
}

#[derive(Debug)]
struct Device {
    seats: Vec<PlayerId>,
    connected: bool,
    /// The player whose screen is on this device now.
    screen: Option<PlayerId>,
    /// The cover last sent, to send each only once.
    cover: Option<Option<PlayerId>>,
    over: bool,
}

impl Device {
    fn shared(&self) -> bool {
        self.seats.len() > 1
    }
}

/// What a match starts with.
#[derive(Debug)]
pub struct Start {
    pub info: Match,
    pub setup: Setup,
    /// The seats on each device, the host's own first. Every seat is on exactly one.
    pub devices: Vec<Vec<PlayerId>>,
}

impl Session {
    /// Starts a new match without a save. Add one with [`Session::save_in`].
    pub fn start(start: Start) -> Result<Self, StartError> {
        let (state, events) = State::start(start.setup)?;
        let mut viewers: Vec<Viewer> = state.players().map(Viewer::new).collect();
        let seats = viewers
            .iter_mut()
            .map(|viewer| Seat {
                waiting: viewer.release(&events),
                seen: viewer.view(&state),
            })
            .collect();
        let clock = TurnClock::for_group(&state, start.info.timer);
        Ok(Self::with(
            start.info,
            state,
            viewers,
            seats,
            clock,
            start.devices,
        ))
    }

    fn with(
        info: Match,
        state: State,
        viewers: Vec<Viewer>,
        seats: Vec<Seat>,
        clock: Option<TurnClock>,
        devices: Vec<Vec<PlayerId>>,
    ) -> Self {
        let mut all: Vec<PlayerId> = devices.iter().flatten().copied().collect();
        all.sort();
        assert!(all.into_iter().eq(state.players()), "one device per seat");
        assert_eq!(info.players.len(), viewers.len(), "one name per seat");
        let devices = devices.into_iter().map(|seats| Device {
            seats,
            connected: false,
            screen: None,
            cover: None,
            over: false,
        });
        Self {
            info,
            state,
            viewers,
            seats,
            clock,
            devices: devices.collect(),
            menu: false,
            opened: None,
            save: None,
            save_failed: false,
            out: Vec::new(),
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Messages to send, in order.
    pub fn take(&mut self) -> Vec<(DeviceId, ToDevice)> {
        std::mem::take(&mut self.out)
    }

    /// A device joined, for the first time or again. It gets its screen as last shown.
    pub fn connect(&mut self, device: DeviceId) {
        let joined = &mut self.devices[device];
        (joined.connected, joined.screen, joined.cover) = (true, None, None);
        joined.over = false;
        let yours = joined.seats.clone();
        let info = Box::new(self.info.clone());
        self.send(device, ToDevice::Match { info, yours });
        self.say_waiting();
        self.deliver();
    }

    pub fn disconnect(&mut self, device: DeviceId) {
        let gone = &mut self.devices[device];
        (gone.connected, gone.screen) = (false, None);
        self.say_waiting();
        self.send_clock();
    }

    pub fn receive(&mut self, device: DeviceId, message: &FromDevice) {
        match message {
            FromDevice::Ready(player) => self.ready(device, *player),
            FromDevice::Order(command) => self.order(device, command),
            FromDevice::Played if self.in_control(device) => {
                if let Some(clock) = &mut self.clock
                    && clock.stage != Stage::Running
                {
                    clock.stage = Stage::Running;
                    self.send_clock();
                }
            }
            FromDevice::Pause(on) if self.in_control(device) => {
                if let Some(clock) = &mut self.clock
                    && clock.stage == Stage::Running
                    && clock.pause(*on)
                {
                    self.send_clock();
                }
            }
            FromDevice::Menu(open) => self.menu(device, *open),
            FromDevice::Played | FromDevice::Pause(_) => {}
        }
    }

    /// Lets time pass and ends the turn when the timer runs out.
    pub fn pass(&mut self, milliseconds: u32) {
        if self.stopped() {
            return;
        }
        let one_device = self.one_device();
        let Some(clock) = &mut self.clock else {
            return;
        };
        let was = clock.running();
        let done = clock.pass(milliseconds, !one_device);
        if done {
            let (player, group) = self.state.open_group().expect("a clock needs a group");
            let closed = MatchCommand::GroupClosed { player, group };
            self.apply(&closed).expect("the open group can close");
        } else if clock.running() != was {
            self.send_clock();
        }
    }

    /// Milliseconds until something happens without input.
    pub fn next_change(&self) -> Option<u32> {
        let clock = self.clock.as_ref().filter(|_| !self.stopped())?;
        clock.next_change(!self.one_device())
    }

    /// Carries out a command in the simulation's own terms, saves it, then shows it. Players'
    /// orders arrive through [`Session::receive`], which checks who sent them.
    pub fn apply(&mut self, command: &MatchCommand) -> Result<(), Reason> {
        let before = self.state.open_group();
        let events = self.state.apply(command)?;
        for (viewer, seat) in self.viewers.iter_mut().zip(&mut self.seats) {
            seat.waiting.extend(viewer.release(&events));
        }
        if self.state.open_group() != before {
            self.clock = TurnClock::for_group(&self.state, self.info.timer);
        } else if let Some(clock) = &mut self.clock
            && let MatchCommand::Player(command) = command
            && Some(command.player) == before.map(|(player, _)| player)
        {
            // An order skips what is still being played, but pauses it brings stop the clock.
            clock.stage = Stage::Running;
            clock.allow_pauses(pauses(&events));
        }
        self.write();
        self.deliver();
        Ok(())
    }

    fn order(&mut self, device: DeviceId, command: &Command<Handle>) {
        let shared = self.devices[device].shared();
        let theirs = self.devices[device].seats.contains(&command.player);
        // On a shared device only the player at the screen can give orders.
        // The menu covers the screen, but has two orders of its own.
        let from_menu = self.menu
            && self.opened == Some(command.player)
            && matches!(command.order, Order::OfferDraw | Order::Surrender);
        let present = !shared || from_menu || self.devices[device].screen == Some(command.player);
        if !theirs || !present {
            return;
        }
        let number = command.number;
        if self.stopped() && !from_menu {
            let reason = None;
            return self.send(device, ToDevice::Refused { number, reason });
        }
        let viewer = &self.viewers[command.player.index()];
        // A handle this player never got can only come from a changed or broken client.
        let Some(known) = viewer.resolve(command) else {
            let reason = Some(Reason::NotYours);
            return self.send(device, ToDevice::Refused { number, reason });
        };
        if let Err(reason) = self.apply(&MatchCommand::Player(known)) {
            let reason = Some(reason);
            self.send(device, ToDevice::Refused { number, reason });
        }
    }

    fn ready(&mut self, device: DeviceId, player: PlayerId) {
        let asked = self.devices[device].cover == Some(Some(player));
        if !asked || self.menu || self.controller() != Some(player) {
            return;
        }
        self.devices[device].cover = None;
        self.show(device, player);
        self.send_clock();
    }

    fn menu(&mut self, device: DeviceId, open: bool) {
        // Online the menu never stops anything (M5).
        let over = self.state.outcome().is_some();
        if !self.one_device() || self.menu == open || open && over {
            return;
        }
        let screen = &mut self.devices[device];
        if open && screen.shared() && screen.screen.is_none() {
            return;
        }
        self.menu = open;
        if open {
            self.opened = screen.screen;
            // The device covers itself and forgets this screen, so closing asks for **Ready**.
            if screen.shared() {
                screen.screen = None;
            }
        } else {
            self.deliver();
        }
        self.send_clock();
    }

    /// The player whose group is open.
    fn controller(&self) -> Option<PlayerId> {
        self.state.open_group().map(|(player, _)| player)
    }

    fn in_control(&self, device: DeviceId) -> bool {
        let screen = self.devices[device].screen;
        !self.stopped() && screen.is_some() && screen == self.controller()
    }

    fn one_device(&self) -> bool {
        self.devices.len() == 1
    }

    /// Every clock stands still and no order is taken.
    fn stopped(&self) -> bool {
        self.menu || self.devices.iter().any(|device| !device.connected)
    }

    fn send(&mut self, device: DeviceId, message: ToDevice) {
        if self.devices[device].connected {
            self.out.push((device, message));
        }
    }

    fn say_waiting(&mut self) {
        if self.one_device() {
            return;
        }
        let waiting = self.devices.iter().any(|device| !device.connected);
        for device in 0..self.devices.len() {
            self.send(device, ToDevice::Waiting(waiting));
        }
    }

    /// Brings every device up to date with what its players may see now.
    fn deliver(&mut self) {
        let controller = self.controller();
        for index in 0..self.devices.len() {
            let device = &self.devices[index];
            if !device.connected || self.menu {
                continue;
            }
            if !device.shared() {
                let player = device.seats[0];
                match device.screen {
                    Some(_) => self.update(index, player),
                    None => self.show(index, player),
                }
            } else if let Some(outcome) = self.state.outcome() {
                if !device.over {
                    let device = &mut self.devices[index];
                    (device.over, device.screen) = (true, None);
                    self.send(index, ToDevice::Over(outcome));
                }
            } else if device.screen.is_some() && device.screen == controller {
                self.update(index, controller.expect("somebody is on the screen"));
            } else {
                let next = controller.filter(|player| device.seats.contains(player));
                if device.cover != Some(next) {
                    let device = &mut self.devices[index];
                    (device.screen, device.cover) = (None, Some(next));
                    self.send(index, ToDevice::Cover { next });
                }
            }
        }
        self.send_clock();
    }

    fn show(&mut self, device: DeviceId, player: PlayerId) {
        self.devices[device].screen = Some(player);
        let now = self.viewers[player.index()].view(&self.state);
        let seat = &mut self.seats[player.index()];
        let message = ToDevice::Show {
            before: Box::new(std::mem::replace(&mut seat.seen, now.clone())),
            events: std::mem::take(&mut seat.waiting),
            now: Box::new(now),
        };
        self.send(device, message);
    }

    /// Nothing is sent while nothing they may know happens.
    fn update(&mut self, device: DeviceId, player: PlayerId) {
        let seat = &mut self.seats[player.index()];
        if seat.waiting.is_empty() {
            return;
        }
        let now = self.viewers[player.index()].view(&self.state);
        seat.seen = now.clone();
        let message = ToDevice::Update {
            events: std::mem::take(&mut seat.waiting),
            now: Box::new(now),
        };
        self.send(device, message);
    }

    /// Tells the player in control, and nobody else, how the clock stands.
    fn send_clock(&mut self) {
        let Some(clock) = &self.clock else {
            return;
        };
        let message = ToDevice::Clock(view::message::Clock {
            left: clock.left,
            running: clock.running() && !self.stopped(),
        });
        for device in 0..self.devices.len() {
            let screen = self.devices[device].screen;
            if screen.is_some() && screen == self.controller() {
                self.send(device, message.clone());
            }
        }
    }
}

/// Sighting and contact pauses in what was just done.
fn pauses(events: &[Event]) -> u32 {
    let moved = events.iter().find_map(|event| match &event.kind {
        EventKind::Moved(moved) => Some(moved),
        _ => None,
    });
    moved.map_or(0, |moved| {
        let sighted = moved.steps.iter().filter(|step| !step.sighted.is_empty());
        sighted.count() as u32 + u32::from(moved.contact.is_some())
    })
}
