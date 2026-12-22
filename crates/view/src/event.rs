//! Shown events, the only source for screens, sound, logs and AI memory.

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome},
    board::Tile,
    command::{ActionNumber, GroupNumber, Handle, PlayerId},
    data::WeaponId,
};

use crate::forecast::{Entry, Forecast};

/// One shown event, numbered per viewer without gaps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    pub number: u32,
    pub event: ShownEvent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShownEvent {
    /// An activation you can see began.
    Forecast(Forecast),
    /// You are in control. Every member counts for the turn timer.
    TurnStarted {
        group: GroupNumber,
        members: Vec<(Handle, Opening)>,
    },
    /// Your group had nothing to do, or rested, and closed at once.
    TurnSkipped {
        members: Vec<(Handle, Opening)>,
    },
    /// Your turn is over, by **End** or the timer.
    TurnEnded {
        timer: bool,
    },
    /// Your own move with everything it found.
    Moved {
        action: ActionNumber,
        actor: Handle,
        steps: Vec<ShownStep>,
        /// The enemy that ended the move.
        contact: Option<Handle>,
        stop: Tile,
    },
    /// An opponent's move. Each part is one stretch in sight, with nothing said about the rest.
    SeenMove {
        actor: Handle,
        owner: PlayerId,
        kind: Kind,
        parts: Vec<Vec<Tile>>,
    },
    Shot(SeenShot),
    /// Your own order to capture. It takes effect when the turn ends.
    CaptureOrdered {
        action: ActionNumber,
        actor: Handle,
        building: Handle,
    },
    /// Your unit holds the building and can finish the capture on its next activation.
    CaptureStarted {
        actor: Handle,
        building: Handle,
    },
    /// Someone has begun to capture your building. Nothing says who or how.
    CaptureWarning {
        building: Handle,
    },
    /// The building is yours.
    Captured {
        building: Handle,
    },
    /// Your building was captured.
    BuildingLost {
        building: Handle,
    },
    /// An enemy unit stands on the building, so it does nothing for its owner.
    Suspended {
        building: Handle,
    },
    /// Your building works again.
    Released {
        building: Handle,
    },
    Undone {
        action: ActionNumber,
        actor: Handle,
    },
    /// An enemy came into sight.
    Spotted {
        seen: Seen,
        /// Only for units.
        health: Option<u32>,
        /// `None` if it never activates.
        entry: Option<Entry>,
    },
    /// An enemy left sight or was destroyed.
    LostSight {
        actor: Handle,
        marker: Option<Seen>,
    },
    /// A marker's tile turned out to be empty.
    MarkerCleared {
        actor: Handle,
    },
    RestSet {
        actor: Handle,
        on: bool,
    },
    Woke {
        actor: Handle,
        cause: Woken,
    },
    Eliminated {
        player: PlayerId,
    },
    Ended(Outcome),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownStep {
    pub tile: Tile,
    /// Enemies sighted here. Each pauses the move and locks it.
    pub sighted: Vec<Handle>,
}

/// An actor at a place where the viewer saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub actor: Handle,
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
}

/// An attack, with only the ends the viewer saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenShot {
    pub shooter: Option<Seen>,
    pub weapon: WeaponId,
    /// The target, its damage and the health it has left.
    pub target: Option<(Seen, u32, u32)>,
}

/// Why Rest ended by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Woken {
    Damaged,
    Detected(Handle),
}
