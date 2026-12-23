//! Shown events, the only source for screens, sound, logs and AI memory.

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome},
    board::{Layer, Spot, Tile},
    command::{ActionNumber, GroupNumber, Handle, Job, OrderNumber, PlayerId},
    data::WeaponId,
};

use crate::{
    Undelivered,
    forecast::{Entry, Forecast},
};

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
        /// Money since your last turn, from each source.
        received: Vec<(Handle, u32)>,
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
        stop: Spot,
    },
    /// An opponent's move. Each part is one stretch in sight, with nothing said about the rest.
    SeenMove {
        actor: Handle,
        owner: PlayerId,
        kind: Kind,
        parts: Vec<Vec<Spot>>,
    },
    Shot(SeenShot),
    /// Your unit got on a craft.
    Boarded {
        action: ActionNumber,
        passenger: Handle,
        craft: Handle,
    },
    /// Your unit got off, or stayed aboard because of an enemy hidden there.
    Unloaded {
        action: ActionNumber,
        craft: Handle,
        passenger: Seen,
        contact: Option<Handle>,
    },
    /// An opponent's unit was seen to board. The craft is left out if it was not in sight.
    SeenBoarding {
        passenger: Seen,
        craft: Option<Seen>,
    },
    SeenUnloading {
        passenger: Seen,
        craft: Option<Seen>,
    },
    /// Your units went down with their craft.
    CargoLost {
        craft: Handle,
        units: Vec<(Handle, Kind)>,
    },
    /// An area attack, yours or not.
    Blast(SeenBlast),
    /// Your own order to capture, build, clear or demolish. It takes effect when the turn ends.
    WorkOrdered {
        action: ActionNumber,
        actor: Handle,
        job: Job<Handle>,
        /// Money taken now.
        paid: u32,
    },
    /// Your Engineer can finish its job on its next activation.
    WorkStarted {
        actor: Handle,
        job: Job<Handle>,
    },
    /// An enemy Engineer in sight is at work. Nothing says on what.
    SeenWork {
        actor: Handle,
    },
    /// A job done halfway was lost.
    WorkLost {
        actor: Handle,
        refund: u32,
    },
    /// Your Engineer finished this building.
    Built {
        actor: Handle,
        building: Seen,
    },
    Cleared {
        tile: Tile,
    },
    /// A building in sight was torn down by its owner.
    Demolished {
        building: Handle,
    },
    ClaimOrdered {
        action: ActionNumber,
        actor: Handle,
    },
    /// A unit in sight, yours or not, now holds its Oil Well.
    Claimed {
        actor: Handle,
    },
    /// A unit or building in sight was repaired. The one who did it is named only to its owner.
    Repaired {
        actor: Option<Handle>,
        target: Handle,
        amount: u32,
        health: u32,
    },
    Ordered {
        producer: Handle,
        order: Undelivered,
        price: u32,
    },
    OrderCanceled {
        producer: Handle,
        number: OrderNumber,
        refund: u32,
    },
    /// Every order of a producer you lost was paid back.
    OrdersLost {
        producer: Handle,
        refund: u32,
    },
    /// Your unit came out of its producer since your last forecast.
    Deployed {
        producer: Handle,
        number: OrderNumber,
        unit: Seen,
    },
    /// A producer in sight got its upgrade. Only its owner is told the price.
    Upgraded {
        building: Handle,
        price: Option<u32>,
    },
    /// Your Radar or sonar scan, with the enemies only it shows.
    Scanned {
        actor: Handle,
        found: Vec<Handle>,
    },
    /// Sonar found a submerged submarine of yours, which hears who scanned.
    SeenScan {
        scanner: Seen,
    },
    DrawOffered {
        by: PlayerId,
    },
    /// Your own answer.
    DrawAnswered {
        agree: bool,
    },
    DrawClosed,
    /// Your own surrender. It counts when the current turn ends.
    Surrendered,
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
    /// A landing, a dive or a way up is a step on the same tile.
    pub spot: Spot,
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
    pub layer: Layer,
}

/// An attack, with only the ends the viewer saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenShot {
    pub shooter: Option<Seen>,
    pub weapon: WeaponId,
    /// The target, its damage and the health it has left.
    pub target: Option<(Seen, u32, u32)>,
}

/// An area attack, with only what the viewer saw of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenBlast {
    pub shooter: Option<Seen>,
    pub weapon: WeaponId,
    /// Where it fell, if that ground was in sight.
    pub at: Option<Tile>,
    /// Everything seen to be hit, with the damage and the health left.
    pub hits: Vec<(Seen, u32, u32)>,
}

/// Why Rest ended by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Woken {
    Damaged,
    Detected(Handle),
    /// One of its orders finished or was removed.
    Orders,
}
