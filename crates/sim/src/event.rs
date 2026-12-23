//! What happened, with who could see each part at that moment (13.7). Later code never works out
//! past sight again.

use alloc::{collections::BTreeMap, vec::Vec};
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome, Placed},
    board::{Spot, Tile},
    command::{ActionNumber, ActorId, Command, GroupNumber, Job, OrderNumber, PlayerId},
    data::{UnitId, WeaponId},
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
        money: u32,
    },
    /// A group began. If it is not playable, it closed at once.
    Opened {
        player: PlayerId,
        group: GroupNumber,
        playable: bool,
        members: Vec<(ActorId, Opening)>,
        /// What each source paid just before, and the money after all of it.
        paid: Vec<(ActorId, u32)>,
        money: u32,
    },
    /// An activation this player sees began, so their countdowns refresh together.
    Forecast {
        player: PlayerId,
        /// Every actor they can see, in order.
        entries: Vec<Due>,
        /// Their own suspended buildings with the ticks each has left.
        frozen: Vec<(ActorId, u32)>,
        ticks_left: Option<u32>,
        /// Their undelivered orders by producer, as of now.
        orders: Vec<(ActorId, Vec<Undelivered>)>,
    },
    Moved(Moved),
    Attacked(Attacked),
    Bombarded(Bombarded),
    /// Work was ordered. It stays private and changes nothing until its group ends.
    WorkOrdered {
        player: PlayerId,
        action: ActionNumber,
        actor: ActorId,
        job: Job<ActorId>,
        /// The money taken now.
        paid: u32,
    },
    /// The first half of a construction, clearing or demolition is committed.
    WorkStarted {
        player: PlayerId,
        actor: ActorId,
        job: Job<ActorId>,
        /// Everyone else who sees the Engineer.
        seen: Players,
    },
    /// Work done halfway is lost. Construction gives half its price back.
    WorkLost {
        player: PlayerId,
        actor: ActorId,
        refund: u32,
    },
    /// An Engineer finished a building.
    Built {
        player: PlayerId,
        actor: ActorId,
        building: ActorId,
        kind: Kind,
        tile: Tile,
    },
    /// Forest or Swamp became Plains.
    Cleared {
        player: PlayerId,
        tile: Tile,
        seen: Players,
    },
    /// An own building was torn down.
    Demolished {
        player: PlayerId,
        building: ActorId,
        seen: Players,
    },
    ClaimOrdered {
        player: PlayerId,
        action: ActionNumber,
        actor: ActorId,
    },
    /// The unit now holds the Oil Well it stands on.
    Claimed {
        player: PlayerId,
        actor: ActorId,
        seen: Players,
    },
    Repaired(Repaired),
    Boarded(Boarded),
    Unloaded(Unloaded),
    /// Units went down with their craft. Opponents never learn of them.
    CargoLost {
        player: PlayerId,
        craft: ActorId,
        units: Vec<(ActorId, Kind)>,
    },
    Ordered {
        player: PlayerId,
        producer: ActorId,
        order: Undelivered,
        price: u32,
    },
    Canceled {
        player: PlayerId,
        producer: ActorId,
        number: OrderNumber,
        refund: u32,
        /// The order that moved up into the active slot, if one did, and its ticks.
        next: Option<(OrderNumber, u32)>,
    },
    /// A player learns that their unit came out of its producer, maybe some time ago (M8).
    Deployed {
        player: PlayerId,
        producer: ActorId,
        number: OrderNumber,
        unit: ActorId,
        kind: Kind,
        spot: Spot,
    },
    Upgraded {
        player: PlayerId,
        building: ActorId,
        price: u32,
        seen: Players,
    },
    Scanned {
        player: PlayerId,
        action: ActionNumber,
        actor: ActorId,
        /// Where it was scanned from, by a vessel or a Radar.
        from: Placed,
        found: Vec<ActorId>,
        /// Owners of submarines that sonar found. They notice who scanned.
        heard: Players,
    },
    /// Every order of a producer that was captured or destroyed is paid back.
    OrdersLost {
        player: PlayerId,
        producer: ActorId,
        refund: u32,
    },
    /// Someone offered a draw, which counts as their agreement.
    DrawOffered {
        player: PlayerId,
    },
    DrawAnswered {
        player: PlayerId,
        agree: bool,
    },
    /// Refused or run out. An offer that ran out is noticed at the next refresh.
    DrawClosed {
        expired: bool,
    },
    Surrendered {
        player: PlayerId,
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
        money: u32,
    },
    Eliminated {
        player: PlayerId,
    },
    Ended(Outcome),
}

/// One order as its owner may know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Undelivered {
    pub number: OrderNumber,
    pub unit: UnitId,
    /// Ticks of work left, 0 once finished.
    pub left: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Repaired {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub actor: ActorId,
    pub target: ActorId,
    pub target_kind: Kind,
    pub at: Spot,
    pub amount: u32,
    pub health: u32,
    /// Whether the limit of the target cut the amount short.
    pub cut: bool,
    /// Opponents who saw the target.
    pub seen: Players,
}

/// A unit got on a craft.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Boarded {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub passenger: ActorId,
    pub kind: Kind,
    pub from: Tile,
    /// Opponents who saw the unit.
    pub from_seen: Players,
    pub craft: ActorId,
    pub craft_kind: Kind,
    pub at: Spot,
    /// Opponents who saw the craft.
    pub craft_seen: Players,
}

/// A unit got off a craft, or tried to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Unloaded {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub craft: ActorId,
    pub craft_kind: Kind,
    pub at: Spot,
    pub craft_seen: Players,
    pub passenger: ActorId,
    pub kind: Kind,
    pub health: u32,
    pub tile: Tile,
    /// Opponents who see that tile.
    pub seen: Players,
    /// Ticks until its next turn, and its speed.
    pub left: u32,
    pub speed: u32,
    /// The hidden enemy that stood in the way. The unit is still aboard then.
    pub contact: Option<ActorId>,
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
    pub from: Spot,
    /// Opponents who saw the unit before its first step.
    pub from_seen: Players,
    /// Every tile entered. Landing, diving and surfacing are a last step on the same tile.
    pub steps: Vec<Step>,
    /// The enemy that ended the move.
    pub contact: Option<ActorId>,
    /// Differs from the last step if contact left the unit in a taken spot.
    pub stop: Spot,
    pub stop_seen: Players,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Step {
    pub spot: Spot,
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
    pub from: Spot,
    /// Opponents who saw the shooter, always including the target's owner.
    pub shooter_seen: Players,
    pub weapon: WeaponId,
    pub target: ActorId,
    pub target_kind: Kind,
    pub target_owner: PlayerId,
    pub at: Spot,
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
    /// One of its orders finished or was removed.
    Orders,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClosedBy {
    End,
    Timer,
}

/// An area attack with everything it hit, seen by the shooter or not.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Bombarded {
    pub player: PlayerId,
    pub action: ActionNumber,
    pub shooter: ActorId,
    pub shooter_kind: Kind,
    pub from: Spot,
    /// Opponents who saw the shooter.
    pub shooter_seen: Players,
    pub weapon: WeaponId,
    pub at: Tile,
    /// Opponents who saw the ground it fell on.
    pub at_seen: Players,
    pub hits: Vec<Hit>,
}

/// One target of a blast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Hit {
    pub target: ActorId,
    pub kind: Kind,
    pub owner: PlayerId,
    pub at: Spot,
    /// Everyone who is told of it: its owner and whoever saw it, the shooter's player too.
    pub seen: Players,
    pub damage: u32,
    pub health_left: u32,
}
