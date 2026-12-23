//! Random maps (10.26, 10.27, 13.33): a list of whole-number steps, so the same choices and seed
//! give the same map on every computer. The second half is the first one turned by half, so both
//! sides have the same.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

use rules::{
    board::Tile,
    data::{Data, Terrain},
};

use crate::{Building, Ground, HQ, Map, Problem, SIDES, Unit, check};

/// Goes up with every change to the steps, since old seeds then give other maps.
pub const GENERATOR: u32 = 1;
/// Tries until the choices count as impossible.
const TRIES: u64 = 200;
/// Between the points of the noise, in tiles.
const WAVE: usize = 5;

/// How much of something there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    None,
    Little,
    Some,
    Much,
}

impl Amount {
    pub const ALL: [Self; 4] = [Self::None, Self::Little, Self::Some, Self::Much];

    /// Of a hundred tiles.
    fn percent(self) -> usize {
        match self {
            Self::None => 0,
            Self::Little => 8,
            Self::Some => 18,
            Self::Much => 32,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    pub width: u8,
    pub height: u8,
    pub forest: Amount,
    /// Hills and mountains.
    pub hills: Amount,
    /// Only land without this.
    pub buildings: bool,
    pub units: bool,
    pub seed: u32,
}

/// Fills a map with new land and, if wanted, buildings and units. Its ID, name and makers stay.
/// `None` if these choices allow no map without errors.
pub fn generate(map: &Map, choices: &Choices, data: &Data) -> Option<Map> {
    if !SIDES.contains(&choices.width) || !SIDES.contains(&choices.height) {
        return None;
    }
    // Land alone always lacks HQs, which is no fault of the choices.
    let whole = choices.buildings && choices.units;
    (0..TRIES)
        .map(|attempt| attempt_at(map, choices, attempt))
        .find(|found| !whole || !check(found, data).iter().any(Problem::is_error))
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ mixed >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ mixed >> 31
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

/// Soft patches with values from 0 to about a thousand.
fn noise(random: &mut Random, width: usize, height: usize) -> Vec<usize> {
    let columns = width / WAVE + 2;
    let points: Vec<usize> = (0..columns * (height / WAVE + 2))
        .map(|_| random.below(1000))
        .collect();
    let mut found = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let (left, top) = (x / WAVE, y / WAVE);
            let (right, low) = (x % WAVE, y % WAVE);
            let point = |x: usize, y: usize| points[(top + y) * columns + left + x];
            let row = |y: usize| point(0, y) * (WAVE - right) + point(1, y) * right;
            let soft = (row(0) * (WAVE - low) + row(1) * low) / (WAVE * WAVE);
            // A little roughness, so edges are not straight.
            found.push(soft + random.below(120));
        }
    }
    found
}

fn attempt_at(map: &Map, choices: &Choices, attempt: u64) -> Map {
    let mut random = Random(u64::from(choices.seed) << 16 ^ attempt);
    let (width, height) = (usize::from(choices.width), usize::from(choices.height));
    let count = width * height;
    // The first half in rows. Its turned copy is the rest.
    let half = count.div_ceil(2);
    let mut land = vec![Terrain::Plains; half];

    // The highest places first, then woods where the ground is free.
    let ranked = |random: &mut Random| {
        let noise = noise(random, width, height);
        let mut order: Vec<usize> = (0..half).collect();
        order.sort_by_key(|&place| (core::cmp::Reverse(noise[place]), place));
        order
    };
    let high = half * choices.hills.percent() / 100;
    for (rank, place) in ranked(&mut random).into_iter().take(high).enumerate() {
        land[place] = if rank * 5 < high * 2 {
            Terrain::Mountain
        } else {
            Terrain::Hill
        };
    }
    let mut lay = |random: &mut Random, terrain: Terrain, tiles: usize| {
        let order = ranked(random).into_iter();
        let mut left = tiles;
        for place in order {
            if left == 0 {
                break;
            }
            if land[place] == Terrain::Plains {
                land[place] = terrain;
                left -= 1;
            }
        }
    };
    lay(
        &mut random,
        Terrain::Forest,
        half * choices.forest.percent() / 100,
    );
    lay(&mut random, Terrain::Desert, half * 7 / 100);
    lay(&mut random, Terrain::Swamp, half * 3 / 100);
    lay(&mut random, Terrain::Urban, half * 3 / 100);

    // An HQ near the west or north edge, whichever is farther from the other side.
    let along = width >= height;
    let short = width.min(height);
    let deep = 1 + random.below(2);
    let aside = short / 4 + random.below(short / 2 - short / 4);
    let hq = match along {
        true => Tile::new(deep as u8, aside as u8),
        false => Tile::new(aside as u8, deep as u8),
    };
    let turned = |tile: Tile| Tile::new(choices.width - 1 - tile.x, choices.height - 1 - tile.y);
    let place = |tile: Tile| {
        let place = usize::from(tile.y) * width + usize::from(tile.x);
        place.min(count - 1 - place)
    };
    if choices.buildings {
        for x in 0..choices.width {
            for y in 0..choices.height {
                let tile = Tile::new(x, y);
                let near = tile.distance(hq);
                let blocked = matches!(land[place(tile)], Terrain::Mountain | Terrain::Swamp);
                if near <= 1 || near <= 3 && blocked {
                    land[place(tile)] = Terrain::Plains;
                }
            }
        }
    }
    let ground = |land: &[Terrain], tile: Tile| land[place(tile)];
    // A road between the starts, around mountains where that is not too far.
    for tile in road(hq, turned(hq), choices, |tile| ground(&land, tile)) {
        if tile != hq && tile != turned(hq) {
            land[place(tile)] = Terrain::Road;
        }
    }

    let mut buildings = BTreeMap::new();
    let mut units = BTreeMap::new();
    if choices.buildings {
        for (seat, tile) in [(0, hq), (1, turned(hq))] {
            let kind = HQ.into();
            let seat = Some(seat);
            buildings.insert(tile, Building { kind, seat });
        }
    }
    if choices.units {
        let mut free: Vec<Tile> = (0..count)
            .map(|place| Tile::new((place % width) as u8, (place / width) as u8))
            .filter(|&tile| {
                let near = tile.distance(hq);
                (1..=4).contains(&near) && near < tile.distance(turned(hq))
            })
            .filter(|&tile| ground(&land, tile) != Terrain::Mountain)
            .collect();
        // One more of each on every six hundred tiles.
        let more = count / 600;
        for (kind, many) in [("tank", 2 + more), ("infantry", 3 + more)] {
            for _ in 0..many.min(free.len()) {
                let tile = free.swap_remove(random.below(free.len()));
                let kind = || kind.into();
                units.insert(
                    tile,
                    Unit {
                        kind: kind(),
                        seat: 0,
                    },
                );
                units.insert(
                    turned(tile),
                    Unit {
                        kind: kind(),
                        seat: 1,
                    },
                );
            }
        }
    }
    Map {
        width: choices.width,
        ground: (0..count)
            .map(|place| Ground::Land(land[place.min(count - 1 - place)]))
            .collect(),
        buildings,
        units,
        seats: 2,
        ..map.clone()
    }
}

/// The cheapest way along sides. Building through woods and hills costs more.
fn road(from: Tile, to: Tile, choices: &Choices, land: impl Fn(Tile) -> Terrain) -> Vec<Tile> {
    let mut open = BTreeSet::from([(0_u32, from)]);
    let mut best = BTreeMap::from([(from, (0_u32, from))]);
    while let Some((cost, tile)) = open.pop_first() {
        if tile == to {
            break;
        }
        for direction in rules::board::Direction::ALL {
            let Some(next) = tile.step(direction) else {
                continue;
            };
            if next.x >= choices.width || next.y >= choices.height {
                continue;
            }
            let cost = cost
                + match land(next) {
                    Terrain::Mountain => 9,
                    Terrain::Hill | Terrain::Swamp => 4,
                    Terrain::Forest => 3,
                    _ => 2,
                };
            if best.get(&next).is_none_or(|(old, _)| cost < *old) {
                best.insert(next, (cost, tile));
                open.insert((cost, next));
            }
        }
    }
    let mut way = vec![to];
    while let Some(&last) = way.last()
        && last != from
        && let Some(&(_, before)) = best.get(&last)
    {
        way.push(before);
    }
    way
}
