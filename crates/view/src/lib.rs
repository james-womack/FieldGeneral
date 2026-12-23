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

pub use event::{Seen, SeenBlast, SeenShot, Shown, ShownEvent, ShownStep, Woken};
pub use forecast::{Entry, Forecast};

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome, Placed},
    board::{Board, Layer, Spot, Tile},
    command::{ActionNumber, GroupNumber, Handle, Job, OrderNumber, PlayerId, Reason},
    data::UnitId,
    numbers::Quarters,
};

/// Everything one player may know now, enough to join or come back with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub you: PlayerId,
    /// The land as you last saw it.
    pub board: Board,
    /// Your original HQ.
    pub hq: Handle,
    pub own: Vec<Own>,
    /// Enemies in sight, and markers where others were last seen.
    pub others: Vec<Other>,
    pub forecast: Forecast,
    /// Yours alone. It changes only together with what tells you about it.
    pub money: u32,
    pub draw: DrawOffer,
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
    pub layer: Layer,
    /// `None` for HQs, which cannot be damaged.
    pub health: Option<u32>,
    pub rest: bool,
    /// A building an enemy unit occupies.
    pub suspended: bool,
    /// Work this unit has done halfway.
    pub job: Option<Job<Handle>>,
    /// Holds the Oil Well it stands on.
    pub claims: bool,
    /// A producer with its upgrade.
    pub advanced: bool,
    /// Undelivered orders of a producer, the active one first.
    pub orders: Vec<Undelivered>,
    /// Units aboard, in the order they came.
    pub aboard: Vec<Passenger>,
    /// Got off a craft, and cannot board again before its next turn.
    pub landed: bool,
    /// Work or a claim is ordered and takes effect when the turn ends.
    pub ordered: bool,
    /// Set for members of your open group.
    pub activation: Option<Activation>,
}

/// One of your units aboard a craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passenger {
    pub actor: Handle,
    pub unit: UnitId,
    pub health: u32,
    /// Ticks until its next turn once it gets off, at least 1.
    pub left: u32,
}

/// One of your orders, as of your last forecast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Undelivered {
    pub number: OrderNumber,
    pub unit: UnitId,
    /// Ticks of work left. 0 if it is finished and waits for room.
    pub left: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawOffer {
    /// Whether you agree to the open offer. `None` without one.
    pub open: Option<bool>,
    /// Whether you can offer one now.
    pub may_offer: bool,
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
    /// As last seen. `None` for neutral buildings.
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    pub layer: Layer,
    /// Units only in sight, buildings as last seen, and never for HQs.
    pub health: Option<u32>,
    /// Holds an Oil Well. Known only while it is in sight, like `working`.
    pub claims: bool,
    /// Builds, clears or demolishes something.
    pub working: bool,
    /// A producer seen with its upgrade.
    pub advanced: bool,
    /// False for a marker.
    pub in_sight: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub group: GroupNumber,
    /// Standing actions in order.
    pub actions: Vec<Standing>,
    /// Tiles that Radar shows until the turn ends.
    pub scanned: Vec<Tile>,
    /// Tiles where sonar shows submerged submarines until the turn ends.
    pub pinged: Vec<Tile>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub action: ActionNumber,
    pub actor: Handle,
    /// Why it cannot be undone now.
    pub blocked: Option<Reason>,
}

impl Own {
    pub fn placed(&self) -> Placed {
        Placed {
            kind: self.kind,
            spot: Spot::new(self.tile, self.layer),
        }
    }
}

impl Other {
    pub fn placed(&self) -> Placed {
        Placed {
            kind: self.kind,
            spot: Spot::new(self.tile, self.layer),
        }
    }
}
