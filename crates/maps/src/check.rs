//! What keeps a map from being played, and what its maker may want to know (10.12). A match
//! accepts every map without errors, which tests compare with the simulation itself.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use rules::{
    board::{Board, Tile},
    combat::{Body, detects, shot},
    data::{Building, Data, MovementClass, Producer, READY_UNITS, Terrain, UnitId},
    economy::{capacity, exits, ground_fits, stands_on, well_fits},
    numbers::Quarters,
    route::{Occupant, Walker},
};

use crate::{Ground, Map, OIL_WELL, READY_SEATS};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub what: What,
    /// Where to look, if it has a place.
    pub tile: Option<Tile>,
}

/// Seats count from 0.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    // Errors.
    NoHq(u8),
    /// One seat has another HQ already.
    ExtraHq(u8),
    /// Nobody's HQ is no way to win and no seat.
    HqWithoutSeat,
    /// Not on Plains or Road.
    BuildingGround(String),
    /// Not on open land.
    WellGround,
    /// Every Oil Well starts unclaimed.
    WellWithSeat,
    /// The land closes all but one side of an HQ, or every side of another producer (10.14).
    Shut(String),
    /// The units of a seat need more supply than its buildings give.
    Supply(u8),
    UnitGround(String),
    /// On a building of someone else.
    UnitOnBuilding(String),
    /// More seats than a match can fill so far.
    SeatsNotReady(u8),
    /// The game knows this unit, but a match cannot hold it yet.
    UnitNotReady(String),
    /// Made with another version of the game.
    UnknownGround(char),
    UnknownUnit(String),
    UnknownBuilding(String),
    // Warnings.
    /// An enemy can attack this unit or building, or start to capture it, on its first activation
    /// (J5).
    Threatened(u8),
    /// Only one side of a producer is open.
    OneExit(String),
    /// The seats' units, buildings, or Oil Wells and neutral sites nearby differ by more than 20%
    /// (10.15).
    Uneven,
}

impl Problem {
    /// Only errors stop a map from being played.
    pub fn is_error(&self) -> bool {
        !matches!(
            self.what,
            What::Threatened(_) | What::OneExit(_) | What::Uneven
        )
    }
}

/// What a match takes from a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub board: Board,
    /// In seat order.
    pub seats: Vec<Side>,
    pub neutral: Vec<(Building, Tile)>,
}

/// What one seat starts with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    pub hq: Tile,
    /// Every other building.
    pub buildings: Vec<(Building, Tile)>,
    pub units: Vec<(UnitId, Tile)>,
}

/// The start of a match, or every error that is in the way.
pub fn start(map: &Map, data: &Data) -> Result<Start, Vec<Problem>> {
    let mut problems = errors(map, data);
    if !problems.is_empty() {
        sort(&mut problems);
        return Err(problems);
    }
    let sites = |seat: Option<u8>| {
        let buildings = map.buildings.iter().filter(move |it| it.1.seat == seat);
        buildings.filter_map(|(&tile, it)| Some((Building::named(&it.kind)?, tile)))
    };
    let seats = (0..map.seats).map(|seat| {
        let (hqs, buildings): (Vec<_>, Vec<_>) =
            sites(Some(seat)).partition(|&(building, _)| building == Building::Hq);
        let units = map.units.iter().filter(|(_, unit)| unit.seat == seat);
        let units = units.map(|(&tile, unit)| {
            let kind = data.unit_id(&unit.kind);
            (kind.expect("unknown units are errors"), tile)
        });
        Side {
            hq: hqs.first().expect("a missing HQ is an error").1,
            buildings,
            units: units.collect(),
        }
    });
    Ok(Start {
        board: board(map),
        seats: seats.collect(),
        neutral: sites(None).collect(),
    })
}

/// The land of a map with its Oil Wells. Unknown land counts as Mountain, where little can be.
fn board(map: &Map) -> Board {
    let terrain = map.ground.iter().map(|ground| match ground {
        Ground::Land(terrain) => *terrain,
        Ground::Unknown(_) => Terrain::Mountain,
    });
    let wells = map.buildings.iter().filter(|(_, it)| it.kind == OIL_WELL);
    let board = Board::new(map.width, terrain.collect()).expect("a map has whole rows");
    board.with_wells(wells.map(|(&tile, _)| tile).collect())
}

/// Everything wrong or notable, errors first. Warnings need a map without errors.
pub fn check(map: &Map, data: &Data) -> Vec<Problem> {
    match start(map, data) {
        Err(errors) => errors,
        Ok(start) => {
            let mut found = threats(&start, data);
            found.extend(narrow(&start, data));
            if uneven(&start, data) {
                found.push(Problem {
                    what: What::Uneven,
                    tile: None,
                });
            }
            sort(&mut found);
            found
        }
    }
}

fn sort(problems: &mut [Problem]) {
    problems.sort_by(|a, b| (&a.what, a.tile).cmp(&(&b.what, b.tile)));
}

fn errors(map: &Map, data: &Data) -> Vec<Problem> {
    let mut found = Vec::new();
    let mut add = |what, tile| found.push(Problem { what, tile });
    if map.seats > READY_SEATS {
        add(What::SeatsNotReady(map.seats), None);
    }
    let mut unknown = BTreeMap::new();
    for (tile, ground) in map.tiles() {
        if let Ground::Unknown(symbol) = ground {
            // Once for each kind, since a whole sea may be unknown.
            unknown.entry(symbol).or_insert(tile);
        }
    }
    for (symbol, tile) in unknown {
        add(What::UnknownGround(symbol), Some(tile));
    }

    let board = board(map);
    let mut hqs = BTreeSet::new();
    for (&tile, building) in &map.buildings {
        let kind = building.kind.clone();
        if kind == OIL_WELL {
            if building.seat.is_some() {
                add(What::WellWithSeat, Some(tile));
            }
            if !site_fits(map, OIL_WELL, tile) {
                add(What::WellGround, Some(tile));
            }
            continue;
        }
        let Some(known) = Building::named(&kind) else {
            add(What::UnknownBuilding(kind), Some(tile));
            continue;
        };
        if known == Building::Hq {
            match building.seat {
                None => add(What::HqWithoutSeat, Some(tile)),
                Some(seat) if !hqs.insert(seat) => add(What::ExtraHq(seat), Some(tile)),
                Some(_) => {}
            }
        }
        if !site_fits(map, &kind, tile) {
            add(What::BuildingGround(kind), Some(tile));
        } else if building.seat.is_some()
            && let Some(open) = open_exits(map, data, &board, known, tile, building.seat)
            && open < if known == Building::Hq { 2 } else { 1 }
        {
            add(What::Shut(kind), Some(tile));
        }
    }
    for seat in 0..map.seats {
        if !hqs.contains(&seat) {
            add(What::NoHq(seat), None);
        }
        let units = map.units.values().filter(|unit| unit.seat == seat);
        let units = units.filter_map(|unit| data.unit(&unit.kind));
        let sites = map.buildings.values().filter(|it| it.seat == Some(seat));
        let sites = sites.filter_map(|it| Building::named(&it.kind));
        if units.map(|unit| unit.supply).sum::<u32>() > capacity(data, sites) {
            add(What::Supply(seat), None);
        }
    }

    for (&tile, unit) in &map.units {
        let kind = unit.kind.clone();
        let Some(id) = data.unit_id(&kind) else {
            add(What::UnknownUnit(kind), Some(tile));
            continue;
        };
        if !READY_UNITS.contains(&kind.as_str()) {
            add(What::UnitNotReady(kind), Some(tile));
            continue;
        }
        let building = map.buildings.get(&tile);
        let taken = |it: &&crate::Building| it.kind != OIL_WELL && it.seat != Some(unit.seat);
        if building.filter(taken).is_some() {
            add(What::UnitOnBuilding(kind.clone()), Some(tile));
        }
        if !unit_fits(map, data, id, tile) {
            add(What::UnitGround(kind), Some(tile));
        }
    }
    found
}

/// Whether the land carries a building or Oil Well. Other things on the tile do not matter.
pub(crate) fn site_fits(map: &Map, kind: &str, tile: Tile) -> bool {
    let Some(terrain) = map.terrain(tile) else {
        return false;
    };
    if kind == OIL_WELL {
        return well_fits(terrain);
    }
    let board = Board::filled(1, 1, terrain);
    let here = Tile::new(0, 0);
    Building::named(kind).is_some_and(|building| ground_fits(&board, building, here))
}

/// Whether the ground carries this unit.
pub(crate) fn unit_fits(map: &Map, data: &Data, unit: UnitId, tile: Tile) -> bool {
    let Some(terrain) = map.terrain(tile) else {
        return false;
    };
    let board = Board::filled(1, 1, terrain);
    stands_on(data, &board, data.unit_values(unit).class, Tile::new(0, 0))
}

/// The class whose exits count for a producer. A Factory needs room for everything it makes, and
/// aircraft come out on the Airfield itself.
fn exit_class(building: Building) -> Option<MovementClass> {
    match building.producer()? {
        Producer::Hq | Producer::Barracks => Some(MovementClass::Foot),
        Producer::Factory => Some(MovementClass::Wheeled),
        Producer::NavalYard => Some(MovementClass::Sea),
        Producer::Airfield => None,
    }
}

/// Sides where a starting producer can put units. Own units do not close one, since they can move
/// away (10.14). `None` if it needs none.
fn open_exits(
    map: &Map,
    data: &Data,
    board: &Board,
    building: Building,
    tile: Tile,
    seat: Option<u8>,
) -> Option<usize> {
    let class = exit_class(building)?;
    let open = exits(data, board, class, tile, None).filter(|at| {
        let site = map.buildings.get(at).filter(|it| it.kind != OIL_WELL);
        let unit = map.units.get(at);
        site.is_none_or(|it| it.seat == seat) && unit.is_none_or(|it| Some(it.seat) == seat)
    });
    Some(open.count())
}

/// Producers with a single open side. One enemy could close it.
fn narrow(start: &Start, data: &Data) -> Vec<Problem> {
    let mut found = Vec::new();
    for (seat, side) in start.seats.iter().enumerate() {
        for &(building, tile) in &side.buildings {
            let Some(class) = exit_class(building) else {
                continue;
            };
            let open = exits(data, &start.board, class, tile, None).filter(|at| {
                let others = start.seats.iter().enumerate();
                let mut others = others.filter(|(other, _)| *other != seat);
                let theirs = others.any(|(_, side)| {
                    let mut sites = side.buildings.iter().map(|(_, tile)| tile);
                    side.hq == *at
                        || sites.any(|tile| tile == at)
                        || side.units.iter().any(|(_, tile)| tile == at)
                });
                !theirs && !start.neutral.iter().any(|(_, tile)| tile == at)
            });
            if open.count() == 1 {
                found.push(Problem {
                    what: What::OneExit(building.id().into()),
                    tile: Some(tile),
                });
            }
        }
    }
    found
}

fn walker<'a>(board: &'a Board, data: &'a Data, unit: UnitId) -> Walker<'a> {
    let values = data.unit_values(unit);
    Walker {
        data,
        board,
        class: values.class,
        allowance: values.movement,
        used: Quarters::default(),
    }
}

/// Units and buildings that an enemy reaches before their owner may have acted.
fn threats(start: &Start, data: &Data) -> Vec<Problem> {
    let mut found = BTreeSet::new();
    for (seat, side) in start.seats.iter().enumerate() {
        let units = &side.units;
        let enemies = || {
            let seats = start.seats.iter().enumerate();
            seats.filter(move |(other, _)| *other != seat)
        };
        let occupant = |tile| {
            let on = |(_, at): &(UnitId, Tile)| *at == tile;
            if units.iter().any(on) {
                Occupant::Friend
            } else if enemies().any(|(_, side)| side.units.iter().any(on)) {
                Occupant::Enemy
            } else {
                Occupant::None
            }
        };
        for &(unit, from) in units {
            let values = data.unit_values(unit);
            let mut places = BTreeSet::from([from]);
            // A move and what follows take 1 AP each.
            if values.ap > 1 {
                let walker = walker(&start.board, data, unit);
                places.extend(walker.routes(from, occupant).into_keys());
            }
            for (other, side) in enemies() {
                let sites = side.buildings.iter().map(|&(_, tile)| tile);
                for tile in sites.clone().chain([side.hq]) {
                    if values.can_capture() && places.contains(&tile) {
                        found.insert((other as u8, tile));
                    }
                }
                let bodies = side.units.iter();
                let bodies = bodies.map(|&(it, at)| (Body::Unit(data.unit_values(it)), at));
                for (target, at) in bodies.chain(sites.map(|at| (Body::Building, at))) {
                    // Whoever stood still or the shooter itself must find the target.
                    let seen_before = units.iter().any(|&(unit, from)| {
                        detects(data, &start.board, data.unit_values(unit).sight, from, at)
                    });
                    let hit = places.iter().any(|&place| {
                        let mut weapons = values.weapons.iter();
                        let hits = weapons.any(|&weapon| {
                            let weapon = data.weapon(weapon);
                            shot(data, &start.board, weapon, target, place, at).is_ok()
                        });
                        hits && (seen_before
                            || detects(data, &start.board, values.sight, place, at))
                    });
                    if hit {
                        found.insert((other as u8, at));
                    }
                }
            }
        }
    }
    let found = found.into_iter().map(|(seat, tile)| Problem {
        what: What::Threatened(seat),
        tile: Some(tile),
    });
    found.collect()
}

fn uneven(start: &Start, data: &Data) -> bool {
    let differs = |value: &dyn Fn(&Side) -> u32| {
        let values = start.seats.iter().map(value);
        let (least, most) = values.fold((u32::MAX, 0), |(least, most), value| {
            (least.min(value), most.max(value))
        });
        (most - least) * 5 > most
    };
    let units = |side: &Side| -> u32 {
        let prices = side.units.iter();
        prices.map(|(unit, _)| data.unit_values(*unit).price).sum()
    };
    let buildings = |side: &Side| -> u32 {
        let prices = side.buildings.iter();
        prices
            .map(|(building, _)| data.building(*building).price.unwrap_or(0))
            .sum()
    };
    // Whose HQ is nearest. A site as near to another one counts for both.
    let near = |side: &Side, sites: &mut dyn Iterator<Item = Tile>| {
        let mine = sites.filter(|&tile| {
            let mut hqs = start.seats.iter().map(|other| other.hq.distance(tile));
            hqs.all(|other| side.hq.distance(tile) <= other)
        });
        mine.count() as u32
    };
    differs(&|side| side.units.len() as u32)
        || differs(&units)
        || differs(&buildings)
        || differs(&|side| near(side, &mut start.board.wells().iter().copied()))
        || differs(&|side| near(side, &mut start.neutral.iter().map(|&(_, tile)| tile)))
}
