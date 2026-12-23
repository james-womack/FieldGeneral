//! Small matches drawn as text.
//!
//! `h`, `i` and `t` are player 0's HQ, Infantry and Tank, and capitals are player 1's.
//! `.` is Plains and `d` is Desert. A unit on its own HQ cannot be drawn. `e` is an Engineer, `b`,
//! `y`, `c`, `r` and `s` are a Barracks, Factory, City, Refinery and Radar, and `$` and `%` are a
//! neutral City and Factory. `o` is an Oil Well.
//!
//! Nobody has money and HQs pay none, so HQs have nothing to do. [`rich`] changes that.
#![allow(dead_code)]

use std::collections::BTreeSet;

use rules::{
    actor::Opening,
    board::{Board, Tile},
    command::{ActionNumber, ActorId, Command, GroupOrder, Order, PlayerId, Reason},
    data::{BUILT_IN, Building, Data, Terrain},
};
use sim::{Event, EventKind, MatchCommand, Seat, Setup, State, priority};

pub const A: PlayerId = PlayerId(0);
pub const B: PlayerId = PlayerId(1);

pub const fn tile(x: u8, y: u8) -> Tile {
    Tile::new(x, y)
}

pub const fn unit(x: u8, y: u8) -> ActorId {
    ActorId::StartUnit(tile(x, y))
}

pub const fn hq(x: u8, y: u8) -> ActorId {
    ActorId::StartBuilding(tile(x, y))
}

pub fn setup(rows: &[&str]) -> Setup {
    let mut data = Data::load(&BUILT_IN).unwrap();
    data.buildings[Building::Hq as usize].income = 0;
    let mut terrain = Vec::new();
    let mut hqs = [None; 2];
    let mut units = [vec![], vec![]];
    let mut buildings = [vec![], vec![]];
    let mut neutral = Vec::new();
    let mut wells = BTreeSet::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let at = tile(x as u8, y as u8);
            let player = usize::from(symbol.is_uppercase());
            let ground = if symbol == 'd' {
                Terrain::Desert
            } else {
                Terrain::Plains
            };
            terrain.push(ground);
            match symbol.to_ascii_lowercase() {
                'h' => hqs[player] = Some(at),
                'i' => units[player].push((data.unit_id("infantry").unwrap(), at)),
                't' => units[player].push((data.unit_id("tank").unwrap(), at)),
                'e' => units[player].push((data.unit_id("engineer").unwrap(), at)),
                'b' => buildings[player].push((Building::Barracks, at)),
                'y' => buildings[player].push((Building::Factory, at)),
                'c' => buildings[player].push((Building::City, at)),
                'r' => buildings[player].push((Building::Refinery, at)),
                's' => buildings[player].push((Building::Radar, at)),
                '$' => neutral.push((Building::City, at)),
                '%' => neutral.push((Building::Factory, at)),
                'o' => {
                    wells.insert(at);
                }
                '.' | 'd' => {}
                _ => panic!("unknown symbol {symbol}"),
            }
        }
    }
    let seats = hqs.into_iter().zip(units).zip(buildings);
    let board = Board::new(rows[0].len() as u8, terrain).unwrap();
    Setup {
        board: board.with_wells(wells),
        seats: seats
            .map(|((hq, units), buildings)| Seat {
                hq: hq.expect("both sides need an HQ"),
                buildings,
                units,
            })
            .collect(),
        neutral,
        money: 0,
        tick_limit: None,
        seed: [0; 32],
        data,
    }
}

/// The normal values and this much money for everyone.
pub fn rich(rows: &[&str], money: u32) -> Setup {
    Setup {
        data: Data::load(&BUILT_IN).unwrap(),
        money,
        ..setup(rows)
    }
}

/// The same with other ground under the pieces: `f` is Forest, `^` Mountain, `h` Hill and `u` Urban.
pub fn setup_on(rows: &[&str], ground: &[&str]) -> Setup {
    let symbols = ground.iter().flat_map(|row| row.chars());
    let terrain = symbols.map(|symbol| match symbol {
        'f' => Terrain::Forest,
        '^' => Terrain::Mountain,
        'h' => Terrain::Hill,
        'u' => Terrain::Urban,
        '.' => Terrain::Plains,
        _ => panic!("unknown ground {symbol}"),
    });
    Setup {
        board: Board::new(rows[0].len() as u8, terrain.collect()).unwrap(),
        ..setup(rows)
    }
}

/// Finds a match seed that puts these actors first and in this order on tick 12, where everything
/// first acts.
pub fn seed_for(setup: &Setup, order: &[ActorId]) -> [u8; 32] {
    let mut others = Vec::new();
    for seat in &setup.seats {
        others.push(ActorId::StartBuilding(seat.hq));
        let more = seat.buildings.iter();
        others.extend(more.map(|&(_, tile)| ActorId::StartBuilding(tile)));
        others.extend(seat.units.iter().map(|&(_, tile)| ActorId::StartUnit(tile)));
    }
    others.retain(|id| !order.contains(id));
    (0u64..)
        .map(|number| {
            let mut seed = [0; 32];
            seed[..8].copy_from_slice(&number.to_le_bytes());
            seed
        })
        .find(|seed| {
            let place = |&id: &ActorId| priority(seed, 12, id);
            let last = order.last().map(place);
            order.is_sorted_by_key(place) && others.iter().all(|id| Some(place(id)) > last)
        })
        .unwrap()
}

pub struct Game {
    pub state: State,
    pub events: Vec<Event>,
}

impl Game {
    pub fn new(setup: Setup) -> Self {
        let (state, events) = State::start(setup).unwrap();
        Self { state, events }
    }

    /// Starts with these actors first and in this order, see [`seed_for`].
    pub fn ordered(rows: &[&str], order: &[ActorId]) -> Self {
        Self::first(setup(rows), order)
    }

    /// The same with other ground, see [`setup_on`].
    pub fn on(rows: &[&str], ground: &[&str], order: &[ActorId]) -> Self {
        Self::first(setup_on(rows, ground), order)
    }

    pub fn first(start: Setup, order: &[ActorId]) -> Self {
        let seed = seed_for(&start, order);
        Self::new(Setup { seed, ..start })
    }

    pub fn send(&mut self, command: &MatchCommand) -> Result<Vec<Event>, Reason> {
        let before = self.state.fingerprint();
        match self.state.apply(command) {
            Ok(events) => {
                self.events.extend(events.iter().cloned());
                Ok(events)
            }
            Err(reason) => {
                assert_eq!(
                    before,
                    self.state.fingerprint(),
                    "a rejection changes nothing"
                );
                Err(reason)
            }
        }
    }

    pub fn command(&self, player: PlayerId, order: Order<ActorId>) -> MatchCommand {
        let number = self.state.next_command(player);
        MatchCommand::Player(Command {
            player,
            number,
            order,
        })
    }

    pub fn turn(&self) -> PlayerId {
        self.state.open_group().expect("a group is open").0
    }

    pub fn try_order(&mut self, order: GroupOrder<ActorId>) -> Result<Vec<Event>, Reason> {
        let (player, group) = self.state.open_group().expect("a group is open");
        self.send(&self.command(player, Order::InGroup { group, order }))
    }

    pub fn try_move(&mut self, actor: ActorId, route: &[Tile]) -> Result<Vec<Event>, Reason> {
        let route = route.to_vec();
        self.try_order(GroupOrder::Move { actor, route })
    }

    /// Moves along one row, tile by tile.
    #[track_caller]
    pub fn slide(&mut self, actor: ActorId, to: u8) -> Vec<Event> {
        let Tile { x, y } = self.at(actor);
        let route: Vec<Tile> = if to > x {
            (x + 1..=to).map(|x| tile(x, y)).collect()
        } else {
            (to..x).rev().map(|x| tile(x, y)).collect()
        };
        self.try_move(actor, &route).unwrap()
    }

    pub fn try_attack(&mut self, actor: ActorId, target: ActorId) -> Result<Vec<Event>, Reason> {
        self.try_order(GroupOrder::Attack {
            actor,
            weapon: 0,
            target,
        })
    }

    pub fn try_undo(&mut self, action: u32) -> Result<Vec<Event>, Reason> {
        let action = ActionNumber(action);
        self.try_order(GroupOrder::Undo { action })
    }

    #[track_caller]
    pub fn end(&mut self) -> Vec<Event> {
        self.try_order(GroupOrder::End).unwrap()
    }

    #[track_caller]
    pub fn rest(&mut self, actor: ActorId, on: bool) -> Vec<Event> {
        let owner = self.state.actor(actor).unwrap().owner.unwrap();
        self.send(&self.command(owner, Order::Rest { actor, on }))
            .unwrap()
    }

    pub fn at(&self, actor: ActorId) -> Tile {
        self.state.actor(actor).unwrap().tile
    }

    pub fn due(&self, actor: ActorId) -> u32 {
        self.state.actor(actor).unwrap().due.unwrap()
    }

    pub fn rests(&self, actor: ActorId) -> bool {
        self.state.actor(actor).unwrap().rest
    }

    pub fn members(&self) -> Vec<ActorId> {
        self.state.members().map(|(id, _)| id).collect()
    }

    /// Every group so far: tick, player, whether it was playable, and members in order.
    pub fn groups(&self) -> Vec<(u32, PlayerId, bool, Vec<ActorId>)> {
        let events = self.events.iter();
        events
            .filter_map(|event| match &event.kind {
                EventKind::Opened {
                    player,
                    playable,
                    members,
                    ..
                } => {
                    let members = members.iter().map(|(id, _)| *id).collect();
                    Some((event.tick, *player, *playable, members))
                }
                _ => None,
            })
            .collect()
    }

    /// How a member started its latest group.
    pub fn opening(&self, actor: ActorId) -> Opening {
        let mut events = self.events.iter().rev();
        events
            .find_map(|event| match &event.kind {
                EventKind::Opened { members, .. } => members
                    .iter()
                    .find(|(id, _)| *id == actor)
                    .map(|(_, opening)| *opening),
                _ => None,
            })
            .unwrap()
    }

    /// Ends groups until it is this player's turn.
    #[track_caller]
    pub fn until(&mut self, player: PlayerId) {
        while self.turn() != player {
            self.end();
        }
    }
}
