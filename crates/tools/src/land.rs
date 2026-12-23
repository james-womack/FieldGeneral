//! Random valid maps, for every random test. They go through the text of a map file, like the maps
//! of a player.

use std::collections::BTreeSet;

use maps::{Map, Start, read, start, write};
use rules::{
    data::{Data, MovementClass, READY_UNITS, Terrain},
    numbers::Quarters,
};

use crate::random::Random;

/// Symbols of all land, with open ground more often.
const GROUND: &str = "......===::bffffsshhh^^uu";

/// The HQ of a seat and its units by kind and place.
pub type Army<'a> = ((u8, u8), Vec<(&'a str, u8, u8)>);

/// Land that neither hides anyone nor stands in the way.
const OPEN: &str = "....==::bbssshhhuuu";

/// Two seats on 24 by 12 tiles for hidden twins. West of `hidden` everybody sees each other. The
/// next `woods` columns are all trees, and any land follows.
pub fn twin_map(random: &mut Random, (hidden, woods): (u8, u8), seats: &[Army<'_>]) -> Map {
    let mut rows: Vec<Vec<u8>> = (0..12).map(|_| Vec::new()).collect();
    for row in &mut rows {
        for x in 0..24 {
            let symbols = if x < hidden { OPEN } else { GROUND }.as_bytes();
            let any = symbols[random.below(symbols.len())];
            let trees = (hidden..hidden + woods).contains(&x);
            row.push(if trees { b'f' } else { any });
        }
    }
    let (mut buildings, mut units) = (String::new(), String::new());
    for (index, ((x, y), army)) in seats.iter().enumerate() {
        let seat = index + 1;
        rows[usize::from(*y)][usize::from(*x)] = b'.';
        buildings.push_str(&format!(
            "(kind: \"hq\", seat: Some({seat}), x: {x}, y: {y}),"
        ));
        for (kind, x, y) in army {
            let ground = &mut rows[usize::from(*y)][usize::from(*x)];
            if *ground == b'^' {
                *ground = b'h';
            }
            units.push_str(&format!(
                "(kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
            ));
        }
    }
    file(random, &rows, &buildings, &units)
}

/// Any map without errors, from 12 to 18 tiles wide and high with one to six units a seat.
pub fn random_map(random: &mut Random, data: &Data) -> Map {
    let (width, height) = (12 + random.below(7), 12 + random.below(7));
    let symbols = GROUND.as_bytes();
    let mut rows: Vec<Vec<u8>> = (0..height)
        .map(|_| {
            (0..width)
                .map(|_| symbols[random.below(symbols.len())])
                .collect()
        })
        .collect();
    let mut taken = BTreeSet::new();
    let mut place = |random: &mut Random| loop {
        let at = (random.below(width), random.below(height));
        if taken.insert(at) {
            return at;
        }
    };
    let mut buildings = String::new();
    let mut units = String::new();
    for seat in 1..=2 {
        let (x, y) = place(random);
        rows[y][x] = b".="[random.below(2)];
        buildings.push_str(&format!(
            "(kind: \"hq\", seat: Some({seat}), x: {x}, y: {y}),"
        ));
        for _ in 0..1 + random.below(6) {
            let (x, y) = place(random);
            let kind = READY_UNITS[random.below(READY_UNITS.len())];
            if rows[y][x] == b'^' && !climbs(data, kind) {
                rows[y][x] = b'h';
            }
            units.push_str(&format!(
                "(kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
            ));
        }
    }
    file(random, &rows, &buildings, &units)
}

fn file(random: &mut Random, rows: &[Vec<u8>], buildings: &str, units: &str) -> Map {
    let (width, height) = (rows[0].len(), rows.len());
    let rows: String = rows
        .iter()
        .map(|row| format!("\"{}\",", String::from_utf8_lossy(row)))
        .collect();
    let id = random.draw();
    let text = format!(
        "(format: 1, id: \"{id:016x}\", version: 1, name: \"Random\", maker: \"Tools\", \
         earlier: [], seats: 2, width: {width}, height: {height}, terrain: [{rows}], \
         buildings: [{buildings}], units: [{units}], triggers: [])"
    );
    read(&text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

fn climbs(data: &Data, kind: &str) -> bool {
    let unit = data.unit(kind).expect("ready units exist");
    let cost: Option<Quarters> = match unit.class {
        MovementClass::Foot => data.terrain(Terrain::Mountain).foot,
        _ => data.terrain(Terrain::Mountain).tracked,
    };
    cost.is_some()
}

/// What a match takes from a random map, saved and loaded once.
pub fn random_start(random: &mut Random, data: &Data) -> Start {
    let map = random_map(random, data);
    start_of(&map, data)
}

pub fn start_of(map: &Map, data: &Data) -> Start {
    let text = write(map);
    let again = read(&text).expect("a written map can be read");
    assert_eq!(
        (write(&again), &again),
        (text, map),
        "a map changed on its way"
    );
    start(&again, data).unwrap_or_else(|errors| panic!("{errors:?}"))
}
