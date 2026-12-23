//! What the session and a player's device tell each other. One device or two, the messages are the
//! same, so there is one path to build and test (13.4).
//!
//! Times are left over, in milliseconds. No clock is ever compared between computers.

use alloc::{boxed::Box, string::String, vec::Vec};

use rules::{
    actor::Outcome,
    command::{Command, Handle, PlayerId, Reason},
    data::Data,
};
use serde::{Deserialize, Serialize};

use crate::{Shown, View};

/// What everyone knows from the lobby.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Match {
    pub map: String,
    /// In seat order.
    pub players: Vec<Person>,
    pub timer: Option<Timer>,
    pub data: Data,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    Blue,
    Red,
    Green,
    Purple,
    Orange,
    Yellow,
    Pink,
    Black,
}

impl Color {
    pub const ALL: [Self; 8] = [
        Self::Blue,
        Self::Red,
        Self::Green,
        Self::Purple,
        Self::Orange,
        Self::Yellow,
        Self::Pink,
        Self::Black,
    ];
}

/// Seconds for the first member of a group and for each further one (9.18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    pub base: u32,
    pub bonus: u32,
}

impl Timer {
    pub const FAST: Self = Self {
        base: 30,
        bonus: 15,
    };
    pub const STANDARD: Self = Self {
        base: 60,
        bonus: 30,
    };
    pub const SLOW: Self = Self {
        base: 120,
        bonus: 60,
    };

    /// Skipped and resting members count too.
    pub fn milliseconds(self, members: usize) -> u32 {
        let more = u32::try_from(members.saturating_sub(1)).unwrap_or(u32::MAX);
        let seconds = self.bonus.saturating_mul(more).saturating_add(self.base);
        seconds.saturating_mul(1000)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToDevice {
    /// First, and again after joining a second time.
    Match {
        info: Box<Match>,
        /// The seats played on this device.
        yours: Vec<PlayerId>,
    },
    /// Only for a shared device. Remove everything about the last player, then name the next one
    /// and wait for **Ready**. `None` while nobody here is next.
    Cover { next: Option<PlayerId> },
    /// One player's screen as they last saw it, what happened since, and how it looks now.
    Show {
        before: Box<View>,
        events: Vec<Shown>,
        now: Box<View>,
    },
    /// The same screen goes on.
    Update { events: Vec<Shown>, now: Box<View> },
    /// An order was refused and changed nothing. No reason means that the match is waiting.
    Refused { number: u32, reason: Option<Reason> },
    /// Only for the player in control.
    Clock(Clock),
    /// Whether the match waits for a device that lost its connection.
    Waiting(bool),
    /// The last change is not on the disk, so closing the game now would lose it.
    SaveFailed,
    /// Only for a shared device, which shows the result to everyone at once.
    Over(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clock {
    /// `None` with the timer off.
    pub left: Option<u32>,
    pub running: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FromDevice {
    /// The named player has the device to themselves.
    Ready(PlayerId),
    Order(Command<Handle>),
    /// Everything sent so far has been played or skipped, so the turn timer can start.
    Played,
    /// The screen pauses for a sighting or contact, or goes on. The session limits the total.
    Pause(bool),
    /// The menu opened or closed. It stops a match on one device only.
    Menu(bool),
}
