//! What one player knows and what they are shown (13.16). Screens, sound, previews and AI use only
//! this. It holds no true IDs, no tick numbers and nothing that hints at something left out.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod event;
mod forecast;
pub mod message;
pub mod orders;
pub mod preview;

pub use event::{Seen, SeenShot, Shown, ShownEvent, ShownStep, Woken};
pub use forecast::{Entry, Forecast};

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome},
    board::{Board, Tile},
    command::{ActionNumber, GroupNumber, Handle, PlayerId, Reason},
    numbers::Quarters,
};

/// Everything one player may know now, enough to join or come back with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub you: PlayerId,
    pub board: Board,
    pub own: Vec<Own>,
    /// Enemies in sight, and markers where others were last seen.
    pub others: Vec<Other>,
    pub forecast: Forecast,
    /// Set while you are in control.
    pub turn: Option<Turn>,
    /// The number your next command must carry.
    pub next_command: u32,
    pub eliminated: Vec<PlayerId>,
    pub outcome: Option<Outcome>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Own {
    pub actor: Handle,
    pub kind: Kind,
    pub tile: Tile,
    /// `None` for HQs, which cannot be damaged.
    pub health: Option<u32>,
    pub rest: bool,
    /// A building an enemy unit occupies.
    pub suspended: bool,
    /// The building this unit has captured halfway.
    pub capturing: Option<Handle>,
    /// Set for members of your open group.
    pub activation: Option<Activation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activation {
    pub opening: Opening,
    pub ap: u32,
    /// Movement points used.
    pub used: Quarters,
    pub attacked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Other {
    pub actor: Handle,
    /// As last seen. `None` for the HQ of an eliminated player.
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    /// Only for units in sight.
    pub health: Option<u32>,
    /// False for a marker.
    pub in_sight: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub group: GroupNumber,
    /// Standing actions in order.
    pub actions: Vec<Standing>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub action: ActionNumber,
    pub actor: Handle,
    /// Why it cannot be undone now.
    pub blocked: Option<Reason>,
}
