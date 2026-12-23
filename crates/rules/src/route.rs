//! Routes on land, on and under water and in the air. The simulation, previews and AI share these on their own knowledge of the board.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use crate::{
    board::{Board, Direction, Layer, Spot, Tile},
    data::{Data, MovementClass, Terrain, Unit},
    numbers::Quarters,
};

/// What someone knows about a spot that matters to a unit moving through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occupant {
    None,
    /// Can be passed, but not stopped on.
    Friend,
    /// Cannot be entered, except that aircraft fly past each other.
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
    /// Another unit is where it would stop.
    StopTaken,
}

/// A unit about to move.
#[derive(Clone, Copy)]
pub struct Walker<'a> {
    pub data: &'a Data,
    pub board: &'a Board,
    pub unit: &'a Unit,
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
    spot: Spot,
}

impl Walker<'_> {
    /// The layer the unit is in after a step to a tile. `None` where it cannot go.
    fn layer(&self, from: Spot, to: Tile) -> Option<Layer> {
        let land = self.board.terrain(to)?;
        match (self.unit.class, land) {
            (MovementClass::Air, _) => Some(Layer::Air),
            (MovementClass::Sea, Terrain::Water) => Some(match from.layer {
                Layer::Submerged => Layer::Submerged,
                _ => Layer::Surface,
            }),
            (MovementClass::Sea, Terrain::Beach) => {
                (self.unit.is_craft() && self.board.is_coast(to)).then_some(Layer::Ground)
            }
            (MovementClass::Sea, _) => None,
            _ => self.cost(from, to).map(|_| Layer::Ground),
        }
    }

    /// Movement points for a step, without looking at the allowance.
    fn cost(&self, from: Spot, to: Tile) -> Option<Quarters> {
        let land = self.board.terrain(to)?;
        let (values, terrain) = (&self.data.match_values, self.data.terrain(land));
        match self.unit.class {
            MovementClass::Foot => terrain.foot,
            MovementClass::Wheeled => terrain.wheeled,
            MovementClass::Tracked => terrain.tracked,
            MovementClass::Air => Some(values.fly_cost),
            MovementClass::Sea => Some(match (from.layer, land) {
                (Layer::Submerged, _) => values.submerged_cost,
                (Layer::Ground, Terrain::Beach) => values.beach_cost,
                _ => values.sail_cost,
            }),
        }
    }

    /// Where the unit is after a step, and the movement points used by then.
    pub fn enter(
        &self,
        used: Quarters,
        from: Spot,
        to: Tile,
    ) -> Result<(Spot, Quarters), RouteError> {
        let layer = self.layer(from, to).ok_or(RouteError::Impassable)?;
        let cost = self.cost(from, to).ok_or(RouteError::Impassable)?;
        let (spot, allowance) = (Spot::new(to, layer), self.unit.movement);
        let total = used.plus(cost);
        if total <= allowance {
            Ok((spot, total))
        } else if used == Quarters::default() {
            // The whole untouched allowance pays for one step that costs more.
            Ok((spot, allowance))
        } else {
            Err(RouteError::TooFar)
        }
    }

    /// Follows a drawn route and returns where it ends and the movement points used by then,
    /// whoever is at the end.
    pub fn follow(
        &self,
        from: Spot,
        steps: &[Tile],
        occupant: impl Fn(Spot) -> Occupant,
    ) -> Result<(Spot, Quarters), RouteError> {
        let (mut at, mut used) = (from, self.used);
        for &tile in steps {
            if at.tile.distance(tile) != 1 {
                return Err(RouteError::Gap);
            }
            (at, used) = self.enter(used, at, tile)?;
            if occupant(at) == Occupant::Enemy && at.layer != Layer::Air {
                return Err(RouteError::EnemyInTheWay);
            }
        }
        Ok((at, used))
    }

    /// Checks a drawn route and returns the movement points used after it.
    pub fn check(
        &self,
        from: Spot,
        steps: &[Tile],
        occupant: impl Fn(Spot) -> Occupant,
    ) -> Result<Quarters, RouteError> {
        if steps.is_empty() {
            return Err(RouteError::Empty);
        }
        let (end, used) = self.follow(from, steps, &occupant)?;
        match occupant(end) {
            Occupant::None => Ok(used),
            _ => Err(RouteError::StopTaken),
        }
    }

    /// The best route to every tile where the unit could stop.
    pub fn routes(&self, from: Spot, occupant: impl Fn(Spot) -> Occupant) -> BTreeMap<Tile, Route> {
        let mut found = BTreeMap::new();
        self.search(from, occupant, |tile, route| {
            found.entry(tile).or_insert(route);
            true
        });
        found
    }

    /// The best route over a tile, even if the unit could not stop there.
    pub fn route_over(
        &self,
        from: Spot,
        to: Tile,
        occupant: impl Fn(Spot) -> Occupant,
    ) -> Option<Route> {
        let mut found = None;
        let free = |spot: Spot| match spot.tile == to {
            true => Occupant::None,
            false => occupant(spot),
        };
        self.search(from, free, |tile, route| {
            if tile == to {
                found = Some(route);
            }
            found.is_none()
        });
        found
    }

    /// Whether the unit could stop anywhere else.
    pub fn can_move(&self, from: Spot, occupant: impl Fn(Spot) -> Occupant) -> bool {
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
        from: Spot,
        occupant: impl Fn(Spot) -> Occupant,
        mut visit: impl FnMut(Tile, Route) -> bool,
    ) {
        let mut waiting = BTreeSet::from([Path {
            used: self.used,
            steps: 0,
            turns: 0,
            directions: Vec::new(),
            spot: from,
        }]);
        // The last direction matters, since it decides whether the next step is a turn.
        let mut done = BTreeSet::new();
        while let Some(path) = waiting.pop_first() {
            let last = path.directions.last().copied();
            if !done.insert((path.spot, last)) {
                continue;
            }
            if path.spot.tile != from.tile && occupant(path.spot) == Occupant::None {
                let mut at = from.tile;
                let steps = path.directions.iter().map(|&direction| {
                    at = at.step(direction).expect("the path stayed on the board");
                    at
                });
                let route = Route {
                    steps: steps.collect(),
                    used: path.used,
                };
                if !visit(path.spot.tile, route) {
                    return;
                }
            }
            for direction in Direction::ALL {
                let Some(tile) = path.spot.tile.step(direction) else {
                    continue;
                };
                let Ok((spot, used)) = self.enter(path.used, path.spot, tile) else {
                    continue;
                };
                if occupant(spot) == Occupant::Enemy && spot.layer != Layer::Air {
                    continue;
                }
                let mut directions = path.directions.clone();
                directions.push(direction);
                waiting.insert(Path {
                    used,
                    steps: path.steps + 1,
                    turns: path.turns + usize::from(last.is_some_and(|last| last != direction)),
                    directions,
                    spot,
                });
            }
        }
    }
}
