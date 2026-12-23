//! Words about units, buildings and results that the simulation and the views share.

use crate::{
    board::Spot,
    command::PlayerId,
    data::{Building, UnitId},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Unit(UnitId),
    Building(Building),
}

impl Kind {
    pub fn is_unit(self) -> bool {
        matches!(self, Self::Unit(_))
    }

    pub fn is_building(self) -> bool {
        matches!(self, Self::Building(_))
    }

    pub fn unit(self) -> Option<UnitId> {
        match self {
            Self::Unit(unit) => Some(unit),
            Self::Building(_) => None,
        }
    }

    pub fn building(self) -> Option<Building> {
        match self {
            Self::Unit(_) => None,
            Self::Building(building) => Some(building),
        }
    }
}

/// A unit or building where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Placed {
    pub kind: Kind,
    pub spot: Spot,
}

/// How a member starts its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Opening {
    CanAct,
    /// Has something to do, but rests. It can be woken while the group is open.
    Resting,
    /// Has nothing to do and cannot act until its next activation.
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Outcome {
    /// The last player left, and how the last opponent went out.
    Won {
        winner: PlayerId,
        by: Defeat,
    },
    /// Nobody survived the last check.
    NobodyLeft,
    TickLimit,
    /// Nobody can ever do anything again.
    Stalemate,
    /// Everyone still in the match agreed.
    Agreed,
}

/// Why a player is out. Only the final result may say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Defeat {
    /// Their original HQ was captured.
    HqCaptured,
    /// No units left, and no way to make any.
    NoUnits,
    Surrendered,
}
