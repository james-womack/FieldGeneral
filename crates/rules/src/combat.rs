//! Sight, range and damage, with cover and the lines between tiles. All ground is level until
//! stage 4 adds elevation. Aircraft fly above it.

use core::cmp::Ordering;

use crate::{
    actor::{Kind, Placed},
    board::{Board, Layer, Spot, Tile},
    data::{Ability, Armor, Data, Fire, MovementClass, Range, Target, Terrain, Weapon},
    numbers::{Fraction, round_damage},
};
use serde::{Deserialize, Serialize};

/// Trees that sight still passes. The next ones are seen, but nothing behind them.
const TREES_SEEN_THROUGH: u32 = 1;

/// What a straight line between the middles of two tiles crosses. Both ends are left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// Tiles whose trees it passes through.
    pub trees: u32,
    /// Exact corners with rock on one side.
    pub corners: u32,
    /// Rock in the way, or on both sides of a corner.
    pub blocked: bool,
    /// Separate stretches of that rock.
    pub barriers: u32,
}

/// Part of the way that a line takes. How far along it lies is a fraction with [`Trace::whole`]
/// below the line.
#[derive(Clone, Copy)]
enum Crossing {
    Tile(Tile, u32),
    /// An exact corner with the two tiles beside it.
    Corner([Tile; 2], u32),
}

struct Trace {
    from: Tile,
    to: Tile,
    across: u32,
    down: u32,
}

impl Trace {
    fn new(from: Tile, to: Tile) -> Self {
        Self {
            from,
            to,
            across: u32::from(from.x.abs_diff(to.x)),
            down: u32::from(from.y.abs_diff(to.y)),
        }
    }

    fn whole(&self) -> u32 {
        4 * self.across.max(1) * self.down.max(1)
    }

    /// Visits every tile and exact corner between the ends, in order.
    fn follow(&self, mut visit: impl FnMut(Crossing)) {
        let toward = |at: u8, end: u8| if at < end { at + 1 } else { at - 1 };
        let mut at = self.from;
        // Borders crossed so far in each direction. Border number n lies (2n + 1) / 2 tiles out.
        let (mut columns, mut rows) = (0, 0);
        let mut entered = 0;
        loop {
            // Both in halves of `whole`.
            let column = (2 * columns + 1) * self.down.max(1);
            let row = (2 * rows + 1) * self.across.max(1);
            let order = match (columns < self.across, rows < self.down) {
                (false, false) => break,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (true, true) => column.cmp(&row),
            };
            let left = column.min(row);
            let left = match order {
                Ordering::Less => column,
                Ordering::Greater => row,
                Ordering::Equal => left,
            };
            if at != self.from {
                // A tile counts halfway between entry and exit.
                visit(Crossing::Tile(at, entered + left));
            }
            if order == Ordering::Equal {
                let sides = [
                    Tile::new(toward(at.x, self.to.x), at.y),
                    Tile::new(at.x, toward(at.y, self.to.y)),
                ];
                visit(Crossing::Corner(sides, 2 * left));
            }
            if order != Ordering::Greater {
                at.x = toward(at.x, self.to.x);
                columns += 1;
            }
            if order != Ordering::Less {
                at.y = toward(at.y, self.to.y);
                rows += 1;
            }
            entered = left;
        }
    }
}

/// What stands on a tile and rises into a line at some height.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Obstacle {
    None,
    Trees,
    Rock,
}

fn height(data: &Data, layer: Layer) -> u32 {
    match layer {
        Layer::Air => data.match_values.flight_level,
        _ => 0,
    }
}

/// Follows the line from one place to another. The way back crosses the same.
pub fn line(data: &Data, board: &Board, from: Spot, to: Spot) -> Line {
    let trace = Trace::new(from.tile, to.tile);
    let whole = trace.whole();
    let (start, end) = (height(data, from.layer), height(data, to.layer));
    let obstacle = |tile, along: u32| {
        let Some(values) = board.terrain(tile).map(|terrain| data.terrain(terrain)) else {
            return Obstacle::None;
        };
        let high = start * (whole - along) + end * along;
        match values.conceals {
            _ if high >= values.line_clearance * whole => Obstacle::None,
            true => Obstacle::Trees,
            false => Obstacle::Rock,
        }
    };
    let mut found = Line::default();
    let mut in_rock = false;
    let block = |found: &mut Line, in_rock: &mut bool| {
        found.blocked = true;
        found.barriers += u32::from(!*in_rock);
        *in_rock = true;
    };
    trace.follow(|crossing| match crossing {
        Crossing::Tile(tile, along) => match obstacle(tile, along) {
            Obstacle::Rock => block(&mut found, &mut in_rock),
            Obstacle::Trees => {
                found.trees += 1;
                in_rock = false;
            }
            Obstacle::None => in_rock = false,
        },
        Crossing::Corner(sides, along) => {
            match sides.map(|tile| obstacle(tile, along) == Obstacle::Rock) {
                [true, true] => block(&mut found, &mut in_rock),
                [false, false] => {}
                _ => found.corners += 1,
            }
        }
    });
    found
}

/// Whether only water lies between two tiles, for torpedoes and sonar. A corner needs land on both
/// sides to close it.
pub fn open_water(board: &Board, from: Tile, to: Tile) -> bool {
    let land = |tile| board.terrain(tile) != Some(Terrain::Water);
    let mut open = true;
    Trace::new(from, to).follow(|crossing| {
        open &= match crossing {
            Crossing::Tile(tile, _) => !land(tile),
            Crossing::Corner(sides, _) => !sides.into_iter().all(land),
        };
    });
    open
}

/// How far someone sees from where they are. Nobody sees out of a Carrier.
pub fn sight(data: &Data, eye: Placed) -> Option<u32> {
    let base = match eye.kind {
        Kind::Unit(unit) => data.unit_values(unit).sight,
        Kind::Building(_) => data.match_values.building_sight,
    };
    match eye.spot.layer {
        Layer::Aboard => None,
        Layer::Submerged => Some((base / 2).max(1)),
        _ => Some(base.max(1)),
    }
}

fn sees_through(line: Line) -> bool {
    !line.blocked && line.trees <= TREES_SEEN_THROUGH
}

/// Whether an observer sees the ground or water of a tile. Someone may still hide there.
pub fn sees_tile(data: &Data, board: &Board, eye: Placed, to: Tile) -> bool {
    sight(data, eye).is_some_and(|sight| eye.spot.tile.distance(to) <= sight)
        && sees_through(line(data, board, eye.spot, Spot::ground(to)))
}

/// Whether an observer sees someone where they are.
pub fn detects(data: &Data, board: &Board, eye: Placed, target: Placed) -> bool {
    let Some(sight) = sight(data, eye) else {
        return false;
    };
    let away = eye.spot.tile.distance(target.spot.tile);
    let hides = || {
        let land = board.terrain(target.spot.tile);
        land.is_some_and(|terrain| data.terrain(terrain).conceals)
    };
    let sight = match target.spot.layer {
        Layer::Aboard => return false,
        // Without a scan only from right above.
        Layer::Submerged => return away == 0 && eye.spot.layer != Layer::Submerged,
        Layer::Air if eye.spot.layer == Layer::Submerged => return false,
        Layer::Air if is_stealthy(data, target.kind) => (sight / 2).max(1),
        Layer::Ground if hides() => 1,
        _ => sight,
    };
    away <= sight && sees_through(line(data, board, eye.spot, target.spot))
}

fn is_stealthy(data: &Data, kind: Kind) -> bool {
    kind.unit()
        .is_some_and(|unit| data.unit_values(unit).can(Ability::Stealth))
}

/// Whether a Radar scan shows someone there.
pub fn radar_shows(layer: Layer) -> bool {
    !matches!(layer, Layer::Submerged | Layer::Aboard)
}

/// Every tile a sonar scan reaches.
pub fn sonar_tiles(data: &Data, board: &Board, from: Tile) -> impl Iterator<Item = Tile> {
    let radius = data.match_values.sonar_radius;
    let water = board.tiles().filter(|(_, land)| *land == Terrain::Water);
    let near = water.filter(move |(tile, _)| tile.distance(from) <= radius);
    near.map(|(tile, _)| tile)
        .filter(move |&tile| open_water(board, from, tile))
}

/// The known limit that stops an attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttackLimit {
    /// The weapon cannot aim at anything where the target is.
    WrongTarget,
    /// It hits an area, so it aims at a tile and not at someone.
    Area,
    /// It hits only what it aims at.
    NoArea,
    OutOfRange,
    /// Rock stands in the way, or land for a torpedo.
    Blocked,
    /// The target takes no damage from it.
    Immune,
    /// Parked aircraft cannot attack.
    Parked,
}

/// Percent that the ground takes off damage to someone on it.
pub fn cover(data: &Data, board: &Board, target: Placed, fire: Fire) -> u32 {
    let (Kind::Unit(unit), Layer::Ground) = (target.kind, target.spot.layer) else {
        return 0;
    };
    let Some(land) = board.terrain(target.spot.tile) else {
        return 0;
    };
    let cover = match data.unit_values(unit).class {
        MovementClass::Foot => data.terrain(land).foot_cover,
        _ => data.terrain(land).other_cover,
    };
    match fire {
        Fire::Direct => cover.direct,
        Fire::Indirect => cover.indirect,
    }
}

fn armor(data: &Data, kind: Kind) -> Armor {
    match kind {
        Kind::Unit(unit) => data.unit_values(unit).armor,
        Kind::Building(_) => Armor::Structure,
    }
}

/// Whether a weapon may aim at someone where they are.
pub fn can_target(data: &Data, weapon: &Weapon, target: Placed) -> bool {
    let has = |target| weapon.targets.contains(&target);
    let unit = target.kind.unit().map(|unit| data.unit_values(unit));
    let vessel = unit.is_some_and(|unit| unit.class == MovementClass::Sea);
    let submarine = unit.is_some_and(|unit| unit.can(Ability::Dive));
    match target.spot.layer {
        // A beached lander counts as both.
        Layer::Ground => has(Target::Ground) || vessel && has(Target::Surface),
        Layer::Surface => has(Target::Surface) || submarine && has(Target::Submarine),
        Layer::Submerged => has(Target::Submerged) || has(Target::Submarine),
        Layer::Air => has(Target::Air),
        Layer::Aboard => false,
    }
}

/// The range of a weapon for a shooter in this layer.
pub fn range(weapon: &Weapon, layer: Layer) -> Range {
    match weapon.submerged_range {
        Some(range) if layer == Layer::Submerged => range,
        _ => weapon.range,
    }
}

/// Torpedoes run through water and nothing else.
fn is_torpedo(weapon: &Weapon) -> bool {
    let mut targets = weapon.targets.iter();
    targets.all(|target| !matches!(target, Target::Ground | Target::Air))
}

/// The AP an attack costs for a unit with this much left. `None` if it is too little.
pub fn attack_ap(data: &Data, weapon: &Weapon, layer: Layer, left: u32) -> Option<u32> {
    let (surfaced, submerged) = data.match_values.missile_ap;
    let (cost, least) = match weapon.submerged_range {
        None => (1, 1),
        Some(_) if layer == Layer::Submerged => (left, submerged),
        Some(_) => (surfaced, surfaced),
    };
    (left >= least).then_some(cost)
}

fn is_parked(data: &Data, shooter: Placed) -> bool {
    let unit = shooter.kind.unit().map(|unit| data.unit_values(unit));
    unit.is_some_and(|unit| unit.class == MovementClass::Air) && shooter.spot.layer != Layer::Air
}

/// Damage of one shot at a unit or building: by type and armor, less what is in between, less the
/// cover of the target, rounded once.
pub fn shot(
    data: &Data,
    board: &Board,
    weapon: &Weapon,
    shooter: Placed,
    target: Placed,
) -> Result<u32, AttackLimit> {
    let (from, to) = (shooter.spot, target.spot);
    if weapon.blast.is_some() {
        return Err(AttackLimit::Area);
    }
    if is_parked(data, shooter) {
        return Err(AttackLimit::Parked);
    }
    if !can_target(data, weapon, target) {
        return Err(AttackLimit::WrongTarget);
    }
    let Range { min, max } = range(weapon, from.layer);
    let away = from.tile.distance(to.tile);
    // Someone in another layer of the same tile is close enough (8.11).
    let close = away == 0 && min == 1 && weapon.fire == Fire::Direct && from.layer != to.layer;
    if !(min..=max).contains(&away) && !close {
        return Err(AttackLimit::OutOfRange);
    }
    let mut damage = data.typed_damage(weapon, armor(data, target.kind));
    if weapon.fire == Fire::Direct {
        let line = line(data, board, from, to);
        if line.blocked || is_torpedo(weapon) && !open_water(board, from.tile, to.tile) {
            return Err(AttackLimit::Blocked);
        }
        for _ in 0..line.trees {
            damage = damage.times(Fraction::new(1, 2));
        }
        for _ in 0..line.corners {
            damage = damage.times(Fraction::percent(90));
        }
    }
    let left = 100_u32.saturating_sub(cover(data, board, target, weapon.fire));
    match round_damage(damage.times(Fraction::percent(left))) {
        0 => Err(AttackLimit::Immune),
        damage => Ok(damage),
    }
}

/// Every tile a blast around a tile covers.
pub fn blast_tiles(board: &Board, radius: u32, center: Tile) -> impl Iterator<Item = Tile> {
    let tiles = board.tiles().map(|(tile, _)| tile);
    tiles.filter(move |tile| tile.distance(center) <= radius)
}

/// Whether an area weapon can aim at a tile from here, whoever stands there.
pub fn aim(
    data: &Data,
    board: &Board,
    weapon: &Weapon,
    shooter: Placed,
    at: Tile,
) -> Result<(), AttackLimit> {
    if weapon.blast.is_none() {
        return Err(AttackLimit::NoArea);
    }
    if is_parked(data, shooter) {
        return Err(AttackLimit::Parked);
    }
    let land = board.terrain(at).ok_or(AttackLimit::OutOfRange)?;
    // Missiles for land only never fall into the sea.
    if land == Terrain::Water && !weapon.targets.contains(&Target::Surface) {
        return Err(AttackLimit::WrongTarget);
    }
    let from = shooter.spot;
    let Range { min, max } = range(weapon, from.layer);
    if !(min..=max).contains(&from.tile.distance(at)) {
        return Err(AttackLimit::OutOfRange);
    }
    if weapon.fire == Fire::Direct && line(data, board, from, Spot::ground(at)).blocked {
        return Err(AttackLimit::Blocked);
    }
    Ok(())
}

/// Damage of a blast to something on a tile it covers: by type and armor, half for each stretch of
/// rock between the impact and it, less its cover, rounded once.
pub fn splash(data: &Data, board: &Board, weapon: &Weapon, center: Tile, target: Placed) -> u32 {
    if !can_target(data, weapon, target) {
        return 0;
    }
    let mut damage = data.typed_damage(weapon, armor(data, target.kind));
    let (from, to) = (Spot::ground(center), Spot::ground(target.spot.tile));
    for _ in 0..line(data, board, from, to).barriers {
        damage = damage.times(Fraction::new(1, 2));
    }
    let left = 100_u32.saturating_sub(cover(data, board, target, weapon.fire));
    round_damage(damage.times(Fraction::percent(left)))
}
