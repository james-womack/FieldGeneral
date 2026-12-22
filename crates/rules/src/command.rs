//! Names of players and actors, and the commands every player, AI and network message uses (13.6).

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::{board::Tile, combat::AttackLimit, route::RouteError};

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
    /// Takes the building the actor stands on, over two activations in a row.
    Capture {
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
                    GroupOrder::Attack {
                        actor,
                        weapon,
                        target,
                    } => GroupOrder::Attack {
                        actor: name(*actor)?,
                        weapon: *weapon,
                        target: name(*target)?,
                    },
                    GroupOrder::Capture { actor } => GroupOrder::Capture {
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
    NoSuchWeapon,
    NotInSight,
    /// HQs can never be damaged.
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
    /// A permanent action needed it.
    Needed,
    /// Its group has ended.
    Ended,
}
