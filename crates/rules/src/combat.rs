//! Sight, range and damage, with cover and the lines between tiles. All ground is level until
//! stage 4 adds elevation.

use core::cmp::Ordering;

use crate::{
    board::{Board, Tile},
    data::{Armor, Data, Fire, MovementClass, Target, Unit, Weapon},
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

/// What stands on a tile and rises into a level line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Obstacle {
    None,
    Trees,
    Rock,
}

fn obstacle(data: &Data, board: &Board, tile: Tile) -> Obstacle {
    let Some(values) = board.terrain(tile).map(|terrain| data.terrain(terrain)) else {
        return Obstacle::None;
    };
    match (values.line_clearance, values.conceals) {
        (0, _) => Obstacle::None,
        (_, true) => Obstacle::Trees,
        (_, false) => Obstacle::Rock,
    }
}

/// Follows the line from one tile to another. The way back crosses the same.
pub fn line(data: &Data, board: &Board, from: Tile, to: Tile) -> Line {
    let mut found = Line::default();
    let across = u32::from(from.x.abs_diff(to.x));
    let down = u32::from(from.y.abs_diff(to.y));
    let toward = |at: u8, end: u8| if at < end { at + 1 } else { at - 1 };
    let mut at = from;
    // Borders crossed so far in each direction. Border number n lies (2n + 1) / 2 tiles out.
    let (mut columns, mut rows) = (0, 0);
    let mut in_rock = false;
    loop {
        let order = match (columns < across, rows < down) {
            (false, false) => break,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => ((2 * columns + 1) * down).cmp(&((2 * rows + 1) * across)),
        };
        if order == Ordering::Equal {
            let flanks = [
                Tile::new(toward(at.x, to.x), at.y),
                Tile::new(at.x, toward(at.y, to.y)),
            ];
            let rocks = flanks.map(|tile| obstacle(data, board, tile) == Obstacle::Rock);
            match rocks {
                [true, true] => {
                    found.blocked = true;
                    found.barriers += u32::from(!in_rock);
                    in_rock = true;
                }
                [false, false] => {}
                _ => found.corners += 1,
            }
        }
        if order != Ordering::Greater {
            at.x = toward(at.x, to.x);
            columns += 1;
        }
        if order != Ordering::Less {
            at.y = toward(at.y, to.y);
            rows += 1;
        }
        if at != to {
            let what = obstacle(data, board, at);
            match what {
                Obstacle::None => {}
                Obstacle::Trees => found.trees += 1,
                Obstacle::Rock => {
                    found.blocked = true;
                    found.barriers += u32::from(!in_rock);
                }
            }
            in_rock = what == Obstacle::Rock;
        }
    }
    found
}

/// Whether an observer sees the ground of a tile. Someone may still hide there.
pub fn sees_tile(data: &Data, board: &Board, sight: u32, from: Tile, to: Tile) -> bool {
    if from.distance(to) > sight.max(1) {
        return false;
    }
    let line = line(data, board, from, to);
    !line.blocked && line.trees <= TREES_SEEN_THROUGH
}

/// Whether an observer sees who stands on a tile. In trees that takes a tile side by side.
pub fn detects(data: &Data, board: &Board, sight: u32, from: Tile, to: Tile) -> bool {
    let hides = board
        .terrain(to)
        .is_some_and(|terrain| data.terrain(terrain).conceals);
    (!hides || from.distance(to) <= 1) && sees_tile(data, board, sight, from, to)
}

/// The known limit that stops an attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttackLimit {
    /// The weapon cannot aim at anything on the ground.
    WrongTarget,
    /// It hits an area, so it aims at a tile and not at someone.
    Area,
    /// It hits only what it aims at.
    NoArea,
    OutOfRange,
    /// Rock stands in the way.
    Blocked,
    /// The target takes no damage from it.
    Immune,
}

/// Something a weapon can hit.
#[derive(Clone, Copy, Debug)]
pub enum Body<'a> {
    Unit(&'a Unit),
    Building,
}

impl Body<'_> {
    fn armor(self) -> Armor {
        match self {
            Self::Unit(unit) => unit.armor,
            Self::Building => Armor::Structure,
        }
    }
}

/// Percent that the ground takes off damage to a unit on it.
pub fn cover(data: &Data, board: &Board, unit: &Unit, tile: Tile, fire: Fire) -> u32 {
    let Some(values) = board.terrain(tile).map(|terrain| data.terrain(terrain)) else {
        return 0;
    };
    let cover = match unit.class {
        MovementClass::Foot => values.foot_cover,
        _ => values.other_cover,
    };
    match fire {
        Fire::Direct => cover.direct,
        Fire::Indirect => cover.indirect,
    }
}

/// Damage of one shot at a ground unit or building: by type and armor, less what is in between, less the
/// cover of the target, rounded once.
pub fn shot(
    data: &Data,
    board: &Board,
    weapon: &Weapon,
    target: Body<'_>,
    from: Tile,
    to: Tile,
) -> Result<u32, AttackLimit> {
    if weapon.blast.is_some() {
        return Err(AttackLimit::Area);
    }
    if !weapon.targets.contains(&Target::Ground) {
        return Err(AttackLimit::WrongTarget);
    }
    if !(weapon.range.min..=weapon.range.max).contains(&from.distance(to)) {
        return Err(AttackLimit::OutOfRange);
    }
    let mut damage = data.typed_damage(weapon, target.armor());
    if weapon.fire == Fire::Direct {
        let line = line(data, board, from, to);
        if line.blocked {
            return Err(AttackLimit::Blocked);
        }
        for _ in 0..line.trees {
            damage = damage.times(Fraction::new(1, 2));
        }
        for _ in 0..line.corners {
            damage = damage.times(Fraction::percent(90));
        }
    }
    let cover = match target {
        Body::Unit(unit) => cover(data, board, unit, to, weapon.fire),
        Body::Building => 0,
    };
    let left = 100_u32.saturating_sub(cover);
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
    from: Tile,
    at: Tile,
) -> Result<(), AttackLimit> {
    if weapon.blast.is_none() {
        return Err(AttackLimit::NoArea);
    }
    let in_range = (weapon.range.min..=weapon.range.max).contains(&from.distance(at));
    if board.terrain(at).is_none() || !in_range {
        return Err(AttackLimit::OutOfRange);
    }
    if weapon.fire == Fire::Direct && line(data, board, from, at).blocked {
        return Err(AttackLimit::Blocked);
    }
    Ok(())
}

/// Damage of a blast to something on a tile it covers: by type and armor, half for each stretch of
/// rock between the impact and it, less its cover, rounded once.
pub fn splash(
    data: &Data,
    board: &Board,
    weapon: &Weapon,
    target: Body<'_>,
    center: Tile,
    tile: Tile,
) -> u32 {
    if !weapon.targets.contains(&Target::Ground) {
        return 0;
    }
    let mut damage = data.typed_damage(weapon, target.armor());
    for _ in 0..line(data, board, center, tile).barriers {
        damage = damage.times(Fraction::new(1, 2));
    }
    let cover = match target {
        Body::Unit(unit) => cover(data, board, unit, tile, weapon.fire),
        Body::Building => 0,
    };
    round_damage(damage.times(Fraction::percent(100_u32.saturating_sub(cover))))
}
