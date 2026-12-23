//! Random valid maps, for every random test. They go through the text of a map file, like the maps
//! of a player.

use std::collections::BTreeSet;

use maps::{Map, OIL_WELL, Start, read, start, write};
use rules::data::{Data, MovementClass};
use sim::{Seat, Setup};

use crate::random::Random;

/// Symbols of all land, with open ground more often.
const GROUND: &str = "......===::bffffsshhh^^uu~~~";

/// The HQ of a seat and its units by kind and place.
pub type Army<'a> = ((u8, u8), Vec<(&'a str, u8, u8)>);

/// Buildings that any seat or nobody can have.
const SITES: [&str; 7] = [
    "barracks",
    "factory",
    "airfield",
    "naval_yard",
    "city",
    "refinery",
    "radar",
];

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
        let (left, top) = (usize::from(*x), usize::from(*y));
        rows[top][left] = b'.';
        // New Engineers need a way out.
        for (x, y) in [(left - 1, top), (left, top - 1), (left, top + 1)] {
            solid(&mut rows, x, y);
        }
        buildings.push_str(&format!(
            "(kind: \"hq\", seat: Some({seat}), x: {x}, y: {y}),"
        ));
        for (kind, x, y) in army {
            solid(&mut rows, usize::from(*x), usize::from(*y));
            units.push_str(&format!(
                "(kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
            ));
        }
    }
    file(random, 2, &rows, &buildings, &units)
}

/// Hills let everyone on land through.
fn solid(rows: &mut [Vec<u8>], x: usize, y: usize) {
    if matches!(rows[y][x], b'^' | b'~') {
        rows[y][x] = b'h';
    }
}

/// Any map without errors from 12 to 18 tiles wide and high, with buildings, neutral sites, Oil
/// Wells and up to five units a seat, for two to eight players.
pub fn random_map(random: &mut Random, data: &Data) -> Map {
    // Rarely an enemy stands in the only way out of a producer.
    loop {
        let map = any_map(random, data);
        // Some seats of a map can stay empty.
        let mut playing: Vec<u8> = (0..map.seats()).collect();
        while playing.len() > 2 && random.percent(20) {
            playing.swap_remove(random.below(playing.len()));
        }
        let map = map.with_players(&playing);
        if start(&map, data).is_ok() {
            return map;
        }
    }
}

fn any_map(random: &mut Random, data: &Data) -> Map {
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
    let mut site = |random: &mut Random, rows: &mut Vec<Vec<u8>>, kind: &str, seat: &str| {
        let (x, y) = place(random);
        let land = match kind {
            OIL_WELL => b".:h~",
            _ => b".=.=",
        };
        rows[y][x] = land[random.below(4)];
        // Every producer needs a way out. Hills let everyone through.
        let yard = kind == "naval_yard";
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let near = (x.checked_add_signed(dx), y.checked_add_signed(dy));
            if let (Some(x), Some(y)) = near
                && x < width
                && y < height
                && matches!(rows[y][x], b'^' | b's')
            {
                rows[y][x] = if yard { b'~' } else { b'h' };
            }
        }
        buildings.push_str(&format!(
            "(kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
        ));
    };
    // Often two, sometimes up to eight.
    let seats = match random.below(10) {
        0..6 => 2,
        6..9 => 3 + random.below(2),
        _ => 5 + random.below(4),
    };
    for seat in 1..=seats {
        let seat = format!("Some({seat})");
        site(random, &mut rows, "hq", &seat);
        for _ in 0..random.below(4) {
            let any = SITES[random.below(SITES.len())];
            site(random, &mut rows, any, &seat);
        }
    }
    for _ in 0..random.below(4) {
        let any = SITES[random.below(SITES.len())];
        site(random, &mut rows, any, "None");
        site(random, &mut rows, OIL_WELL, "None");
    }
    for seat in 1..=seats {
        for _ in 0..random.below(6) {
            let (x, y) = place(random);
            let unit = &data.units[random.below(data.units.len())];
            let (kind, ground) = (&unit.id, &mut rows[y][x]);
            *ground = match (unit.class, *ground) {
                (MovementClass::Sea, _) => b'~',
                (MovementClass::Wheeled | MovementClass::Tracked, b'^' | b'~') => b'h',
                (MovementClass::Foot, b'~') => b'b',
                (_, ground) => ground,
            };
            units.push_str(&format!(
                "(kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),"
            ));
        }
    }
    file(random, seats, &rows, &buildings, &units)
}

fn file(random: &mut Random, seats: usize, rows: &[Vec<u8>], buildings: &str, units: &str) -> Map {
    let (width, height) = (rows[0].len(), rows.len());
    let rows: String = rows
        .iter()
        .map(|row| format!("\"{}\",", String::from_utf8_lossy(row)))
        .collect();
    let id = random.draw();
    let text = format!(
        "(format: 1, id: \"{id:016x}\", version: 1, name: \"Random\", maker: \"Tools\", \
         earlier: [], seats: {seats}, width: {width}, height: {height}, terrain: [{rows}], \
         buildings: [{buildings}], units: [{units}], triggers: [])"
    );
    read(&text).unwrap_or_else(|error| panic!("{error}\n{text}"))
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

/// The setup of a match on a map.
pub fn setup(
    start: Start,
    data: Data,
    money: u32,
    tick_limit: Option<u32>,
    seed: [u8; 32],
) -> Setup {
    let seats = start.seats.into_iter().map(|side| Seat {
        hq: side.hq,
        buildings: side.buildings,
        units: side.units,
    });
    Setup {
        board: start.board,
        seats: seats.collect(),
        neutral: start.neutral,
        money,
        tick_limit,
        seed,
        data,
    }
}
