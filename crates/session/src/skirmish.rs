//! The small built-in match, until the map editor brings map files at stage 3.

use rules::{
    board::{Board, Tile},
    command::PlayerId,
    data::{BUILT_IN, Data, Terrain},
};
use sim::{Seat, Setup};
use view::message::{Match, Person, Timer};

use crate::{Start, new_seed};

/// 12 × 12 on open ground, the same after half a turn, so neither side has a better start.
///
/// `H` is an HQ, `i` Infantry and `t` a Tank on Plains, `=` Road, `:` Desert, `.` Plains. The first
/// player has the west half.
const CROSSROADS: [&str; 12] = [
    "............",
    "...::.......",
    "...t...::...",
    ".i......t...",
    "..i.......i.",
    ".H====...i..",
    "..i...====H.",
    ".i.......i..",
    "...t......i.",
    "...::...t...",
    ".......::...",
    "............",
];

pub const CROSSROADS_NAME: &str = "Crossroads";

/// Two players on the built-in map.
pub fn crossroads(
    players: [Person; 2],
    timer: Option<Timer>,
    tick_limit: Option<u32>,
    devices: Vec<Vec<PlayerId>>,
) -> Start {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    let unit = |id| data.unit_id(id).expect("in the data files");
    let (infantry, tank) = (unit("infantry"), unit("tank"));
    let mut terrain = Vec::new();
    let mut hqs = Vec::new();
    let mut units = [Vec::new(), Vec::new()];
    for (y, row) in CROSSROADS.iter().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let tile = Tile::new(x as u8, y as u8);
            let side = usize::from(x >= row.len() / 2);
            terrain.push(match symbol {
                '=' => Terrain::Road,
                ':' => Terrain::Desert,
                _ => Terrain::Plains,
            });
            match symbol {
                'H' => hqs.push(tile),
                'i' => units[side].push((infantry, tile)),
                't' => units[side].push((tank, tile)),
                _ => {}
            }
        }
    }
    let seats = hqs
        .into_iter()
        .zip(units)
        .map(|(hq, units)| Seat { hq, units });
    let setup = Setup {
        board: Board::new(12, terrain).expect("whole rows"),
        seats: seats.collect(),
        tick_limit,
        seed: new_seed(),
        data: data.clone(),
    };
    Start {
        info: Match {
            map: CROSSROADS_NAME.into(),
            players: players.into(),
            timer,
            data,
        },
        setup,
        devices,
    }
}
