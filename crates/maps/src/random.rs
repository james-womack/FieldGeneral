//! Random maps (10.26, 10.27, 13.33): a list of whole-number steps, so the same choices and seed
//! give the same map on every computer. One part of the map is made and then turned by half, or
//! also mirrored for four and eight, so every side has the same.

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
pub const GENERATOR: u32 = 4;
/// Numbers of seats that can all have the same.
pub const COUNTS: [u8; 4] = [2, 4, 6, 8];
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
    /// One of [`COUNTS`].
    pub seats: u8,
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
    let sides = [choices.width, choices.height];
    if !COUNTS.contains(&choices.seats) || !sides.iter().all(|side| SIDES.contains(side)) {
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
    // How a tile repeats: as it is, turned by half, and mirrored for four and eight. In this order
    // the first two seats lie opposite each other.
    let copies = if choices.seats.is_multiple_of(4) {
        4
    } else {
        2
    };
    let repeat = |tile: Tile, copy: usize| {
        let (right, low) = (choices.width - 1 - tile.x, choices.height - 1 - tile.y);
        match copy {
            0 => tile,
            1 => Tile::new(right, low),
            2 => Tile::new(right, tile.y),
            _ => Tile::new(tile.x, low),
        }
    };
    let all_of = |tile: Tile| (0..copies).map(move |copy| repeat(tile, copy));
    let turned = |tile: Tile| repeat(tile, 1);
    let index = |tile: Tile| usize::from(tile.y) * width + usize::from(tile.x);
    let at = |place: usize| Tile::new((place % width) as u8, (place / width) as u8);
    // Each tile stands for its copies, the first one in rows for all of them.
    let place = |tile: Tile| all_of(tile).map(index).min().expect("at least itself");
    let part: Vec<usize> = (0..count).filter(|&it| place(at(it)) == it).collect();
    let half = part.len();
    let mut land = vec![Terrain::Plains; count];

    // The highest places first, then woods where the ground is free.
    let ranked = |random: &mut Random| {
        let noise = noise(random, width, height);
        let mut order = part.clone();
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

    // The HQs of this part, near the edges and as far from the others as it goes.
    let along = width >= height;
    let (long, short) = (width.max(height), width.min(height));
    let near_edge = |random: &mut Random, aside: usize, on_long: bool| {
        let deep = (1 + random.below(2)) as u8;
        match along != on_long {
            true => Tile::new(deep, aside as u8),
            false => Tile::new(aside as u8, deep),
        }
    };
    let hqs: Vec<Tile> = match choices.seats {
        2 => {
            let aside = short / 4 + random.below(short / 2 - short / 4);
            vec![near_edge(&mut random, aside, false)]
        }
        // One in each corner.
        4 => {
            let aside = 1 + random.below(3);
            vec![near_edge(&mut random, aside, false)]
        }
        // Three along each short edge.
        6 => (0..3)
            .map(|it| near_edge(&mut random, (it * 2 + 1) * short / 6, false))
            .collect(),
        _ => vec![
            near_edge(&mut random, short / 4, false),
            near_edge(&mut random, long / 4, true),
        ],
    };
    let seats: Vec<Tile> = hqs.iter().flat_map(|&hq| all_of(hq)).collect();
    let nearest = |tile: Tile| {
        let far = seats.iter().map(|hq| hq.distance(tile)).min();
        far.expect("there are seats")
    };
    // Whether a tile is nearer to this HQ than to any other.
    let belongs = |tile: Tile, hq: Tile| {
        let others = seats.iter().filter(|&&other| other != hq);
        others
            .into_iter()
            .all(|other| other.distance(tile) > hq.distance(tile))
    };
    if choices.buildings {
        for x in 0..choices.width {
            for y in 0..choices.height {
                let tile = Tile::new(x, y);
                let near = nearest(tile);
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
    for &hq in &hqs {
        for tile in road(hq, turned(hq), choices, |tile| ground(&land, tile)) {
            // Without bridges a road ends at the water and goes on behind it.
            let wet = ground(&land, tile) == Terrain::Water;
            if !seats.contains(&tile) && !wet {
                land[place(tile)] = Terrain::Road;
            }
        }
    }

    // Half of the coast is beach, where landers land.
    let sides = |tile: Tile| {
        let inside = move |it: &Tile| it.x < choices.width && it.y < choices.height;
        let sides = rules::board::Direction::ALL.into_iter();
        sides.filter_map(move |side| tile.step(side)).filter(inside)
    };
    for &at in &part {
        let tile = Tile::new((at % width) as u8, (at / width) as u8);
        let coast = sides(tile).any(|it| ground(&land, it) == Terrain::Water);
        let open = !matches!(land[at], Terrain::Water | Terrain::Mountain | Terrain::Road);
        if coast && open && nearest(tile) > 1 && random.below(2) == 0 {
            land[at] = Terrain::Beach;
        }
    }

    let all: Vec<Tile> = (0..count).map(at).collect();
    let mut buildings = BTreeMap::new();
    let mut units = BTreeMap::new();
    // The seat of the first copy of each HQ. Its other copies have the next numbers.
    let first = |start: usize| (start * copies) as u8;
    if choices.buildings {
        let mut add = |kind: &str, first: Option<u8>, tile: Tile| {
            for (copy, tile) in all_of(tile).enumerate() {
                let seat = first.map(|first| first + copy as u8);
                let kind = kind.into();
                buildings.insert(tile, Building { kind, seat });
            }
        };
        for (start, &hq) in hqs.iter().enumerate() {
            add(HQ, Some(first(start)), hq);
        }
        let mut taken: BTreeSet<Tile> = seats.iter().copied().collect();
        // Copies on one tile or side by side would close a way.
        let apart = |tile: Tile| all_of(tile).skip(1).all(|copy| copy.distance(tile) >= 2);
        // Picks a free place on this side, at least so far from the HQ and with open sides.
        let mut pick = |random: &mut Random,
                        land: &[Terrain],
                        hq: Tile,
                        (least, most): (u32, u32),
                        any: bool| {
            let mut free = all.clone();
            free.retain(|&tile| {
                let near = tile.distance(hq);
                let land = ground(land, tile);
                let wet = matches!(land, Terrain::Water | Terrain::Beach);
                let fits = land == Terrain::Plains || any && land != Terrain::Road && !wet;
                fits && (least..=most).contains(&near)
                    && belongs(tile, hq)
                    // Two tiles apart, so nothing closes a way.
                    && taken.iter().all(|other: &Tile| other.distance(tile) >= 2)
                    && apart(tile)
            });
            let tile = (!free.is_empty()).then(|| free[random.below(free.len())])?;
            taken.extend(all_of(tile));
            Some(tile)
        };
        let site = ["city", "refinery"][random.below(2)];
        for (start, &hq) in hqs.iter().enumerate() {
            let others = seats.iter().filter(|&&other| other != hq);
            let reach = others.map(|other| other.distance(hq)).min();
            let reach = reach.expect("two seats or more");
            let own = Some(first(start));
            let sites = [
                ("barracks", own, 2, 3),
                ("factory", own, 2, 4),
                (OIL_WELL, None, 3, 6),
                (OIL_WELL, None, reach / 3, reach),
                (site, None, reach / 3, reach),
            ];
            for (kind, seat, least, most) in sites {
                let far = (least, most);
                let tile = pick(&mut random, &land, hq, far, false);
                let tile = tile.or_else(|| pick(&mut random, &land, hq, far, true));
                let Some(tile) = tile else {
                    continue;
                };
                add(kind, seat, tile);
                // Room to stand and to come out.
                for &other in &all {
                    let near = other.distance(tile);
                    let land = &mut land[place(other)];
                    let blocked =
                        matches!(land, Terrain::Mountain | Terrain::Swamp | Terrain::Water);
                    if near == 0 || near == 1 && blocked {
                        *land = Terrain::Plains;
                    }
                }
            }
            // Larger maps have more to fight for.
            for extra in 0..count * 2 / 700 / seats.len() {
                let kind = [OIL_WELL, "city", "refinery"][extra % 3];
                if let Some(tile) = pick(&mut random, &land, hq, (5, reach), false) {
                    add(kind, None, tile);
                }
            }
        }
        // A Naval Yard on the nearest coast, where there is enough water to matter.
        if matches!(choices.water, Amount::Some | Amount::Much) {
            for (start, &hq) in hqs.iter().enumerate() {
                let mut near: Vec<Tile> = all.clone();
                near.retain(|&tile| {
                    let free = !matches!(ground(&land, tile), Terrain::Water | Terrain::Mountain);
                    let room = |other: &Tile| other.distance(tile) >= 2;
                    let coast = sides(tile).any(|it| ground(&land, it) == Terrain::Water);
                    let open = apart(tile) && buildings.keys().all(room);
                    belongs(tile, hq) && free && coast && open
                });
                near.sort_by_key(|&tile| (tile.distance(hq), tile.y, tile.x));
                let Some(&tile) = near.first() else {
                    continue;
                };
                land[place(tile)] = Terrain::Plains;
                for (copy, tile) in all_of(tile).enumerate() {
                    let seat = Some(first(start) + copy as u8);
                    let kind = "naval_yard".into();
                    buildings.insert(tile, Building { kind, seat });
                }
            }
        }
    }
    if choices.units {
        // One more of each on every three hundred tiles of a seat, as long as an HQ alone can
        // supply them.
        let army = |more: usize| [("engineer", 1), ("tank", 2 + more), ("infantry", 2 + more)];
        let supplied = |more: &usize| {
            let needs = army(*more).into_iter().map(|(kind, many)| {
                let unit = data.unit(kind).expect("a built-in unit");
                unit.supply * many as u32
            });
            needs.sum::<u32>() <= data.match_values.base_supply
        };
        let most = count / 300 / seats.len();
        let more = (0..=most).rev().find(supplied).unwrap_or(0);
        for (start, &hq) in hqs.iter().enumerate() {
            let mut free: Vec<Tile> = all.clone();
            free.retain(|&tile| {
                let land = ground(&land, tile);
                (1..=4).contains(&tile.distance(hq))
                    && belongs(tile, hq)
                    && !buildings.contains_key(&tile)
                    && !matches!(land, Terrain::Mountain | Terrain::Water)
            });
            for (kind, many) in army(more) {
                for _ in 0..many.min(free.len()) {
                    let tile = free.swap_remove(random.below(free.len()));
                    for (copy, tile) in all_of(tile).enumerate() {
                        let seat = first(start) + copy as u8;
                        let kind = kind.into();
                        units.insert(tile, Unit { kind, seat });
                    }
                }
            }
        }
    }
    Map {
        width: choices.width,
        ground: (0..count)
            .map(|it| Ground::Land(land[place(at(it))]))
            .collect(),
        buildings,
        units,
        seats: choices.seats,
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
