//! What a craft carries and where units get on and off (docs/rules/transport.md).

use crate::{
    board::{Board, Tile},
    data::{Ability, Data, MovementClass, Terrain, UnitId},
};

/// Whether a unit can carry others at all.
pub fn is_craft(data: &Data, unit: UnitId) -> bool {
    let mut abilities = data.unit_values(unit).abilities.iter();
    abilities.any(|ability| matches!(ability, Ability::Carry { .. }))
}

/// Whether a craft with these units aboard has room for one more.
pub fn has_room(data: &Data, craft: UnitId, aboard: &[UnitId], passenger: UnitId) -> bool {
    let mut abilities = data.unit_values(craft).abilities.iter();
    let room = abilities.find_map(|ability| match *ability {
        Ability::Carry {
            foot,
            vehicles,
            mixed,
        } => Some((foot, vehicles, mixed)),
        _ => None,
    });
    let Some((most_foot, most_vehicles, mixed)) = room else {
        return false;
    };
    let (mut foot, mut vehicles) = (0, 0);
    for &unit in aboard.iter().chain([&passenger]) {
        match data.unit_values(unit).class {
            MovementClass::Foot => foot += 1,
            MovementClass::Wheeled | MovementClass::Tracked => vehicles += 1,
            MovementClass::Air | MovementClass::Sea => return false,
        }
    }
    let fits = foot <= most_foot && vehicles <= most_vehicles;
    match mixed {
        true => fits && foot + vehicles <= most_foot.max(most_vehicles),
        false => fits && (foot == 0 || vehicles == 0),
    }
}

/// Whether a unit on `land` and a craft at `craft_at` are next to each other in the right way. A
/// vessel afloat works only with a Beach.
pub fn reaches(data: &Data, board: &Board, craft: UnitId, craft_at: Tile, land: Tile) -> bool {
    let afloat = data.unit_values(craft).class == MovementClass::Sea
        && board.terrain(craft_at) != Some(Terrain::Beach);
    craft_at.distance(land) == 1 && (!afloat || board.terrain(land) == Some(Terrain::Beach))
}
