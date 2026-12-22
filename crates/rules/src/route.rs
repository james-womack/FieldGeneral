//! Ground routes. The simulation, previews and AI share these on their own knowledge of the board.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use crate::{
    board::{Board, Direction, Tile},
    data::{Data, MovementClass},
    numbers::Quarters,
};

/// What someone knows about a tile that matters to a moving ground unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occupant {
    None,
    /// Can be passed, but not stopped on.
    Friend,
    /// Cannot be entered.
    Enemy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RouteError {
    Empty,
    /// Two tiles in a row are not neighbors.
    Gap,
    /// Outside the board, or ground this unit cannot enter.
    Impassable,
    TooFar,
    EnemyInTheWay,
    /// Another own unit is on the last tile.
    StopTaken,
}

/// A unit about to move.
#[derive(Clone, Copy)]
pub struct Walker<'a> {
    pub data: &'a Data,
    pub board: &'a Board,
    pub class: MovementClass,
    pub allowance: Quarters,
    /// Movement points used earlier in this activation.
    pub used: Quarters,
}

/// The best way to one tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub steps: Vec<Tile>,
    /// Movement points used in this activation once the unit is there.
    pub used: Quarters,
}

/// Cheapest first, then fewest steps, fewest turns and map north, east, south, west.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Path {
    used: Quarters,
    steps: usize,
    turns: usize,
    directions: Vec<Direction>,
    tile: Tile,
}

impl Walker<'_> {
    /// Movement points used after entering `tile`.
    pub fn enter(&self, used: Quarters, tile: Tile) -> Result<Quarters, RouteError> {
        let terrain = self.board.terrain(tile).ok_or(RouteError::Impassable)?;
        let values = self.data.terrain(terrain);
        let cost = match self.class {
            MovementClass::Foot => values.foot,
            MovementClass::Wheeled => values.wheeled,
            MovementClass::Tracked => values.tracked,
            MovementClass::Air | MovementClass::Sea => None,
        };
        let total = used.plus(cost.ok_or(RouteError::Impassable)?);
        if total <= self.allowance {
            Ok(total)
        } else if used == Quarters::default() {
            // The whole untouched allowance pays for one step that costs more.
            Ok(self.allowance)
        } else {
            Err(RouteError::TooFar)
        }
    }

    /// Checks a drawn route and returns the movement points used after it.
    pub fn check(
        &self,
        from: Tile,
        steps: &[Tile],
        occupant: impl Fn(Tile) -> Occupant,
    ) -> Result<Quarters, RouteError> {
        let last = *steps.last().ok_or(RouteError::Empty)?;
        let (mut at, mut used) = (from, self.used);
        for &tile in steps {
            if at.distance(tile) != 1 {
                return Err(RouteError::Gap);
            }
            used = self.enter(used, tile)?;
            if occupant(tile) == Occupant::Enemy {
                return Err(RouteError::EnemyInTheWay);
            }
            at = tile;
        }
        match occupant(last) {
            Occupant::None => Ok(used),
            _ => Err(RouteError::StopTaken),
        }
    }

    /// The best route to every tile where the unit could stop.
    pub fn routes(&self, from: Tile, occupant: impl Fn(Tile) -> Occupant) -> BTreeMap<Tile, Route> {
        let mut found = BTreeMap::new();
        self.search(from, occupant, |tile, route| {
            found.entry(tile).or_insert(route);
            true
        });
        found
    }

    /// Whether the unit could stop anywhere else.
    pub fn can_move(&self, from: Tile, occupant: impl Fn(Tile) -> Occupant) -> bool {
        let mut found = false;
        self.search(from, occupant, |_, _| {
            found = true;
            false
        });
        found
    }

    /// Visits stopping tiles, best routes first, until `visit` returns false.
    fn search(
        &self,
        from: Tile,
        occupant: impl Fn(Tile) -> Occupant,
        mut visit: impl FnMut(Tile, Route) -> bool,
    ) {
        let mut waiting = BTreeSet::from([Path {
            used: self.used,
            steps: 0,
            turns: 0,
            directions: Vec::new(),
            tile: from,
        }]);
        // The last direction matters, since it decides whether the next step is a turn.
        let mut done = BTreeSet::new();
        while let Some(path) = waiting.pop_first() {
            let last = path.directions.last().copied();
            if !done.insert((path.tile, last)) {
                continue;
            }
            if path.tile != from && occupant(path.tile) == Occupant::None {
                let mut at = from;
                let steps = path.directions.iter().map(|&direction| {
                    at = at.step(direction).expect("the path stayed on the board");
                    at
                });
                let route = Route {
                    steps: steps.collect(),
                    used: path.used,
                };
                if !visit(path.tile, route) {
                    return;
                }
            }
            for direction in Direction::ALL {
                let Some(tile) = path.tile.step(direction) else {
                    continue;
                };
                let Ok(used) = self.enter(path.used, tile) else {
                    continue;
                };
                if occupant(tile) == Occupant::Enemy {
                    continue;
                }
                let mut directions = path.directions.clone();
                directions.push(direction);
                waiting.insert(Path {
                    used,
                    steps: path.steps + 1,
                    turns: path.turns + usize::from(last.is_some_and(|last| last != direction)),
                    directions,
                    tile,
                });
            }
        }
    }
}
