//! Small pictures of whole maps for lists and lobbies.

use maps::{HQ, Map, OIL_WELL};
use rules::data::Terrain;
use view::message::Color as Side;

use crate::board::shade;

/// Points along one side of a tile.
const SIDE: usize = 4;

/// Rows of colors from north to south.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub points: Vec<[u8; 3]>,
}

/// What a piece of land looks like from far above.
pub fn tone(terrain: Terrain) -> [u8; 3] {
    match terrain {
        Terrain::Plains => [139, 152, 96],
        Terrain::Road => [112, 114, 118],
        Terrain::Forest => [62, 92, 52],
        Terrain::Swamp => [98, 104, 82],
        Terrain::Desert => [196, 178, 134],
        Terrain::Beach => [214, 200, 160],
        Terrain::Hill => [166, 150, 92],
        Terrain::Mountain => [128, 124, 120],
        Terrain::Urban => [168, 142, 126],
        Terrain::Water => [74, 116, 142],
    }
}

/// Seats have the colors of the editor, in order.
pub fn picture(map: &Map, sides: &[Side]) -> Picture {
    let (width, height) = (usize::from(map.width()), usize::from(map.height()));
    let mut points = vec![[0; 3]; width * height * SIDE * SIDE];
    let mut fill = |x: u8, y: u8, edge: usize, color: [u8; 3]| {
        for dy in edge..SIDE - edge {
            for dx in edge..SIDE - edge {
                let row = usize::from(y) * SIDE + dy;
                points[row * width * SIDE + usize::from(x) * SIDE + dx] = color;
            }
        }
    };
    for (tile, _) in map.tiles() {
        let land = map.terrain(tile).map_or([0; 3], tone);
        fill(tile.x, tile.y, 0, land);
    }
    let color = |seat: Option<u8>| {
        let side = seat.and_then(|seat| sides.get(usize::from(seat)));
        side.map_or([230; 3], |side| {
            let color = shade(*side).to_srgba();
            [color.red, color.green, color.blue].map(|part| (part * 255.) as u8)
        })
    };
    for (tile, building) in map.buildings() {
        match building.kind.as_str() {
            HQ => fill(tile.x, tile.y, 0, color(building.seat)),
            OIL_WELL => fill(tile.x, tile.y, 1, [20; 3]),
            // A dark frame tells a building from a unit.
            _ => {
                fill(tile.x, tile.y, 0, [40; 3]);
                fill(tile.x, tile.y, 1, color(building.seat));
            }
        }
    }
    for (tile, unit) in map.units() {
        fill(tile.x, tile.y, 1, color(Some(unit.seat)));
    }
    Picture {
        width: width * SIDE,
        height: height * SIDE,
        points,
    }
}
