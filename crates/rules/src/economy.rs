//! Production, construction, repair and supply. The simulation, previews, the map checks and AI
//! share these on their own knowledge of the match.

use crate::{
    actor::{Kind, Placed},
    board::{Board, Direction, Layer, Spot, Tile},
    data::{Ability, Building, Data, MovementClass, Terrain, Tier, Unit, UnitId},
};

/// One active and one waiting order for each producer.
pub const SLOTS: usize = 2;

/// Units a building makes, whether they need the advanced tier or not.
pub fn makes(data: &Data, building: Building) -> impl Iterator<Item = (UnitId, &Unit)> {
    let producer = building.producer();
    let units = data.units.iter().enumerate();
    units
        .filter(move |(_, unit)| producer.is_some_and(|it| unit.producers.contains(&it)))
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

/// Whether something can repair a target where both are, apart from its health.
pub fn repairs(data: &Data, provider: Placed, target: Placed) -> bool {
    let class = target.kind.unit().map(|it| data.unit_values(it).class);
    let foot = class == Some(MovementClass::Foot);
    let vehicle = matches!(class, Some(MovementClass::Wheeled | MovementClass::Tracked));
    let layer = target.spot.layer;
    let away = provider.spot.tile.distance(target.spot.tile);
    let kinds = match provider.kind {
        Kind::Building(Building::Barracks) => foot,
        Kind::Building(Building::Factory) => vehicle,
        Kind::Building(Building::NavalYard) => {
            class == Some(MovementClass::Sea) && layer == Layer::Surface
        }
        // Only on its own runway.
        Kind::Building(Building::Airfield) => {
            class == Some(MovementClass::Air) && layer == Layer::Ground && away == 0
        }
        Kind::Building(_) => false,
        Kind::Unit(unit) => {
            let unit = data.unit_values(unit);
            match target.kind {
                Kind::Building(building) => {
                    building != Building::Hq && unit.can(Ability::Construct)
                }
                Kind::Unit(_) => {
                    vehicle && unit.can(Ability::RepairVehicles)
                        || foot && unit.can(Ability::RepairFoot)
                        || unit.hangar() > 0 && layer == Layer::Aboard && away == 0
                }
            }
        }
    };
    kinds && away <= 1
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
pub fn ground_fits(board: &Board, building: Building, tile: Tile) -> bool {
    let land = board.terrain(tile);
    matches!(land, Some(Terrain::Plains | Terrain::Road))
        && !board.has_well(tile)
        && (building != Building::NavalYard || board.is_coast(tile))
}

/// Whether an Oil Well can lie on this land (10.7).
pub fn well_fits(terrain: Terrain) -> bool {
    matches!(
        terrain,
        Terrain::Plains
            | Terrain::Road
            | Terrain::Desert
            | Terrain::Beach
            | Terrain::Hill
            | Terrain::Water
    )
}

/// Whether an Engineer can turn this land into Plains.
pub fn can_clear(terrain: Terrain) -> bool {
    matches!(terrain, Terrain::Forest | Terrain::Swamp)
}

/// Whether a unit where it is can hold an Oil Well: ground units on land and vessels on water.
pub fn holds_wells(data: &Data, unit: Placed) -> bool {
    let class = unit.kind.unit().map(|it| data.unit_values(it).class);
    class.is_some_and(|class| match unit.spot.layer {
        Layer::Ground => class.is_land(),
        Layer::Surface => true,
        _ => false,
    })
}

/// The layer in which a unit of this class starts, comes out or gets off on a tile. `None` where it
/// cannot be. Aircraft on their own Airfield park instead.
pub fn layer_on(data: &Data, board: &Board, class: MovementClass, tile: Tile) -> Option<Layer> {
    let land = board.terrain(tile)?;
    let values = data.terrain(land);
    match class {
        MovementClass::Foot => values.foot.map(|_| Layer::Ground),
        MovementClass::Wheeled => values.wheeled.map(|_| Layer::Ground),
        MovementClass::Tracked => values.tracked.map(|_| Layer::Ground),
        MovementClass::Air => Some(Layer::Air),
        MovementClass::Sea => (land == Terrain::Water).then_some(Layer::Surface),
    }
}

/// The same for a unit that a map places. Aircraft on an own Airfield start parked.
pub fn start_layer(
    data: &Data,
    board: &Board,
    unit: UnitId,
    tile: Tile,
    own_building: Option<Building>,
) -> Option<Layer> {
    match data.unit_values(unit).class {
        MovementClass::Air if own_building == Some(Building::Airfield) => Some(Layer::Ground),
        class => layer_on(data, board, class, tile),
    }
}

/// Where a unit of this class can come out of a producer, best first. Beside it, on the preferred
/// side and then north, east, south and west (7.34, 7.37). Aircraft park on it or fly above (7.35).
pub fn exits<'a>(
    data: &'a Data,
    board: &'a Board,
    class: MovementClass,
    producer: Tile,
    preferred: Option<Direction>,
) -> impl Iterator<Item = Spot> + 'a {
    let flies = class == MovementClass::Air;
    let above = [Layer::Ground, Layer::Air].map(|layer| Spot::new(producer, layer));
    let others = Direction::ALL
        .into_iter()
        .filter(move |&direction| Some(direction) != preferred);
    let beside = preferred
        .into_iter()
        .chain(others)
        .filter(move |_| !flies)
        .filter_map(move |direction| producer.step(direction))
        .filter_map(move |tile| Some(Spot::new(tile, layer_on(data, board, class, tile)?)));
    above.into_iter().filter(move |_| flies).chain(beside)
}
