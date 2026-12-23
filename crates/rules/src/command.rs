//! Names of players and actors, and the commands every player, AI and network message uses (13.6).

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::{
    board::{Direction, Tile},
    combat::AttackLimit,
    data::{Building, UnitId},
    route::RouteError,
};

/// A player's place in the match, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

impl PlayerId {
    pub fn index(self) -> usize {
        self.0.into()
    }
}

/// The true name of a unit or building, made from where it came from and never used again.
/// It never leaves the host, players get a [`Handle`] instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ActorId {
    /// The unit that started on this tile.
    StartUnit(Tile),
    /// The building placed on this tile by the map.
    StartBuilding(Tile),
    /// The unit from an order of the producer on this tile. Numbers are never used twice there.
    Trained { at: Tile, number: OrderNumber },
    /// A building an Engineer finished on this tile.
    Built { at: Tile, number: OrderNumber },
}

/// Counts what was ordered or built on one tile, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OrderNumber(pub u32);

/// Work on the unit's own tile that takes two activations in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Job<Name> {
    /// Takes the building.
    Capture(Name),
    /// Constructs one.
    Build(Building),
    /// Turns Forest or Swamp into Plains.
    Clear,
    /// Tears an own building down.
    Demolish(Name),
}

impl<Name: Copy> Job<Name> {
    pub fn rename<New>(self, mut name: impl FnMut(Name) -> Option<New>) -> Option<Job<New>> {
        Some(match self {
            Self::Capture(building) => Job::Capture(name(building)?),
            Self::Build(building) => Job::Build(building),
            Self::Clear => Job::Clear,
            Self::Demolish(building) => Job::Demolish(name(building)?),
        })
    }

    /// Whether opponents who detect the unit see it at work (7.40).
    pub fn shows(self) -> bool {
        !matches!(self, Self::Capture(_))
    }
}

/// One viewer's name for a unit or building, counted in the order that viewer saw them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Handle(pub u32);

/// Counts one player's own groups from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GroupNumber(pub u32);

/// Counts the actions of one group from 1. Undone numbers are not used again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ActionNumber(pub u32);

/// What a player orders. Players name actors by [`Handle`], the simulation by [`ActorId`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Command<Name> {
    pub player: PlayerId,
    /// Counts the player's accepted commands from 0, so late and repeated ones are refused.
    pub number: u32,
    pub order: Order<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Order<Name> {
    /// Something only the player in control can do.
    InGroup {
        group: GroupNumber,
        order: GroupOrder<Name>,
    },
    /// Sets an actor to Rest or wakes it, at any time.
    Rest { actor: Name, on: bool },
    /// Gives up at the next result check. It cannot be taken back.
    Surrender,
    /// Offers a draw. The match ends once everybody still in it agrees.
    OfferDraw,
    /// Answers an open offer. Nothing happens if it has run out meanwhile.
    AnswerDraw { agree: bool },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GroupOrder<Name> {
    /// Every tile to enter, in order, without the starting tile.
    Move {
        actor: Name,
        route: Vec<Tile>,
    },
    Attack {
        actor: Name,
        /// Position in the unit's list of weapons.
        weapon: usize,
        target: Name,
    },
    /// Ends a move, which may have no steps, on an own Airfield or Carrier under the last tile.
    Land {
        actor: Name,
        route: Vec<Tile>,
    },
    Dive {
        actor: Name,
    },
    Surface {
        actor: Name,
    },
    /// Fires an area weapon at a tile in sight, whoever stands there.
    Bombard {
        actor: Name,
        weapon: usize,
        at: Tile,
    },
    /// Works where the actor stands, over two activations in a row.
    Work {
        actor: Name,
        job: Job<Name>,
    },
    /// Holds the Oil Well the actor stands on.
    Claim {
        actor: Name,
    },
    Repair {
        actor: Name,
        target: Name,
    },
    /// One of the two takes the other aboard or gets on, whoever has the turn.
    Board {
        actor: Name,
        passenger: Name,
        craft: Name,
    },
    /// Lets a passenger off next to the craft.
    Unload {
        actor: Name,
        passenger: Name,
        at: Tile,
    },
    /// Orders a unit from a producer.
    Produce {
        actor: Name,
        unit: UnitId,
        /// Where it should come out, if that is free.
        exit: Option<Direction>,
    },
    /// Takes an undelivered order back. Its producer needs no activation.
    Cancel {
        producer: Name,
        order: OrderNumber,
    },
    /// Gives a producer its advanced tier.
    Upgrade {
        actor: Name,
    },
    /// Shows everything around a Radar until the group ends.
    Scan {
        actor: Name,
    },
    Undo {
        action: ActionNumber,
    },
    End,
}

impl<Name: Copy> Command<Name> {
    /// The same command with every actor renamed. `None` if one has no new name.
    pub fn rename<New>(&self, mut name: impl FnMut(Name) -> Option<New>) -> Option<Command<New>> {
        let order = match &self.order {
            Order::Surrender => Order::Surrender,
            Order::OfferDraw => Order::OfferDraw,
            Order::AnswerDraw { agree } => Order::AnswerDraw { agree: *agree },
            Order::Rest { actor, on } => Order::Rest {
                actor: name(*actor)?,
                on: *on,
            },
            Order::InGroup { group, order } => Order::InGroup {
                group: *group,
                order: match order {
                    GroupOrder::Move { actor, route } => GroupOrder::Move {
                        actor: name(*actor)?,
                        route: route.clone(),
                    },
                    GroupOrder::Land { actor, route } => GroupOrder::Land {
                        actor: name(*actor)?,
                        route: route.clone(),
                    },
                    GroupOrder::Dive { actor } => GroupOrder::Dive {
                        actor: name(*actor)?,
                    },
                    GroupOrder::Surface { actor } => GroupOrder::Surface {
                        actor: name(*actor)?,
                    },
                    GroupOrder::Attack {
                        actor,
                        weapon,
                        target,
                    } => GroupOrder::Attack {
                        actor: name(*actor)?,
                        weapon: *weapon,
                        target: name(*target)?,
                    },
                    GroupOrder::Bombard { actor, weapon, at } => GroupOrder::Bombard {
                        actor: name(*actor)?,
                        weapon: *weapon,
                        at: *at,
                    },
                    GroupOrder::Work { actor, job } => GroupOrder::Work {
                        actor: name(*actor)?,
                        job: job.rename(&mut name)?,
                    },
                    GroupOrder::Claim { actor } => GroupOrder::Claim {
                        actor: name(*actor)?,
                    },
                    GroupOrder::Repair { actor, target } => GroupOrder::Repair {
                        actor: name(*actor)?,
                        target: name(*target)?,
                    },
                    GroupOrder::Board {
                        actor,
                        passenger,
                        craft,
                    } => GroupOrder::Board {
                        actor: name(*actor)?,
                        passenger: name(*passenger)?,
                        craft: name(*craft)?,
                    },
                    GroupOrder::Unload {
                        actor,
                        passenger,
                        at,
                    } => GroupOrder::Unload {
                        actor: name(*actor)?,
                        passenger: name(*passenger)?,
                        at: *at,
                    },
                    GroupOrder::Produce { actor, unit, exit } => GroupOrder::Produce {
                        actor: name(*actor)?,
                        unit: *unit,
                        exit: *exit,
                    },
                    GroupOrder::Cancel { producer, order } => GroupOrder::Cancel {
                        producer: name(*producer)?,
                        order: *order,
                    },
                    GroupOrder::Upgrade { actor } => GroupOrder::Upgrade {
                        actor: name(*actor)?,
                    },
                    GroupOrder::Scan { actor } => GroupOrder::Scan {
                        actor: name(*actor)?,
                    },
                    GroupOrder::Undo { action } => GroupOrder::Undo { action: *action },
                    GroupOrder::End => GroupOrder::End,
                },
            },
        };
        Some(Command {
            player: self.player,
            number: self.number,
            order,
        })
    }
}

/// What a rejection may say. Only facts the player already knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reason {
    MatchOver,
    NotPlaying,
    /// Late, repeated or out of order.
    WrongNumber,
    /// Another player is in control, or nobody.
    NotYourTurn,
    /// Meant for an earlier group.
    OldGroup,
    NotYours,
    /// Skipped, or not part of this group.
    CannotAct,
    Resting,
    /// Has attacked or used all its AP.
    Finished,
    Route(RouteError),
    /// Only foot units on a building of someone else, or of nobody, can capture.
    NothingToCapture,
    /// Only ground units on an Oil Well they do not hold yet.
    NothingToClaim,
    /// Only Engineers, on free Plains or Road without an Oil Well.
    CannotBuildHere,
    /// Only Engineers, in Forest or Swamp.
    NothingToClear,
    /// Only Engineers, on an own building other than an HQ.
    NothingToDemolish,
    /// Not a kind it repairs, too far away or undamaged.
    CannotRepair,
    /// Not next to each other in the right way, or the unit has something else to do.
    CannotBoard,
    /// The craft is full or never carries such a unit.
    NoRoom,
    /// It got off since its last turn began.
    JustLanded,
    /// Nobody can get off there.
    CannotUnload,
    /// This building never makes that unit.
    WrongProducer,
    /// Only after an upgrade.
    NotUpgraded,
    /// It has its upgrade, or there is none.
    CannotUpgrade,
    /// Both slots hold an order.
    SlotsFull,
    NoSuchOrder,
    /// Only Radars, and vessels with sonar.
    CannotScan,
    /// Only over an own Airfield that works and is free, or a Carrier with room for it.
    CannotLand,
    /// Only submarines, and only from the other depth.
    CannotDive,
    NotEnoughAp,
    NotEnoughMoney,
    NotEnoughSupply,
    /// No legal land in that direction.
    NoExit,
    /// A draw is on offer already.
    OfferOpen,
    /// It is too soon after the last offer.
    OfferTooSoon,
    NoSuchWeapon,
    NotInSight,
    /// HQs and neutral buildings can never be damaged.
    Indestructible,
    Attack(AttackLimit),
    NoSuchAction,
    Locked(Lock),
    /// A later action would no longer work, or would turn out differently.
    NeededBy(ActionNumber),
}

/// Why an action can never be undone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lock {
    /// It sighted an enemy.
    Sighting,
    /// It ran into an enemy.
    Contact,
    Attack,
    /// It repaired another unit.
    Repair,
    /// Someone got on or off.
    Transfer,
    /// A scan was run.
    Scan,
    /// A permanent action needed it.
    Needed,
    /// Its group has ended.
    Ended,
}
