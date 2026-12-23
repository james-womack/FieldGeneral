//! Starting a match.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use rules::{
    actor::Kind,
    board::{Board, Layer, Spot, Tile},
    command::{ActorId, PlayerId},
    data::{Building, Data, MovementClass, UnitId},
    economy::{capacity, full_health, ground_fits, layer_on, start_layer, well_fits},
};

use crate::{
    event::{Event, EventKind},
    fingerprint::Fingerprint,
    state::{Actor, Known, Ledger, Now, Passenger, Player, State},
};

/// Everything a match starts with. The same setup and commands always give the same match.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Setup {
    pub data: Data,
    pub board: Board,
    /// Two to eight players, each on their own side.
    pub seats: Vec<Seat>,
    /// Buildings that belong to nobody yet.
    pub neutral: Vec<(Building, Tile)>,
    /// What every player starts with.
    pub money: u32,
    /// The match is a draw once this tick has passed.
    pub tick_limit: Option<u32>,
    /// The hidden match seed. It only orders actors with equal tick and speed.
    pub seed: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Seat {
    pub hq: Tile,
    /// Every other building.
    pub buildings: Vec<(Building, Tile)>,
    pub units: Vec<(UnitId, Tile)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// Fewer than two or more than eight.
    SeatCount(usize),
    /// Outside the board, not Plains or Road, or on another building or an Oil Well.
    BuildingPlace(Tile),
    /// A seat has exactly one HQ, and there is no neutral one.
    ExtraHq(Tile),
    /// Not on open land.
    WellPlace(Tile),
    /// Not in the data files.
    UnknownUnit(UnitId),
    /// Outside the board, on another unit or on a building of someone else.
    UnitPlace(Tile),
    /// The units need more supply than the player starts with.
    Supply(PlayerId),
    /// No units and no way to make any.
    NoUnits(PlayerId),
}

impl State {
    /// Places everything and plays up to the first group that needs input.
    pub fn start(setup: Setup) -> Result<(Self, Vec<Event>), StartError> {
        check(&setup)?;
        let mut actors = BTreeMap::new();
        let mut layers = Vec::new();
        let mut place = |id, owner: Option<PlayerId>, kind, tile| {
            let actor = Actor::new(&setup.data, 0, owner, kind, Spot::ground(tile));
            actors.insert(id, actor);
        };
        for (index, seat) in setup.seats.iter().enumerate() {
            let owner = Some(PlayerId(index as u8));
            for &(unit, tile) in &seat.units {
                place(ActorId::StartUnit(tile), owner, Kind::Unit(unit), tile);
                let mut sites = seat.buildings.iter();
                let site = sites.find(|(_, at)| *at == tile).map(|(site, _)| *site);
                let layer = start_layer(&setup.data, &setup.board, unit, tile, site);
                layers.push((ActorId::StartUnit(tile), layer.expect("checked before")));
            }
            let hq = (Building::Hq, seat.hq);
            for (building, tile) in seat.buildings.iter().copied().chain([hq]) {
                let kind = Kind::Building(building);
                place(ActorId::StartBuilding(tile), owner, kind, tile);
            }
        }
        for &(building, tile) in &setup.neutral {
            let kind = Kind::Building(building);
            place(ActorId::StartBuilding(tile), None, kind, tile);
        }
        for (id, layer) in layers {
            actors.entry(id).and_modify(|actor| actor.layer = layer);
        }
        let player = Player {
            eliminated: false,
            surrendered: false,
            ledger: Ledger::new(setup.money),
            board: setup.board.clone(),
            fresh: Vec::new(),
            next_offer: 0,
            refreshed: 0,
            known: BTreeMap::new(),
            groups: 0,
            commands: 0,
            last_playable: 0,
        };
        let mut state = Self {
            mark: Fingerprint::of(&setup),
            now: Now {
                cargo: BTreeMap::new(),
                tick: 0,
                board: setup.board.clone(),
                cleared: BTreeSet::new(),
                numbers: BTreeMap::new(),
                draw: None,
                players: vec![player; setup.seats.len()],
                actors,
                open: None,
                outcome: None,
            },
            setup,
        };
        for player in state.players() {
            if !state.has_units(player) && !state.can_recover(player) {
                return Err(StartError::NoUnits(player));
            }
        }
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
            .map(|(&id, actor)| (id, Known::of(actor, false)))
            .collect();
        self.now.players[player.index()].known = known;
        self.look(player);
        let known = self.now.players[player.index()].known.clone();
        let money = self.setup.money;
        let placed = EventKind::Placed {
            player,
            own,
            known,
            money,
        };
        self.push(events, placed);
    }
}

fn check(setup: &Setup) -> Result<(), StartError> {
    let count = setup.seats.len();
    if !(2..=8).contains(&count) {
        return Err(StartError::SeatCount(count));
    }
    let Setup { data, board, .. } = setup;
    for &tile in board.wells() {
        if !board.terrain(tile).is_some_and(well_fits) {
            return Err(StartError::WellPlace(tile));
        }
    }
    // Who owns the building on each tile.
    let mut sites: BTreeMap<Tile, Option<usize>> = BTreeMap::new();
    let mut place = |owner, building, tile| {
        if !ground_fits(board, building, tile) || sites.insert(tile, owner).is_some() {
            return Err(StartError::BuildingPlace(tile));
        }
        Ok(())
    };
    let more = |&(building, tile): &(Building, Tile)| match building {
        Building::Hq => Err(StartError::ExtraHq(tile)),
        _ => Ok((building, tile)),
    };
    for (index, seat) in setup.seats.iter().enumerate() {
        place(Some(index), Building::Hq, seat.hq)?;
        for site in &seat.buildings {
            let (building, tile) = more(site)?;
            place(Some(index), building, tile)?;
        }
    }
    for site in &setup.neutral {
        let (building, tile) = more(site)?;
        place(None, building, tile)?;
    }
    let mut taken = BTreeSet::new();
    for (index, seat) in setup.seats.iter().enumerate() {
        let mut supply = 0;
        for &(unit, tile) in &seat.units {
            if data.units.get(unit.0).is_none() {
                return Err(StartError::UnknownUnit(unit));
            }
            let values = data.unit_values(unit);
            let over = values.class == MovementClass::Air;
            if layer_on(data, board, values.class, tile).is_none()
                || !over && sites.get(&tile).is_some_and(|&owner| owner != Some(index))
                || !taken.insert(tile)
            {
                return Err(StartError::UnitPlace(tile));
            }
            supply += values.supply;
        }
        let buildings = seat.buildings.iter().map(|&(building, _)| building);
        if supply > capacity(data, buildings) {
            return Err(StartError::Supply(PlayerId(index as u8)));
        }
    }
    Ok(())
}

impl Actor {
    /// Something new that begins its full first delay on this tick.
    pub(crate) fn new(
        data: &Data,
        tick: u32,
        owner: Option<PlayerId>,
        kind: Kind,
        spot: Spot,
    ) -> Self {
        Self {
            owner,
            kind,
            tile: spot.tile,
            layer: spot.layer,
            // HQs cannot be damaged, so their health never matters.
            health: full_health(data, kind).unwrap_or(0),
            due: owner.map(|_| tick + first_delay(data, kind)),
            suspended: None,
            job: None,
            claims: false,
            advanced: false,
            slots: Vec::new(),
            news: false,
            rest: false,
            landed: false,
            detected: BTreeSet::new(),
        }
    }
}

/// Ticks until the first activation, which saves nothing.
pub(crate) fn first_delay(data: &Data, kind: Kind) -> u32 {
    let values = &data.match_values;
    let speed = match kind {
        Kind::Unit(unit) => data.unit_values(unit).speed,
        Kind::Building(_) => values.building_speed,
    };
    rules::numbers::delay(values.base_cooldown, speed, values.unit_discount, 0, 1)
}

impl Passenger {
    /// The unit back on the board.
    pub(crate) fn land(self, tile: Tile, due: u32) -> Actor {
        Actor {
            owner: Some(self.owner),
            kind: Kind::Unit(self.unit),
            tile,
            layer: Layer::Ground,
            health: self.health,
            due: Some(due),
            suspended: None,
            job: None,
            claims: false,
            advanced: false,
            slots: Vec::new(),
            news: false,
            rest: false,
            landed: true,
            detected: BTreeSet::new(),
        }
    }
}
