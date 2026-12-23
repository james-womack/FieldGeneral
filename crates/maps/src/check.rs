//! What keeps a map from being played, and what its maker may want to know (10.12). A match
//! accepts every map without errors, which tests compare with the simulation itself.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

use rules::{
    board::{Board, Tile},
    combat::{detects, shot},
    data::{Data, READY_UNITS, Terrain, UnitId},
    numbers::Quarters,
    route::{Occupant, Walker},
};

use crate::{Ground, HQ, Map, READY_SEATS};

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
    HqGround,
    /// A seat without units is out at once until HQs can train some (stage 5a).
    NoUnits(u8),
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
    /// An enemy can attack this unit or start to capture this HQ on its first activation (J5).
    Threatened(u8),
    /// The seats' units differ by more than 20% in number or price (10.15).
    Uneven,
}

impl Problem {
    /// Only errors stop a map from being played.
    pub fn is_error(&self) -> bool {
        !matches!(self.what, What::Threatened(_) | What::Uneven)
    }
}

/// What a match takes from a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub board: Board,
    /// The HQ and units of every seat.
    pub seats: Vec<(Tile, Vec<(UnitId, Tile)>)>,
}

/// The start of a match, or every error that is in the way.
pub fn start(map: &Map, data: &Data) -> Result<Start, Vec<Problem>> {
    let mut problems = errors(map, data);
    if !problems.is_empty() {
        sort(&mut problems);
        return Err(problems);
    }
    let terrain = map.ground.iter().map(|ground| match ground {
        Ground::Land(terrain) => *terrain,
        Ground::Unknown(_) => unreachable!("unknown ground is an error"),
    });
    let board = Board::new(map.width, terrain.collect()).expect("a map has whole rows");
    let seats = (0..map.seats).map(|seat| {
        let mut buildings = map.buildings.iter();
        let hq = buildings.find(|(_, building)| building.seat == Some(seat));
        let units = map.units.iter().filter(|(_, unit)| unit.seat == seat);
        let units = units.map(|(&tile, unit)| {
            let kind = data.unit_id(&unit.kind);
            (kind.expect("unknown units are errors"), tile)
        });
        (*hq.expect("a missing HQ is an error").0, units.collect())
    });
    Ok(Start {
        board,
        seats: seats.collect(),
    })
}

/// Everything wrong or notable, errors first. Warnings need a map without errors.
pub fn check(map: &Map, data: &Data) -> Vec<Problem> {
    match start(map, data) {
        Err(errors) => errors,
        Ok(start) => {
            let mut found = threats(&start, data);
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

    let mut hqs = BTreeSet::new();
    for (&tile, building) in &map.buildings {
        if building.kind != HQ {
            add(What::UnknownBuilding(building.kind.clone()), Some(tile));
            continue;
        }
        match building.seat {
            None => add(What::HqWithoutSeat, Some(tile)),
            Some(seat) if !hqs.insert(seat) => add(What::ExtraHq(seat), Some(tile)),
            Some(_) => {}
        }
        if !hq_fits(map, tile) {
            add(What::HqGround, Some(tile));
        }
    }
    for seat in 0..map.seats {
        if !hqs.contains(&seat) {
            add(What::NoHq(seat), None);
        }
        if !map.units.values().any(|unit| unit.seat == seat) {
            add(What::NoUnits(seat), None);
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
        if building.is_some_and(|building| building.seat != Some(unit.seat)) {
            add(What::UnitOnBuilding(kind.clone()), Some(tile));
        }
        if !unit_fits(map, data, id, tile) {
            add(What::UnitGround(kind), Some(tile));
        }
    }
    found
}

/// HQs need Plains or Road.
pub(crate) fn hq_fits(map: &Map, tile: Tile) -> bool {
    matches!(map.terrain(tile), Some(Terrain::Plains | Terrain::Road))
}

/// Whether the ground carries this unit.
pub(crate) fn unit_fits(map: &Map, data: &Data, unit: UnitId, tile: Tile) -> bool {
    let Some(terrain) = map.terrain(tile) else {
        return false;
    };
    let board = Board::filled(1, 1, terrain);
    let walker = walker(&board, data, unit);
    walker.enter(Quarters::default(), Tile::new(0, 0)).is_ok()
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

/// Units and HQs that an enemy reaches before their owner may have acted.
fn threats(start: &Start, data: &Data) -> Vec<Problem> {
    let mut found = BTreeSet::new();
    for (seat, (_, units)) in start.seats.iter().enumerate() {
        let enemies = || {
            let seats = start.seats.iter().enumerate();
            seats.filter(move |(other, _)| *other != seat)
        };
        let occupant = |tile| {
            let on = |(_, at): &(UnitId, Tile)| *at == tile;
            if units.iter().any(on) {
                Occupant::Friend
            } else if enemies().any(|(_, (_, units))| units.iter().any(on)) {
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
            for (other, (hq, targets)) in enemies() {
                if values.can_capture() && places.contains(hq) {
                    found.insert((other as u8, *hq));
                }
                for &(target, at) in targets {
                    // Whoever stood still or the shooter itself must find the target.
                    let seen_before = units.iter().any(|&(unit, from)| {
                        detects(data, &start.board, data.unit_values(unit).sight, from, at)
                    });
                    let hit = places.iter().any(|&place| {
                        let mut weapons = values.weapons.iter();
                        let target = data.unit_values(target);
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

/// The units of one seat.
type Army = [(UnitId, Tile)];

fn uneven(start: &Start, data: &Data) -> bool {
    let differs = |value: &dyn Fn(&Army) -> u32| {
        let values = start.seats.iter().map(|(_, units)| value(units));
        let (least, most) = values.fold((u32::MAX, 0), |(least, most), value| {
            (least.min(value), most.max(value))
        });
        (most - least) * 5 > most
    };
    let price = |units: &Army| -> u32 {
        let prices = units.iter().map(|(unit, _)| data.unit_values(*unit).price);
        prices.sum()
    };
    differs(&|units| units.len() as u32) || differs(&price)
}
