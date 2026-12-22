//! Starting a match.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use rules::{
    actor::Kind,
    board::{Board, Tile},
    command::{ActorId, PlayerId},
    data::{Cover, Data, Terrain, UnitId},
    numbers::Quarters,
    route::Walker,
};

use crate::{
    event::{Event, EventKind},
    fingerprint::Fingerprint,
    state::{Actor, Known, Now, Player, State},
};

/// Everything a match starts with. The same setup and commands always give the same match.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Setup {
    pub data: Data,
    pub board: Board,
    /// Two to eight players, each on their own side.
    pub seats: Vec<Seat>,
    /// The match is a draw once this tick has passed.
    pub tick_limit: Option<u32>,
    /// The hidden match seed. It only orders actors with equal tick and speed.
    pub seed: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Seat {
    pub hq: Tile,
    pub units: Vec<(UnitId, Tile)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// Fewer than two or more than eight.
    SeatCount(usize),
    /// Ground with cover, or that blocks or hides, comes with stage 4.
    TerrainNotReady(Terrain),
    /// Outside the board, not Plains or Road, or on another HQ.
    HqPlace(Tile),
    /// Only Infantry and Tanks are ready.
    UnitNotReady(UnitId),
    /// Outside the board, on another unit or on another player's HQ.
    UnitPlace(Tile),
    NoUnits(PlayerId),
}

impl State {
    /// Places everything and plays up to the first group that needs input.
    pub fn start(setup: Setup) -> Result<(Self, Vec<Event>), StartError> {
        check(&setup)?;
        let values = &setup.data.match_values;
        let mut actors = BTreeMap::new();
        for (index, seat) in setup.seats.iter().enumerate() {
            let owner = PlayerId(index as u8);
            let units = seat.units.iter().map(|&(unit, tile)| {
                let health = setup.data.unit_values(unit).health;
                (ActorId::StartUnit(tile), Kind::Unit(unit), tile, health)
            });
            // HQs cannot be damaged, so their health never matters.
            let hq = (ActorId::StartBuilding(seat.hq), Kind::Hq, seat.hq, 0);
            for (id, kind, tile, health) in units.chain([hq]) {
                let speed = match kind {
                    Kind::Unit(unit) => setup.data.unit_values(unit).speed,
                    Kind::Hq => values.building_speed,
                };
                let actor = Actor {
                    owner: Some(owner),
                    kind,
                    tile,
                    health,
                    // First activations save nothing, so any discount and AP will do.
                    due: Some(rules::numbers::delay(
                        values.base_cooldown,
                        speed,
                        values.unit_discount,
                        0,
                        1,
                    )),
                    suspended: None,
                    capturing: None,
                    rest: false,
                    detected: BTreeSet::new(),
                };
                actors.insert(id, actor);
            }
        }
        let players = setup.seats.iter().map(|_| Player::default()).collect();
        let mut state = Self {
            mark: Fingerprint::of(&setup),
            setup,
            now: Now {
                tick: 0,
                players,
                actors,
                open: None,
                outcome: None,
            },
        };
        let mut events = Vec::new();
        for player in state.players() {
            state.first_look(player, &mut events);
        }
        state.advance(&mut events);
        Ok((state, events))
    }

    /// Everyone has the map, so every enemy start is known, in sight or as a marker (10.6, J16).
    fn first_look(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        let (own, others): (Vec<_>, Vec<_>) = self
            .now
            .actors
            .iter()
            .partition(|(_, actor)| actor.owner == Some(player));
        let own = own.into_iter().map(|(&id, _)| id).collect();
        let known = others
            .into_iter()
            .map(|(&id, actor)| (id, Known::of(actor, actor.tile, false)))
            .collect();
        self.now.players[player.index()].known = known;
        self.look(player);
        let known = self.now.players[player.index()].known.clone();
        self.push(events, EventKind::Placed { player, own, known });
    }
}

fn check(setup: &Setup) -> Result<(), StartError> {
    let count = setup.seats.len();
    if !(2..=8).contains(&count) {
        return Err(StartError::SeatCount(count));
    }
    let none = Cover {
        direct: 0,
        indirect: 0,
    };
    for (_, terrain) in setup.board.tiles() {
        let values = setup.data.terrain(terrain);
        let open = values.line_clearance == 0 && !values.conceals;
        if !open || values.foot_cover != none || values.other_cover != none {
            return Err(StartError::TerrainNotReady(terrain));
        }
    }
    let mut hqs = BTreeMap::new();
    for (index, seat) in setup.seats.iter().enumerate() {
        let ground = setup.board.terrain(seat.hq);
        if !matches!(ground, Some(Terrain::Plains | Terrain::Road))
            || hqs.insert(seat.hq, index).is_some()
        {
            return Err(StartError::HqPlace(seat.hq));
        }
    }
    let mut taken = BTreeSet::new();
    for (index, seat) in setup.seats.iter().enumerate() {
        if seat.units.is_empty() {
            return Err(StartError::NoUnits(PlayerId(index as u8)));
        }
        for &(unit, tile) in &seat.units {
            let Some(values) = setup
                .data
                .units
                .get(unit.0)
                .filter(|values| ["infantry", "tank"].contains(&values.id.as_str()))
            else {
                return Err(StartError::UnitNotReady(unit));
            };
            let walker = Walker {
                data: &setup.data,
                board: &setup.board,
                class: values.class,
                allowance: values.movement,
                used: Quarters::default(),
            };
            if walker.enter(Quarters::default(), tile).is_err()
                || hqs.get(&tile).is_some_and(|&owner| owner != index)
                || !taken.insert(tile)
            {
                return Err(StartError::UnitPlace(tile));
            }
        }
    }
    Ok(())
}
