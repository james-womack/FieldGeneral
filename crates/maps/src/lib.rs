//! Maps: the file format, the checks and the editing steps (13.31, 10.12). Files on the disk belong
//! to `store`, so everything here works on text and can be tested without a folder.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod check;
pub mod edit;
mod file;
pub mod random;

pub use check::{Problem, Side, Start, What, check, start};
pub use file::{FORMAT, LARGEST, ReadError, read, write};

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::ops::RangeInclusive;

use rules::{board::Tile, data::Terrain};

/// Tiles along one side (10.1).
pub const SIDES: RangeInclusive<u8> = 12..=96;
/// One for each HQ (10.16).
pub const SEATS: RangeInclusive<u8> = 2..=8;
/// Seats of a new map.
const NEW_SEATS: u8 = 2;
/// Characters in the name of a map or its maker.
pub const NAME_LENGTH: usize = 32;
/// Earlier makers that a file remembers, the newest ones.
pub const MAKERS: usize = 16;
/// The only building that every seat needs.
pub const HQ: &str = "hq";
/// Stands among the buildings of a map and belongs to nobody.
pub const OIL_WELL: &str = "oil_well";

/// The ground of one tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Land(Terrain),
    /// From another version of the game. It is kept, but the map cannot be played.
    Unknown(char),
}

/// A name in a file that never changes, also when the map gets another title. Sixteen of `0-9a-f`,
/// so it can be a folder.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MapId(String);

impl MapId {
    pub fn parse(text: &str) -> Option<Self> {
        let plain = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        (text.len() == 16 && text.bytes().all(plain)).then(|| Self(text.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub kind: String,
    /// Counted from 0. `None` belongs to nobody.
    pub seat: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub kind: String,
    /// Counted from 0.
    pub seat: u8,
}

/// A map in the making. It always has a legal size and nothing outside it, and may break any
/// other rule until [`check`] finds no error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    pub(crate) id: MapId,
    /// Counts how often it was saved.
    pub(crate) version: u32,
    pub(crate) name: String,
    pub(crate) maker: String,
    /// Whose maps this one was copied from, the oldest first.
    pub(crate) earlier: Vec<String>,
    pub(crate) seats: u8,
    pub(crate) width: u8,
    /// Rows from north to south.
    pub(crate) ground: Vec<Ground>,
    pub(crate) buildings: BTreeMap<Tile, Building>,
    pub(crate) units: BTreeMap<Tile, Unit>,
}

impl Map {
    /// Plains everywhere and nothing on them. `None` if a side, a name or the seats break a limit.
    pub fn new(id: MapId, name: &str, maker: &str, width: u8, height: u8) -> Option<Self> {
        let sides = SIDES.contains(&width) && SIDES.contains(&height);
        (sides && text_is_fine(name) && text_is_fine(maker)).then(|| Self {
            id,
            version: 0,
            name: name.into(),
            maker: maker.into(),
            earlier: Vec::new(),
            seats: NEW_SEATS,
            width,
            ground: vec![Ground::Land(Terrain::Plains); usize::from(width) * usize::from(height)],
            buildings: BTreeMap::new(),
            units: BTreeMap::new(),
        })
    }

    /// Someone's own copy, which credits everyone before (10.28).
    pub fn copy(&self, id: MapId, name: &str, maker: &str) -> Option<Self> {
        if !text_is_fine(name) || !text_is_fine(maker) {
            return None;
        }
        let mut copy = Self {
            id,
            version: 0,
            name: name.into(),
            maker: maker.into(),
            ..self.clone()
        };
        if self.maker != maker && self.earlier.last() != Some(&self.maker) {
            copy.earlier.push(self.maker.clone());
            let extra = copy.earlier.len().saturating_sub(MAKERS);
            copy.earlier.drain(..extra);
        }
        Some(copy)
    }

    /// The map for a match in which only these seats play, in this order (10.16). The HQs and
    /// units of the others go, and their buildings turn neutral.
    pub fn with_players(&self, playing: &[u8]) -> Self {
        let new = |seat: u8| playing.iter().position(|&it| it == seat);
        let new = |seat: u8| new(seat).map(|place| place as u8);
        let mut map = self.clone();
        map.seats = playing.len() as u8;
        map.buildings
            .retain(|_, it| it.kind != HQ || it.seat.is_some_and(|seat| playing.contains(&seat)));
        for building in map.buildings.values_mut() {
            building.seat = building.seat.and_then(new);
        }
        map.units.retain(|_, unit| playing.contains(&unit.seat));
        for unit in map.units.values_mut() {
            unit.seat = new(unit.seat).expect("only players' units are left");
        }
        map
    }

    pub fn id(&self) -> &MapId {
        &self.id
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    /// Only the library counts versions.
    pub fn with_version(self, version: u32) -> Self {
        Self { version, ..self }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn maker(&self) -> &str {
        &self.maker
    }

    pub fn earlier(&self) -> &[String] {
        &self.earlier
    }

    pub fn seats(&self) -> u8 {
        self.seats
    }

    pub fn width(&self) -> u8 {
        self.width
    }

    pub fn height(&self) -> u8 {
        (self.ground.len() / usize::from(self.width)) as u8
    }

    pub fn holds(&self, tile: Tile) -> bool {
        tile.x < self.width && tile.y < self.height()
    }

    /// `None` outside the map.
    pub fn ground(&self, tile: Tile) -> Option<Ground> {
        self.holds(tile).then(|| self.ground[self.place(tile)])
    }

    /// The known terrain of a tile on the map.
    pub fn terrain(&self, tile: Tile) -> Option<Terrain> {
        match self.ground(tile)? {
            Ground::Land(terrain) => Some(terrain),
            Ground::Unknown(_) => None,
        }
    }

    pub fn buildings(&self) -> &BTreeMap<Tile, Building> {
        &self.buildings
    }

    pub fn units(&self) -> &BTreeMap<Tile, Unit> {
        &self.units
    }

    pub fn tiles(&self) -> impl Iterator<Item = (Tile, Ground)> + '_ {
        let height = self.height();
        (0..height)
            .flat_map(|y| (0..self.width).map(move |x| Tile::new(x, y)))
            .zip(self.ground.iter().copied())
    }

    pub(crate) fn place(&self, tile: Tile) -> usize {
        usize::from(tile.y) * usize::from(self.width) + usize::from(tile.x)
    }
}

/// Every map that comes with the game, in the order to show them.
pub fn built_in() -> Vec<Map> {
    let others = [
        include_str!("../data/tank_country.ron"),
        include_str!("../data/three_ways.ron"),
        include_str!("../data/high_pass.ron"),
        include_str!("../data/island_chain.ron"),
        include_str!("../data/two_ridges.ron"),
        include_str!("../data/four_corners.ron"),
        include_str!("../data/free_for_all.ron"),
    ];
    let others = others.map(|text| read(text).expect("the built-in maps are correct"));
    [crossroads()].into_iter().chain(others).collect()
}

/// The smallest map that comes with the game, chosen at first.
pub fn crossroads() -> Map {
    read(include_str!("../data/crossroads.ron")).expect("the built-in map is correct")
}

/// One line of plain text of a sensible length, since maps come from other people. Signs that
/// draw nothing or turn the direction of writing could make two names look alike.
pub fn text_is_fine(text: &str) -> bool {
    let odd = |sign: char| {
        sign.is_control()
            || matches!(sign, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
                | '\u{fff0}'..='\u{ffff}' | '\u{e0000}'..='\u{e0fff}')
    };
    let length = text.chars().count();
    (1..=NAME_LENGTH).contains(&length) && text.trim() == text && !text.chars().any(odd)
}

/// Cuts and cleans any text until it can be a name, or gives the other one.
pub fn clean(text: &str, instead: &str) -> String {
    let kept: String = text.trim().chars().take(NAME_LENGTH).collect();
    let kept = kept.trim();
    match text_is_fine(kept) {
        true => kept.to_string(),
        false => instead.to_string(),
    }
}
