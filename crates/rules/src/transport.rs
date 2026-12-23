//! What a craft carries and where units get on and off (docs/rules/transport.md).

use crate::{
    actor::Placed,
    board::{Board, Layer, Tile},
    data::{Ability, Data, MovementClass, Terrain, UnitId},
};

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

/// Whether a unit on `land` and a craft are next to each other in the right way. A vessel afloat
/// works only with a Beach, and a copter only in the air.
pub fn reaches(data: &Data, board: &Board, craft: Placed, land: Tile) -> bool {
    let Some(unit) = craft.kind.unit() else {
        return false;
    };
    let fits = match (data.unit_values(unit).class, craft.spot.layer) {
        (MovementClass::Air, layer) => layer == Layer::Air,
        (MovementClass::Sea, Layer::Surface) => board.terrain(land) == Some(Terrain::Beach),
        (_, layer) => layer == Layer::Ground,
    };
    fits && craft.spot.tile.distance(land) == 1
}
