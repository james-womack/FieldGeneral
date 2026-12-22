//! Words about units, buildings and results that the simulation and the views share.

use crate::{command::PlayerId, data::UnitId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Unit(UnitId),
    Hq,
}

/// How a member starts its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opening {
    CanAct,
    /// Has something to do, but rests. It can be woken while the group is open.
    Resting,
    /// Has nothing to do and cannot act until its next activation.
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Won(PlayerId),
    /// Nobody survived the last check.
    NobodyLeft,
    TickLimit,
}
