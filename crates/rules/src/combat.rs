//! Sight, range and damage. Open, level ground only until stage 4 adds lines and cover.

use crate::{
    board::Tile,
    data::{Armor, Data, Target, Weapon},
    numbers::round_damage,
};
use serde::{Deserialize, Serialize};

/// Ordinary sight on level ground.
pub fn in_sight(sight: u32, from: Tile, to: Tile) -> bool {
    from.distance(to) <= sight.max(1)
}

/// The known limit that stops an attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttackLimit {
    /// The weapon cannot aim at ground units.
    WrongTarget,
    OutOfRange,
    /// The target takes no damage from it.
    Immune,
}

/// Damage of one direct shot at a ground unit.
pub fn shot(
    data: &Data,
    weapon: &Weapon,
    armor: Armor,
    from: Tile,
    to: Tile,
) -> Result<u32, AttackLimit> {
    if !weapon.targets.contains(&Target::Ground) {
        return Err(AttackLimit::WrongTarget);
    }
    if !(weapon.range.min..=weapon.range.max).contains(&from.distance(to)) {
        return Err(AttackLimit::OutOfRange);
    }
    match round_damage(data.typed_damage(weapon, armor)) {
        0 => Err(AttackLimit::Immune),
        damage => Ok(damage),
    }
}
