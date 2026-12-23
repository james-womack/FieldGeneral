//! Editing without a window (10.19, 10.22, 10.24): every change to a map in the making is an
//! [`Edit`], and the [`Editor`] remembers the steps. It never offers what a match would refuse on
//! the tile itself. What is wrong with the map as a whole stays with the checks.

use alloc::{
    collections::{BTreeSet, VecDeque},
    string::{String, ToString},
    vec::Vec,
};

use rules::{
    board::Tile,
    data::{Building as Kind, Data, MovementClass, Terrain},
};

use crate::{
    Building, Ground, HQ, Map, OIL_WELL, SEATS, SIDES, Unit,
    check::{land_fits, site_fits, unit_fits},
    text_is_fine,
};

/// Steps that can be undone (10.22).
pub const STEPS: usize = 100;
/// Between automatic backups, in milliseconds (13.31).
pub const BACKUP_EVERY: u32 = 3 * 60 * 1000;
/// Sizes of the brush in tiles (10.19).
pub const BRUSHES: [u8; 3] = [1, 3, 5];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Paint {
        tiles: Vec<Tile>,
        terrain: Terrain,
    },
    /// Replaces what stood there. The HQ of a seat moves, since it can only have one.
    Building {
        tile: Tile,
        building: Building,
    },
    Unit {
        tile: Tile,
        unit: Unit,
    },
    /// Puts a whole suggested start down, with the HQ on this tile and the rest around it.
    Start {
        tile: Tile,
        seat: u8,
        start: Suggested,
    },
    /// Gives what stands on a tile to another seat, or buildings to nobody.
    Owner {
        tile: Tile,
        seat: Option<u8>,
    },
    /// Removes units and buildings and leaves the land.
    Erase {
        tiles: Vec<Tile>,
    },
    /// Adds or cuts tiles at each side. New ones are Plains.
    Resize {
        west: i16,
        north: i16,
        east: i16,
        south: i16,
    },
    /// How many can play. A seat that goes leaves its buildings to nobody.
    Seats(u8),
    Rename(String),
    /// Takes land, size, buildings and units of another map, such as a random one.
    Replace(Map),
}

/// Why an edit did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Outside,
    /// Nothing of this kind can stand on this land.
    Ground,
    /// A Naval Yard needs water beside it.
    NoWater,
    /// A match does not have it yet.
    NotReady,
    /// The tile holds a building or unit of someone else.
    Taken,
    /// The map has fewer seats.
    Seat,
    /// Two to eight can play.
    Seats,
    /// The map would be too small or too large.
    Size,
    Name,
    /// There is nothing to give away.
    Nothing,
    /// Too little free land around it.
    Room,
}

/// What a seat can begin with (10.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suggested {
    Standard,
    HqOnly,
    Coastal,
    Developed,
}

impl Suggested {
    pub const ALL: [Self; 4] = [Self::Standard, Self::HqOnly, Self::Coastal, Self::Developed];

    /// Besides the HQ.
    pub fn buildings(self) -> &'static [Kind] {
        match self {
            Self::Standard => &[Kind::Barracks, Kind::Factory],
            Self::HqOnly => &[],
            Self::Coastal => &[Kind::NavalYard, Kind::Barracks, Kind::Factory],
            Self::Developed => &[Kind::Barracks, Kind::Factory, Kind::City, Kind::Refinery],
        }
    }

    pub fn units(self) -> &'static [&'static str] {
        match self {
            Self::Standard => &["infantry", "infantry", "engineer"],
            Self::HqOnly => &["engineer"],
            Self::Coastal => &["lander", "infantry", "infantry", "engineer"],
            Self::Developed => &["infantry", "infantry", "engineer", "humvee", "tank"],
        }
    }
}

/// Something that an edit took off the map because its tile no longer carries it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removed {
    pub kind: String,
    pub seat: Option<u8>,
    /// Where it stood before the edit.
    pub tile: Tile,
}

pub struct Editor {
    map: Map,
    /// The whole map before each step. Even the largest map with all steps needs a few megabytes.
    undo: VecDeque<Map>,
    redo: Vec<Map>,
    /// The map before the brush went down, and what the stroke has removed.
    stroke: Option<(Map, Vec<Removed>)>,
    saved: Option<Map>,
    backed_up: Option<Map>,
    since_backup: u32,
    /// Goes up with every change, so a window knows when to draw and check again.
    revision: u64,
}

impl Editor {
    /// A new map counts as unsaved, one from the library does not.
    pub fn new(map: Map, is_saved: bool) -> Self {
        Self {
            undo: VecDeque::new(),
            redo: Vec::new(),
            stroke: None,
            saved: is_saved.then(|| map.clone()),
            backed_up: None,
            since_backup: 0,
            revision: 0,
            map,
        }
    }

    pub fn map(&self) -> &Map {
        &self.map
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Everything until [`Self::end`] is one step.
    pub fn begin(&mut self) {
        if self.stroke.is_none() {
            self.stroke = Some((self.map.clone(), Vec::new()));
        }
    }

    /// Ends a stroke and tells what it removed.
    pub fn end(&mut self) -> Vec<Removed> {
        let Some((before, removed)) = self.stroke.take() else {
            return Vec::new();
        };
        if before != self.map {
            self.remember(before);
        }
        removed
    }

    /// One step by itself, or a part of the open stroke. Tells what it removed.
    pub fn apply(&mut self, edit: &Edit, data: &Data) -> Result<Vec<Removed>, Refusal> {
        let mut map = self.map.clone();
        let removed = change(&mut map, edit, data)?;
        if map != self.map {
            let before = core::mem::replace(&mut self.map, map);
            self.revision += 1;
            match &mut self.stroke {
                Some((_, all)) => all.extend(removed.iter().cloned()),
                None => self.remember(before),
            }
        }
        Ok(removed)
    }

    fn remember(&mut self, before: Map) {
        self.redo.clear();
        self.undo.push_back(before);
        if self.undo.len() > STEPS {
            self.undo.pop_front();
        }
    }

    pub fn can_undo(&self) -> bool {
        self.stroke.is_none() && !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        self.stroke.is_none() && !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        self.can_undo() && {
            let before = self.undo.pop_back().expect("there is a step");
            let after = self.go_to(before);
            self.redo.push(after);
            true
        }
    }

    pub fn redo(&mut self) -> bool {
        self.can_redo() && {
            let after = self.redo.pop().expect("there is a step");
            let before = self.go_to(after);
            self.undo.push_back(before);
            true
        }
    }

    /// Saving is no step, so the version number stays.
    fn go_to(&mut self, map: Map) -> Map {
        self.revision += 1;
        let map = map.with_version(self.map.version);
        core::mem::replace(&mut self.map, map)
    }

    /// The library wrote this version of the current map.
    pub fn saved(&mut self, version: u32) {
        self.map.version = version;
        self.saved = Some(self.map.clone());
        self.backed_up = None;
        self.since_backup = 0;
    }

    pub fn is_saved(&self) -> bool {
        self.saved
            .as_ref()
            .is_some_and(|saved| same(saved, &self.map))
    }

    /// Whether unsaved work should be written to the backup now.
    pub fn wait(&mut self, milliseconds: u32) -> bool {
        self.since_backup = self.since_backup.saturating_add(milliseconds);
        let old = |map: &Option<Map>| map.as_ref().is_none_or(|map| !same(map, &self.map));
        let due = self.since_backup >= BACKUP_EVERY && old(&self.saved) && old(&self.backed_up);
        if due {
            self.since_backup = 0;
            self.backed_up = Some(self.map.clone());
        }
        due
    }
}

/// Everything but the version number.
fn same(a: &Map, b: &Map) -> bool {
    let Map {
        id,
        version: _,
        name,
        maker,
        earlier,
        seats,
        width,
        ground,
        buildings,
        units,
    } = a;
    (id, name, maker, earlier) == (&b.id, &b.name, &b.maker, &b.earlier)
        && (seats, width, ground) == (&b.seats, &b.width, &b.ground)
        && (buildings, units) == (&b.buildings, &b.units)
}

fn change(map: &mut Map, edit: &Edit, data: &Data) -> Result<Vec<Removed>, Refusal> {
    match edit {
        Edit::Paint { tiles, terrain } => {
            let mut removed = Vec::new();
            for &tile in tiles
                .iter()
                .filter(|&&tile| map.holds(tile))
                .collect::<Vec<_>>()
            {
                let place = map.place(tile);
                if map.ground[place] == Ground::Land(*terrain) {
                    continue;
                }
                map.ground[place] = Ground::Land(*terrain);
                clear(map, data, tile, &mut removed);
            }
            Ok(removed)
        }
        Edit::Building { tile, building } => {
            can_build(map, data, *tile, building)?;
            if building.kind == HQ {
                map.buildings
                    .retain(|_, old| old.kind != HQ || old.seat != building.seat);
            }
            map.buildings.insert(*tile, building.clone());
            Ok(Vec::new())
        }
        Edit::Unit { tile, unit } => {
            can_stand(map, data, *tile, unit)?;
            map.units.insert(*tile, unit.clone());
            Ok(Vec::new())
        }
        Edit::Start { tile, seat, start } => {
            settle(map, data, *tile, *seat, *start)?;
            Ok(Vec::new())
        }
        Edit::Owner { tile, seat } => {
            if seat.is_some_and(|seat| seat >= map.seats) {
                return Err(Refusal::Seat);
            }
            let building = map.buildings.get(tile).cloned();
            // Oil Wells belong to nobody.
            let building = building.filter(|building| building.kind != OIL_WELL);
            let unit = map.units.get(tile).cloned();
            if building.is_none() && unit.is_none() {
                return Err(Refusal::Nothing);
            }
            let hq = building.as_ref().is_some_and(|it| it.kind == HQ);
            if seat.is_none() && (hq || unit.is_some()) {
                return Err(Refusal::Seat);
            }
            if let Some(mut building) = building {
                building.seat = *seat;
                if building.kind == HQ {
                    map.buildings
                        .retain(|at, old| at == tile || old.kind != HQ || old.seat != *seat);
                }
                map.buildings.insert(*tile, building);
            }
            if let (Some(mut unit), Some(seat)) = (unit, *seat) {
                unit.seat = seat;
                map.units.insert(*tile, unit);
            }
            Ok(Vec::new())
        }
        Edit::Erase { tiles } => {
            for tile in tiles {
                map.buildings.remove(tile);
                map.units.remove(tile);
            }
            Ok(Vec::new())
        }
        Edit::Resize {
            west,
            north,
            east,
            south,
        } => resize(map, [*west, *north, *east, *south]),
        Edit::Seats(seats) => {
            if !SEATS.contains(seats) {
                return Err(Refusal::Seats);
            }
            let left: Vec<u8> = (0..*seats).collect();
            let gone = |tile: &Tile, kind: &String, seat: u8| Removed {
                kind: kind.clone(),
                seat: Some(seat),
                tile: *tile,
            };
            let buildings = map.buildings.iter().filter(|(_, it)| it.kind == HQ);
            let buildings = buildings.filter_map(|(tile, it)| Some((tile, &it.kind, it.seat?)));
            let units = map.units.iter().map(|(tile, it)| (tile, &it.kind, it.seat));
            let removed = buildings.chain(units).filter(|(.., seat)| seat >= seats);
            let removed = removed
                .map(|(tile, kind, seat)| gone(tile, kind, seat))
                .collect();
            *map = map.with_players(&left);
            map.seats = *seats;
            Ok(removed)
        }
        Edit::Rename(name) => {
            if !text_is_fine(name) {
                return Err(Refusal::Name);
            }
            map.name = name.to_string();
            Ok(Vec::new())
        }
        Edit::Replace(other) => {
            *map = Map {
                id: map.id.clone(),
                version: map.version,
                name: map.name.clone(),
                maker: map.maker.clone(),
                earlier: map.earlier.clone(),
                ..other.clone()
            };
            Ok(Vec::new())
        }
    }
}

/// Tiles that new things of a start may lie away from its HQ.
const REACH: u32 = 7;

/// Buildings keep a tile between each other, so units find a way out and through.
fn settle(
    map: &mut Map,
    data: &Data,
    tile: Tile,
    seat: u8,
    start: Suggested,
) -> Result<(), Refusal> {
    let own = |kind: &str| Building {
        kind: kind.into(),
        seat: Some(seat),
    };
    change(
        map,
        &Edit::Building {
            tile,
            building: own(HQ),
        },
        data,
    )?;
    let mut near: Vec<Tile> = map.tiles().map(|(tile, _)| tile).collect();
    near.retain(|other| (1..=REACH).contains(&tile.distance(*other)));
    near.sort_by_key(|other| (tile.distance(*other), other.y, other.x));
    for kind in start.buildings() {
        let building = own(kind.id());
        let fits = |place: &&Tile| {
            let free = |other: &Tile| other.distance(**place) >= 2;
            can_build(map, data, **place, &building).is_ok()
                && !map.units.contains_key(*place)
                && map.buildings.keys().all(free)
        };
        let place = *near.iter().find(fits).ok_or(Refusal::Room)?;
        map.buildings.insert(place, building);
    }
    for kind in start.units() {
        let unit = Unit {
            kind: (*kind).into(),
            seat,
        };
        let fits = |place: &&Tile| {
            !map.units.contains_key(*place)
                && !map.buildings.contains_key(*place)
                && can_stand(map, data, **place, &unit).is_ok()
        };
        let place = *near.iter().find(fits).ok_or(Refusal::Room)?;
        map.units.insert(place, unit);
    }
    Ok(())
}

/// Whether units of this kind start in the air and so have nothing to do with the ground.
fn flies(data: &Data, kind: &str) -> bool {
    let unit = data.unit(kind);
    unit.is_some_and(|unit| unit.class == MovementClass::Air)
}

/// Whether this building may be put here now.
pub fn can_build(map: &Map, data: &Data, tile: Tile, building: &Building) -> Result<(), Refusal> {
    if !map.holds(tile) {
        return Err(Refusal::Outside);
    }
    let well = building.kind == OIL_WELL;
    if !well && Kind::named(&building.kind).is_none() {
        return Err(Refusal::NotReady);
    }
    if building.seat.is_some_and(|seat| well || seat >= map.seats)
        || building.kind == HQ && building.seat.is_none()
    {
        return Err(Refusal::Seat);
    }
    if !land_fits(map, &building.kind, tile) {
        return Err(Refusal::Ground);
    }
    if !site_fits(map, &building.kind, tile) {
        return Err(Refusal::NoWater);
    }
    // Aircraft start above it.
    let blocks = |unit: &&Unit| !well && !flies(data, &unit.kind);
    let unit = map.units.get(&tile).filter(blocks);
    if unit.is_some_and(|unit| Some(unit.seat) != building.seat) {
        return Err(Refusal::Taken);
    }
    Ok(())
}

/// Whether this unit may be put here now.
pub fn can_stand(map: &Map, data: &Data, tile: Tile, unit: &Unit) -> Result<(), Refusal> {
    if !map.holds(tile) {
        return Err(Refusal::Outside);
    }
    let id = data.unit_id(&unit.kind);
    let id = id.ok_or(Refusal::NotReady)?;
    if unit.seat >= map.seats {
        return Err(Refusal::Seat);
    }
    if !unit_fits(map, data, id, tile) {
        return Err(Refusal::Ground);
    }
    let building = map.buildings.get(&tile);
    let building = building.filter(|it| it.kind != OIL_WELL && !flies(data, &unit.kind));
    if building.is_some_and(|building| building.seat != Some(unit.seat)) {
        return Err(Refusal::Taken);
    }
    Ok(())
}

/// Removes what the land of this tile no longer carries. Names from other versions stay.
fn clear(map: &mut Map, data: &Data, tile: Tile, removed: &mut Vec<Removed>) {
    let building = map.buildings.get(&tile);
    let known = |kind: &str| kind == OIL_WELL || Kind::named(kind).is_some();
    if building.is_some_and(|it| known(&it.kind) && !land_fits(map, &it.kind, tile)) {
        let Building { kind, seat } = map.buildings.remove(&tile).expect("it is there");
        removed.push(Removed { kind, seat, tile });
    }
    let unit = map.units.get(&tile);
    let id = unit.and_then(|unit| data.unit_id(&unit.kind));
    if id.is_some_and(|id| !unit_fits(map, data, id, tile)) {
        let Unit { kind, seat } = map.units.remove(&tile).expect("it is there");
        let seat = Some(seat);
        removed.push(Removed { kind, seat, tile });
    }
}

fn resize(map: &mut Map, [west, north, east, south]: [i16; 4]) -> Result<Vec<Removed>, Refusal> {
    let side = |old: u8, before: i16, after: i16| {
        let new = i16::from(old).checked_add(before)?.checked_add(after)?;
        u8::try_from(new).ok().filter(|new| SIDES.contains(new))
    };
    let width = side(map.width, west, east).ok_or(Refusal::Size)?;
    let height = side(map.height(), north, south).ok_or(Refusal::Size)?;
    let moved = |tile: Tile| {
        let x = u8::try_from(i16::from(tile.x) + west).ok()?;
        let y = u8::try_from(i16::from(tile.y) + north).ok()?;
        (x < width && y < height).then(|| Tile::new(x, y))
    };
    let mut new = Map {
        width,
        ground: alloc::vec![
            Ground::Land(Terrain::Plains);
            usize::from(width) * usize::from(height)
        ],
        buildings: Default::default(),
        units: Default::default(),
        ..map.clone()
    };
    let mut removed = Vec::new();
    for (tile, ground) in map.tiles() {
        if let Some(to) = moved(tile) {
            let place = new.place(to);
            new.ground[place] = ground;
        }
    }
    for (&tile, building) in &map.buildings {
        match moved(tile) {
            Some(to) => drop(new.buildings.insert(to, building.clone())),
            None => removed.push(Removed {
                kind: building.kind.clone(),
                seat: building.seat,
                tile,
            }),
        }
    }
    for (&tile, unit) in &map.units {
        match moved(tile) {
            Some(to) => drop(new.units.insert(to, unit.clone())),
            None => removed.push(Removed {
                kind: unit.kind.clone(),
                seat: Some(unit.seat),
                tile,
            }),
        }
    }
    *map = new;
    Ok(removed)
}

/// The square under a brush, without what is outside.
pub fn brush(map: &Map, center: Tile, size: u8) -> Vec<Tile> {
    let reach = size / 2;
    rectangle(
        map,
        Tile::new(
            center.x.saturating_sub(reach),
            center.y.saturating_sub(reach),
        ),
        Tile::new(
            center.x.saturating_add(reach),
            center.y.saturating_add(reach),
        ),
    )
}

/// All tiles between two corners in any order.
pub fn rectangle(map: &Map, a: Tile, b: Tile) -> Vec<Tile> {
    let right = a.x.max(b.x).min(map.width - 1);
    let bottom = a.y.max(b.y).min(map.height() - 1);
    let rows = a.y.min(b.y)..=bottom;
    rows.flat_map(|y| (a.x.min(b.x)..=right).map(move |x| Tile::new(x, y)))
        .collect()
}

/// A straight line as wide as the brush. Tiles of a thin one touch along their sides, so a road
/// or a row of mountains has no gap.
pub fn line(map: &Map, a: Tile, b: Tile, size: u8) -> Vec<Tile> {
    let [mut x, mut y] = [i32::from(a.x), i32::from(a.y)];
    let [to_x, to_y] = [i32::from(b.x), i32::from(b.y)];
    let (wide, high) = ((to_x - x).abs(), (to_y - y).abs());
    let (step_x, step_y) = ((to_x - x).signum(), (to_y - y).signum());
    let mut found = BTreeSet::new();
    let (mut done_x, mut done_y) = (0, 0);
    loop {
        found.extend(brush(map, Tile::new(x as u8, y as u8), size));
        if (x, y) == (to_x, to_y) {
            return found.into_iter().collect();
        }
        // Take the step that stays closest to the true line.
        let across =
            done_y == high || done_x < wide && (2 * done_x + 1) * high < (2 * done_y + 1) * wide;
        if across {
            x += step_x;
            done_x += 1;
        } else {
            y += step_y;
            done_y += 1;
        }
    }
}

/// Every tile with the same land that is connected along sides.
pub fn fill(map: &Map, from: Tile) -> Vec<Tile> {
    let Some(ground) = map.ground(from) else {
        return Vec::new();
    };
    let mut found = BTreeSet::from([from]);
    let mut open = alloc::vec![from];
    while let Some(tile) = open.pop() {
        for (x, y) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let x = tile.x.checked_add_signed(x);
            let y = tile.y.checked_add_signed(y);
            if let (Some(x), Some(y)) = (x, y) {
                let next = Tile::new(x, y);
                if map.ground(next) == Some(ground) && found.insert(next) {
                    open.push(next);
                }
            }
        }
    }
    found.into_iter().collect()
}
