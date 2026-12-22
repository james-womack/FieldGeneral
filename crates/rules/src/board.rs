//! The square board.

use alloc::{vec, vec::Vec};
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

/// Terrain only. Units and buildings belong to whoever knows about them.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "AnyBoard")]
pub struct Board {
    width: u8,
    /// Rows from north to south.
    terrain: Vec<Terrain>,
}

/// A board as read, before its size is checked.
#[derive(Deserialize)]
struct AnyBoard {
    width: u8,
    terrain: Vec<Terrain>,
}

impl TryFrom<AnyBoard> for Board {
    type Error = &'static str;

    fn try_from(board: AnyBoard) -> Result<Self, Self::Error> {
        Self::new(board.width, board.terrain).ok_or("the board does not fill whole rows")
    }
}

impl Board {
    /// `None` unless `terrain` fills whole rows and every tile can be named.
    pub fn new(width: u8, terrain: Vec<Terrain>) -> Option<Self> {
        let fits = width > 0
            && !terrain.is_empty()
            && terrain.len().is_multiple_of(usize::from(width))
            && terrain.len() / usize::from(width) <= usize::from(u8::MAX);
        fits.then_some(Self { width, terrain })
    }

    /// One terrain everywhere. Panics if a side is 0.
    pub fn filled(width: u8, height: u8, terrain: Terrain) -> Self {
        let tiles = vec![terrain; usize::from(width) * usize::from(height)];
        Self::new(width, tiles).expect("a board needs both sides above 0")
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

    pub fn tiles(&self) -> impl Iterator<Item = (Tile, Terrain)> + '_ {
        (0..self.height())
            .flat_map(|y| (0..self.width).map(move |x| Tile::new(x, y)))
            .zip(self.terrain.iter().copied())
    }
}
