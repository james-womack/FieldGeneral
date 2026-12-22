//! What happened, with who could see each part at that moment (13.7). Later code never works out
//! past sight again.

use alloc::{collections::BTreeMap, vec::Vec};
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome},
    board::Tile,
    command::{ActionNumber, ActorId, Command, GroupNumber, PlayerId},
    data::WeaponId,
};

use crate::state::Known;

/// Everything that changes a match, in the order the host fixed (13.12).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatchCommand {
    Player(Command<ActorId>),
    /// The session's timer ran out.
    GroupClosed {
        player: PlayerId,
        group: GroupNumber,
    },
}

/// A set of players.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Players(u8);

impl Players {
    pub fn add(&mut self, player: PlayerId) {
        self.0 |= 1 << player.0;
    }

    pub fn has(self, player: PlayerId) -> bool {
        self.0 & (1 << player.0) != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Event {
    pub tick: u32,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventKind {
    /// What a player knows before the first tick.
    Placed {
        player: PlayerId,
        own: Vec<ActorId>,
        known: BTreeMap<ActorId, Known>,
    },
    /// A group began. If it is not playable, it closed at once.
    Opened {
        player: PlayerId,
        group: GroupNumber,
        playable: bool,
        members: Vec<(ActorId, Opening)>,
    },
    /// An activation this player sees began, so their countdowns refresh together.
    Forecast {
        player: PlayerId,
        /// Every actor they can see, in order.
        entries: Vec<Due>,
        /// Their own suspended buildings with the ticks each has left.
        frozen: Vec<(ActorId, u32)>,
        ticks_left: Option<u32>,
    },
    Moved(Moved),
    Attacked(Attacked),
    /// A capture was ordered. It stays private and changes nothing until its group ends.
    CaptureOrdered {
        player: PlayerId,
        action: ActionNumber,
        actor: ActorId,
        building: ActorId,
    },
    /// The first half of a capture is committed. The building's owner is warned.
    CaptureStarted {
        player: PlayerId,
        actor: ActorId,
        building: ActorId,
        owner: Option<PlayerId>,
    },
    /// The building changed hands.
    Captured {
        player: PlayerId,
        building: ActorId,
        from: Option<PlayerId>,
    },
    /// An enemy unit stayed on the building, so it stops working.
    Suspended {
        building: ActorId,
        owner: PlayerId,
        /// Everyone but the owner who sees it.
        seen: Players,
    },
    /// The occupier is gone. Its countdown goes on from where it stopped.
    Released {
        building: ActorId,
        owner: PlayerId,
    },
    Undone {
        player: PlayerId,
        action: ActionNumber,
        actor: ActorId,
    },
    /// The action is permanent. Opponents may now be shown what they saw of it.
    Committed {
        player: PlayerId,
        action: ActionNumber,
    },
    /// A change in which enemies a player sees or remembers.
    Sight {
        player: PlayerId,
        actor: ActorId,
        change: SightChange,
    },
    RestSet {
        player: PlayerId,
        actor: ActorId,
        on: bool,
    },
    /// Rest ended by itself.
    Woke {
        player: PlayerId,
        actor: ActorId,
        cause: WakeCause,
    },
    /// A playable group ended.
    Closed {
        player: PlayerId,
        group: GroupNumber,
        by: ClosedBy,
    },
    Eliminated {
        player: PlayerId,
    },
    Ended(Outcome),
}

/// One timeline entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Due {
    pub actor: ActorId,
    pub owner: PlayerId,
    pub remaining: u32,
    pub speed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Moved {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub actor: ActorId,
    pub kind: Kind,
    pub from: Tile,
    /// Opponents who saw the unit before its first step.
    pub from_seen: Players,
    /// Every tile entered.
    pub steps: Vec<Step>,
    /// The enemy that ended the move.
    pub contact: Option<ActorId>,
    /// Differs from the last step if contact left the unit on a taken tile.
    pub stop: Tile,
    pub stop_seen: Players,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Step {
    pub tile: Tile,
    /// Opponents who saw the unit here.
    pub seen: Players,
    /// Enemies this step revealed to the mover for the first time in this move.
    pub sighted: Vec<ActorId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Attacked {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub shooter: ActorId,
    pub shooter_kind: Kind,
    pub from: Tile,
    /// Opponents who saw the shooter, always including the target's owner.
    pub shooter_seen: Players,
    pub weapon: WeaponId,
    pub target: ActorId,
    pub target_kind: Kind,
    pub target_owner: PlayerId,
    pub at: Tile,
    /// Opponents who saw the target, always including its owner.
    pub target_seen: Players,
    pub damage: u32,
    pub health_left: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SightChange {
    /// Now in sight, with the ticks until its next activation.
    Gained {
        known: Known,
        due: Option<(u32, u32)>,
    },
    /// Out of sight or destroyed. A marker stays if the player cannot see that tile is empty.
    Lost { marker: Option<Known> },
    /// The remembered tile turned out to be empty.
    Cleared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WakeCause {
    Damaged,
    Detected(ActorId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClosedBy {
    End,
    Timer,
}
