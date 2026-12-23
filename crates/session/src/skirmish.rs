//! A match on any map without errors.

use maps::{Map, Problem};
use rules::{
    command::PlayerId,
    data::{BUILT_IN, Data},
};
use sim::{Seat, Setup};
use view::message::{Match, Person, Timer};

use crate::{Start, new_seed};

/// Everything the lobby decides besides the map.
#[derive(Clone, Debug)]
pub struct Lobby {
    /// One for each seat of the map, in order.
    pub players: Vec<Person>,
    pub timer: Option<Timer>,
    pub tick_limit: Option<u32>,
    /// What every player starts with (9.19).
    pub money: u32,
    /// The seats on each device, the host's own first.
    pub devices: Vec<Vec<PlayerId>>,
}

/// The balance values of every new match.
pub fn data() -> Data {
    Data::load(&BUILT_IN).expect("the built-in files are correct")
}

/// Copies the map into the match, so no later change of the map can reach it. Fails with every
/// error of the map.
pub fn start(map: &Map, lobby: Lobby) -> Result<Start, Vec<Problem>> {
    let data = data();
    let maps::Start {
        board,
        seats,
        neutral,
    } = maps::start(map, &data)?;
    let seats = seats.into_iter().map(|side| Seat {
        hq: side.hq,
        buildings: side.buildings,
        units: side.units,
    });
    let setup = Setup {
        board,
        seats: seats.collect(),
        neutral,
        money: lobby.money,
        tick_limit: lobby.tick_limit,
        seed: new_seed(),
        data: data.clone(),
    };
    Ok(Start {
        info: Match {
            map: map.name().into(),
            players: lobby.players,
            timer: lobby.timer,
            data,
        },
        setup,
        devices: lobby.devices,
    })
}
