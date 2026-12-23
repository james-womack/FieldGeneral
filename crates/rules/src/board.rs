//! The square board.

use alloc::{collections::BTreeSet, vec, vec::Vec};
use serde::{Deserialize, Serialize};

use crate::data::Terrain;

/// `x` grows east and `y` grows south.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Tile {
    pub x: u8,
    pub y: u8,
}

impl Tile {
    pub const fn new(x: u8, y: u8) -> Self {
        Self { x, y }
    }

    /// Steps between two tiles. Range and sight use the same count.
    pub fn distance(self, other: Self) -> u32 {
        u32::from(self.x.abs_diff(other.x)) + u32::from(self.y.abs_diff(other.y))
    }

    /// The next tile in a direction, which may lie outside the board.
    pub fn step(self, direction: Direction) -> Option<Self> {
        let Self { x, y } = self;
        Some(match direction {
            Direction::North => Self::new(x, y.checked_sub(1)?),
            Direction::East => Self::new(x.checked_add(1)?, y),
            Direction::South => Self::new(x, y.checked_add(1)?),
            Direction::West => Self::new(x.checked_sub(1)?, y),
        })
    }
}

/// Where on a tile something is. Each layer of a tile holds one unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Layer {
    /// Ground units, buildings, parked aircraft and beached landers.
    Ground,
    /// Vessels, surfaced submarines too.
    Surface,
    Submerged,
    Air,
    /// Aircraft aboard the Carrier on this tile. Nothing sees, hits or meets them there.
    Aboard,
}

/// One layer of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Spot {
    pub tile: Tile,
    pub layer: Layer,
}

impl Spot {
    pub const fn new(tile: Tile, layer: Layer) -> Self {
        Self { tile, layer }
    }

    pub const fn ground(tile: Tile) -> Self {
        Self::new(tile, Layer::Ground)
    }
}

/// In the order that settles equal routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];
}

/// Terrain and Oil Wells. Units, buildings and claims belong to whoever knows about them.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "AnyBoard")]
pub struct Board {
    width: u8,
    /// Rows from north to south.
    terrain: Vec<Terrain>,
    wells: BTreeSet<Tile>,
}

/// A board as read, before its size is checked.
#[derive(Deserialize)]
struct AnyBoard {
    width: u8,
    terrain: Vec<Terrain>,
    wells: BTreeSet<Tile>,
}

impl TryFrom<AnyBoard> for Board {
    type Error = &'static str;

    fn try_from(board: AnyBoard) -> Result<Self, Self::Error> {
        let AnyBoard {
            width,
            terrain,
            wells,
        } = board;
        let board = Self::new(width, terrain).ok_or("the board does not fill whole rows")?;
        match wells.iter().all(|&tile| board.terrain(tile).is_some()) {
            true => Ok(Self { wells, ..board }),
            false => Err("an Oil Well lies outside the board"),
        }
    }
}

impl Board {
    /// `None` unless `terrain` fills whole rows and every tile can be named.
    pub fn new(width: u8, terrain: Vec<Terrain>) -> Option<Self> {
        let fits = width > 0
            && !terrain.is_empty()
            && terrain.len().is_multiple_of(usize::from(width))
            && terrain.len() / usize::from(width) <= usize::from(u8::MAX);
        fits.then_some(Self {
            width,
            terrain,
            wells: BTreeSet::new(),
        })
    }

    /// One terrain everywhere. Panics if a side is 0.
    pub fn filled(width: u8, height: u8, terrain: Terrain) -> Self {
        let tiles = vec![terrain; usize::from(width) * usize::from(height)];
        Self::new(width, tiles).expect("a board needs both sides above 0")
    }

    /// The same board with Oil Wells on these tiles. Panics if one lies outside.
    pub fn with_wells(self, wells: BTreeSet<Tile>) -> Self {
        let inside = wells.iter().all(|&tile| self.terrain(tile).is_some());
        assert!(inside, "an Oil Well lies outside the board");
        Self { wells, ..self }
    }

    pub fn wells(&self) -> &BTreeSet<Tile> {
        &self.wells
    }

    pub fn has_well(&self, tile: Tile) -> bool {
        self.wells.contains(&tile)
    }

    /// Changes the land of a tile, as clearing does. Panics outside the board.
    pub fn set_terrain(&mut self, tile: Tile, terrain: Terrain) {
        assert!(tile.x < self.width, "outside the board");
        let index = usize::from(tile.y) * usize::from(self.width) + usize::from(tile.x);
        self.terrain[index] = terrain;
    }

    pub fn width(&self) -> u8 {
        self.width
    }

    pub fn height(&self) -> u8 {
        (self.terrain.len() / usize::from(self.width)) as u8
    }

    /// `None` outside the board.
    pub fn terrain(&self, tile: Tile) -> Option<Terrain> {
        if tile.x >= self.width {
            return None;
        }
        let index = usize::from(tile.y) * usize::from(self.width) + usize::from(tile.x);
        self.terrain.get(index).copied()
    }

    /// The tiles beside one, in the order of [`Direction::ALL`].
    pub fn beside(&self, tile: Tile) -> impl Iterator<Item = (Tile, Terrain)> + '_ {
        let sides = Direction::ALL.into_iter();
        let tiles = sides.filter_map(move |side| tile.step(side));
        tiles.filter_map(|tile| Some((tile, self.terrain(tile)?)))
    }

    pub fn is_coast(&self, tile: Tile) -> bool {
        self.beside(tile).any(|(_, land)| land == Terrain::Water)
    }

    pub fn tiles(&self) -> impl Iterator<Item = (Tile, Terrain)> + '_ {
        (0..self.height())
            .flat_map(|y| (0..self.width).map(move |x| Tile::new(x, y)))
            .zip(self.terrain.iter().copied())
    }
}
