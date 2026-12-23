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

use crate::{Building, Ground, HQ, Map, OIL_WELL, Problem, SIDES, Unit, check};

/// Goes up with every change to the steps, since old seeds then give other maps.
pub const GENERATOR: u32 = 3;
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
    /// Lakes and seas with beaches. With enough of it both sides get a Naval Yard.
    pub water: Amount,
    /// HQs with a Barracks and a Factory, neutral sites and Oil Wells. Only land without this.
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
        .map(|attempt| attempt_at(map, choices, data, attempt))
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

fn attempt_at(map: &Map, choices: &Choices, data: &Data, attempt: u64) -> Map {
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
    // Water where the ground is lowest, so it never cuts into mountains more than it must.
    let wet = half * choices.water.percent() / 100;
    let water = ranked(&mut random).into_iter();
    let water = water.filter(|&place| land[place] == Terrain::Plains);
    for place in water.take(wet).collect::<Vec<_>>() {
        land[place] = Terrain::Water;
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
                let blocked = matches!(
                    land[place(tile)],
                    Terrain::Mountain | Terrain::Swamp | Terrain::Water
                );
                if near <= 1 || near <= 3 && blocked {
                    land[place(tile)] = Terrain::Plains;
                }
            }
        }
    }
    let ground = |land: &[Terrain], tile: Tile| land[place(tile)];
    // A road between the starts, around mountains where that is not too far.
    for tile in road(hq, turned(hq), choices, |tile| ground(&land, tile)) {
        // Without bridges a road ends at the water and goes on behind it.
        let wet = ground(&land, tile) == Terrain::Water;
        if tile != hq && tile != turned(hq) && !wet {
            land[place(tile)] = Terrain::Road;
        }
    }

    // Half of the coast is beach, where landers land.
    let sides = |tile: Tile| {
        let inside = move |it: &Tile| it.x < choices.width && it.y < choices.height;
        let sides = rules::board::Direction::ALL.into_iter();
        sides.filter_map(move |side| tile.step(side)).filter(inside)
    };
    for at in 0..half {
        let tile = Tile::new((at % width) as u8, (at / width) as u8);
        let coast = sides(tile).any(|it| ground(&land, it) == Terrain::Water);
        let open = !matches!(land[at], Terrain::Water | Terrain::Mountain | Terrain::Road);
        if coast && open && tile.distance(hq) > 1 && random.below(2) == 0 {
            land[at] = Terrain::Beach;
        }
    }

    let all: Vec<Tile> = (0..count)
        .map(|place| Tile::new((place % width) as u8, (place / width) as u8))
        .collect();
    let mut buildings = BTreeMap::new();
    let mut units = BTreeMap::new();
    if choices.buildings {
        let mut add = |kind: &str, seats: [Option<u8>; 2], tile: Tile| {
            for (seat, tile) in seats.into_iter().zip([tile, turned(tile)]) {
                let kind = kind.into();
                buildings.insert(tile, Building { kind, seat });
            }
        };
        let own = [Some(0), Some(1)];
        add(HQ, own, hq);
        let mut taken = BTreeSet::from([hq]);
        // Picks a free place on this side, at least so far from the HQ and with open sides.
        let mut pick = |random: &mut Random, land: &[Terrain], least: u32, most: u32, any: bool| {
            let mut free = all.clone();
            free.retain(|&tile| {
                let near = tile.distance(hq);
                let land = ground(land, tile);
                let wet = matches!(land, Terrain::Water | Terrain::Beach);
                let fits = land == Terrain::Plains || any && land != Terrain::Road && !wet;
                fits && (least..=most).contains(&near)
                    && near < tile.distance(turned(hq))
                    // Two tiles apart, so nothing closes a way.
                    && taken.iter().all(|other: &Tile| {
                        other.distance(tile) >= 2 && turned(*other).distance(tile) >= 2
                    })
                    && turned(tile).distance(tile) >= 2
            });
            let tile = (!free.is_empty()).then(|| free[random.below(free.len())])?;
            taken.insert(tile);
            Some(tile)
        };
        let reach = hq.distance(turned(hq));
        let nobody = [None; 2];
        let site = ["city", "refinery"][random.below(2)];
        let sites = [
            ("barracks", own, 2, 3),
            ("factory", own, 2, 4),
            (OIL_WELL, nobody, 3, 6),
            (OIL_WELL, nobody, reach / 3, reach),
            (site, nobody, reach / 3, reach),
        ];
        for (kind, seats, least, most) in sites {
            let tile = pick(&mut random, &land, least, most, false);
            let tile = tile.or_else(|| pick(&mut random, &land, least, most, true));
            if let Some(tile) = tile {
                add(kind, seats, tile);
                // Room to stand and to come out.
                for x in 0..choices.width {
                    for y in 0..choices.height {
                        let near = Tile::new(x, y).distance(tile);
                        let land = &mut land[place(Tile::new(x, y))];
                        let blocked = matches!(land, Terrain::Mountain | Terrain::Swamp);
                        let blocked = blocked || *land == Terrain::Water;
                        if near == 0 || near == 1 && blocked {
                            *land = Terrain::Plains;
                        }
                    }
                }
            }
        }
        // Larger maps have more to fight for.
        for extra in 0..count / 700 {
            let kind = [OIL_WELL, "city", "refinery"][extra % 3];
            if let Some(tile) = pick(&mut random, &land, 5, reach, false) {
                add(kind, nobody, tile);
            }
        }
        // A Naval Yard on the nearest coast, where there is enough water to matter.
        if matches!(choices.water, Amount::Some | Amount::Much) {
            let mut near: Vec<Tile> = all.clone();
            near.retain(|&tile| {
                let close = tile.distance(hq) < tile.distance(turned(hq));
                let free = !matches!(ground(&land, tile), Terrain::Water | Terrain::Mountain);
                let room = |other: &Tile| other.distance(tile) >= 2;
                let coast = sides(tile).any(|it| ground(&land, it) == Terrain::Water);
                close && free && coast && buildings.keys().all(room)
            });
            near.sort_by_key(|&tile| (tile.distance(hq), tile.y, tile.x));
            if let Some(&tile) = near.first() {
                land[place(tile)] = Terrain::Plains;
                for (seat, tile) in own.into_iter().zip([tile, turned(tile)]) {
                    let kind = "naval_yard".into();
                    buildings.insert(tile, Building { kind, seat });
                }
            }
        }
    }
    if choices.units {
        let mut free: Vec<Tile> = all
            .iter()
            .copied()
            .filter(|tile| !buildings.contains_key(tile))
            .filter(|&tile| {
                let near = tile.distance(hq);
                (1..=4).contains(&near) && near < tile.distance(turned(hq))
            })
            .filter(|&tile| !matches!(ground(&land, tile), Terrain::Mountain | Terrain::Water))
            .collect();
        // One more of each on every six hundred tiles, as long as an HQ alone can supply them.
        let army = |more: usize| [("engineer", 1), ("tank", 2 + more), ("infantry", 2 + more)];
        let supplied = |more: &usize| {
            let needs = army(*more).into_iter().map(|(kind, many)| {
                let unit = data.unit(kind).expect("a built-in unit");
                unit.supply * many as u32
            });
            needs.sum::<u32>() <= data.match_values.base_supply
        };
        let more = (0..=count / 600).rev().find(supplied).unwrap_or(0);
        for (kind, many) in army(more) {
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
                    Terrain::Water => 12,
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
