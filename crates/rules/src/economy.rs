//! Production, construction, repair and supply. The simulation, previews, the map checks and AI
//! share these on their own knowledge of the match.

use crate::{
    actor::Kind,
    board::{Board, Direction, Tile},
    data::{Ability, Building, Data, MovementClass, READY_UNITS, Terrain, Tier, Unit, UnitId},
};

/// One active and one waiting order for each producer.
pub const SLOTS: usize = 2;

/// Units a building makes, whether they need the advanced tier or not. Only those a match can hold.
pub fn makes(data: &Data, building: Building) -> impl Iterator<Item = (UnitId, &Unit)> {
    let producer = building.producer();
    let units = data.units.iter().enumerate();
    units
        .filter(move |(_, unit)| producer.is_some_and(|it| unit.producers.contains(&it)))
        .filter(|(_, unit)| READY_UNITS.contains(&unit.id.as_str()))
        .map(|(index, unit)| (UnitId(index), unit))
}

/// The same for one building with its tier.
pub fn offers(
    data: &Data,
    building: Building,
    advanced: bool,
) -> impl Iterator<Item = (UnitId, &Unit)> {
    makes(data, building).filter(move |(_, unit)| advanced || unit.tier == Tier::Basic)
}

/// Ticks that an order works in the active slot.
pub fn build_ticks(data: &Data, building: Building, unit: UnitId) -> u32 {
    let ticks = data.unit_values(unit).build_ticks;
    match building {
        Building::Hq => ticks.saturating_mul(data.match_values.hq_build_factor),
        _ => ticks,
    }
}

/// The supply of a player who owns these buildings, occupied ones too.
pub fn capacity(data: &Data, buildings: impl Iterator<Item = Building>) -> u32 {
    let values = &data.match_values;
    buildings
        .fold(values.base_supply, |sum, building| {
            sum.saturating_add(data.building(building).supply)
        })
        .min(values.largest_supply)
}

/// Health that a repair with all this AP restores, before the limit of the target.
pub fn repair_amount(data: &Data, ap: u32) -> u32 {
    let (first, more) = data.match_values.repair;
    match ap {
        0 => 0,
        ap => first.saturating_add(more.saturating_mul(ap - 1)),
    }
}

/// Whether something can ever repair such a target, apart from range and health.
pub fn repairs(data: &Data, provider: Kind, target: Kind) -> bool {
    let class = match target {
        Kind::Unit(unit) => Some(data.unit_values(unit).class),
        Kind::Building(_) => None,
    };
    let vehicle = matches!(class, Some(MovementClass::Wheeled | MovementClass::Tracked));
    match provider {
        Kind::Building(Building::Barracks) => class == Some(MovementClass::Foot),
        Kind::Building(Building::Factory) => vehicle,
        Kind::Building(Building::NavalYard) => class == Some(MovementClass::Sea),
        Kind::Building(_) => false,
        Kind::Unit(unit) => {
            let abilities = &data.unit_values(unit).abilities;
            let has = |ability| abilities.contains(&ability);
            match target {
                Kind::Building(building) => building != Building::Hq && has(Ability::Construct),
                Kind::Unit(_) => {
                    vehicle && has(Ability::RepairVehicles)
                        || class == Some(MovementClass::Foot) && has(Ability::RepairFoot)
                }
            }
        }
    }
}

/// Full health of anything that can be damaged. `None` for HQs.
pub fn full_health(data: &Data, kind: Kind) -> Option<u32> {
    match kind {
        Kind::Unit(unit) => Some(data.unit_values(unit).health),
        Kind::Building(Building::Hq) => None,
        Kind::Building(_) => Some(data.match_values.building_health),
    }
}

/// Whether the land carries this building (7.13). Other buildings there are up to the caller.
pub fn ground_fits(board: &Board, _building: Building, tile: Tile) -> bool {
    let land = board.terrain(tile);
    matches!(land, Some(Terrain::Plains | Terrain::Road)) && !board.has_well(tile)
}

/// Whether an Oil Well can lie on this land (10.7).
pub fn well_fits(terrain: Terrain) -> bool {
    matches!(
        terrain,
        Terrain::Plains | Terrain::Road | Terrain::Desert | Terrain::Beach | Terrain::Hill
    )
}

/// Whether an Engineer can turn this land into Plains.
pub fn can_clear(terrain: Terrain) -> bool {
    matches!(terrain, Terrain::Forest | Terrain::Swamp)
}

/// Whether a unit of this class can stand on a tile at all.
pub fn stands_on(data: &Data, board: &Board, class: MovementClass, tile: Tile) -> bool {
    let Some(values) = board.terrain(tile).map(|terrain| data.terrain(terrain)) else {
        return false;
    };
    match class {
        MovementClass::Foot => values.foot,
        MovementClass::Wheeled => values.wheeled,
        MovementClass::Tracked => values.tracked,
        MovementClass::Air | MovementClass::Sea => None,
    }
    .is_some()
}

/// Neighbors of a producer where the land lets a unit of this class deploy, the preferred one
/// first and then north, east, south and west (7.34, 7.37).
pub fn exits<'a>(
    data: &'a Data,
    board: &'a Board,
    class: MovementClass,
    producer: Tile,
    preferred: Option<Direction>,
) -> impl Iterator<Item = Tile> + 'a {
    let others = Direction::ALL
        .into_iter()
        .filter(move |&direction| Some(direction) != preferred);
    preferred
        .into_iter()
        .chain(others)
        .filter_map(move |direction| producer.step(direction))
        .filter(move |&tile| stands_on(data, board, class, tile))
}
