//! Whole random matches, their record and replaying it.

use std::collections::{BTreeMap, BTreeSet};

use filter::Viewer;
use rules::{
    actor::{Kind, Placed},
    board::{Board, Layer, Spot, Tile},
    command::{ActorId, Command, GroupOrder, Handle, Order, PlayerId, Reason},
    data::{BUILT_IN, Building, Data, MovementClass, Terrain, UnitId},
};
use sim::{Event, EventKind, Fingerprint, MatchCommand, Players, Seat, Setup, State};
use view::preview::{self, AttackPreview, MovePreview, visible_tiles};

use crate::{
    choose::choose,
    land::{random_start, setup as setup_of},
    random::Random,
};

/// A match with everyone's screen.
pub struct Table {
    pub state: State,
    pub viewers: Vec<Viewer>,
    /// Everything each player was shown, as text.
    pub logs: Vec<String>,
    pub commands: Vec<MatchCommand>,
}

impl Table {
    pub fn new(setup: Setup) -> Self {
        let (state, events) = State::start(setup).expect("a legal start");
        let viewers: Vec<_> = state.players().map(Viewer::new).collect();
        let mut table = Self {
            logs: vec![String::new(); viewers.len()],
            state,
            viewers,
            commands: Vec::new(),
        };
        table.show(&events);
        table
    }

    pub fn apply(&mut self, command: &MatchCommand) -> Result<Vec<Event>, Reason> {
        let events = self.state.apply(command)?;
        self.commands.push(command.clone());
        self.show(&events);
        Ok(events)
    }

    fn show(&mut self, events: &[Event]) {
        for (viewer, log) in self.viewers.iter_mut().zip(&mut self.logs) {
            for shown in viewer.release(events) {
                log.push_str(&format!("{shown:?}\n"));
            }
        }
    }

    pub fn view(&self, player: PlayerId) -> view::View {
        self.viewers[player.index()].view(&self.state)
    }
}

/// All that is needed to play a match again, and what to compare.
pub struct Record {
    pub setup: Setup,
    pub commands: Vec<MatchCommand>,
    /// The state at the start and after every command.
    pub marks: Vec<Fingerprint>,
    pub logs: Vec<String>,
    pub end: State,
    /// Accepted undos, each compared with playing the group without that action.
    pub undos: usize,
    /// Buildings that changed hands.
    pub captures: usize,
    /// How often each part of the economy happened, by name.
    pub economy: BTreeMap<&'static str, usize>,
}

/// Buildings that need no water.
const LAND_SITES: [Building; 6] = [
    Building::Barracks,
    Building::Factory,
    Building::Airfield,
    Building::City,
    Building::Refinery,
    Building::Radar,
];

/// From nothing to more than a player can spend.
fn money(random: &mut Random) -> u32 {
    [0, 400, 800, 1600, 5000][random.below(5)]
}

/// Half the time a random map for two, otherwise two to four players on a smaller board. Both have
/// every kind of land.
pub fn random_setup(random: &mut Random) -> Setup {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    if random.percent(50) {
        let start = random_start(random, &data);
        let money = money(random);
        let limit = Some(300 + random.below(181) as u32);
        return setup_of(start, data, money, limit, random.seed());
    }
    let (width, height) = (8 + random.below(9) as u8, 8 + random.below(9) as u8);
    // Half the tiles are open.
    let mut terrain: Vec<Terrain> = (0..usize::from(width) * usize::from(height))
        .map(|_| match random.percent(50) {
            true => Terrain::Plains,
            false => Terrain::ALL[random.below(Terrain::ALL.len())],
        })
        .collect();
    let mut taken = BTreeSet::new();
    let mut place = |random: &mut Random| loop {
        let x = random.below(width.into()) as u8;
        let tile = Tile::new(x, random.below(height.into()) as u8);
        if taken.insert(tile) {
            return tile;
        }
    };
    let mut seats: Vec<Seat> = (0..2 + random.below(3))
        .map(|_| {
            let index = |tile: Tile| usize::from(tile.y) * usize::from(width) + usize::from(tile.x);
            let hq = place(random);
            terrain[index(hq)] = Terrain::Plains;
            let mut buildings = Vec::new();
            for _ in 0..random.below(4) {
                let tile = place(random);
                terrain[index(tile)] = Terrain::Plains;
                buildings.push((*random.pick(&LAND_SITES).expect("some"), tile));
            }
            let mut units = Vec::new();
            let mut left = data.match_values.base_supply;
            for _ in 0..1 + random.below(5) {
                let tile = place(random);
                let kind = UnitId(random.below(data.units.len()));
                let ground = &mut terrain[index(tile)];
                *ground = match (data.unit_values(kind).class, *ground) {
                    (MovementClass::Sea, _) => Terrain::Water,
                    (MovementClass::Air, land) => land,
                    // Vehicles cannot stand on mountains.
                    (_, Terrain::Mountain | Terrain::Water) => Terrain::Hill,
                    (_, land) => land,
                };
                // The first supply must carry them all.
                let supply = data.unit_values(kind).supply;
                if supply <= left {
                    left -= supply;
                    units.push((kind, tile));
                }
            }
            Seat {
                hq,
                buildings,
                units,
            }
        })
        .collect();
    let index = |tile: Tile| usize::from(tile.y) * usize::from(width) + usize::from(tile.x);
    let mut neutral = Vec::new();
    let mut wells = BTreeSet::new();
    for _ in 0..random.below(3) {
        let tile = place(random);
        terrain[index(tile)] = Terrain::Plains;
        neutral.push((*random.pick(&LAND_SITES).expect("some"), tile));
        let tile = place(random);
        terrain[index(tile)] = Terrain::Desert;
        wells.insert(tile);
    }
    let board = Board::new(width, terrain).expect("whole rows");
    let coast = |tile: &Tile| board.is_coast(*tile);
    for site in seats
        .iter_mut()
        .flat_map(|seat: &mut Seat| &mut seat.buildings)
    {
        if coast(&site.1) {
            site.0 = Building::NavalYard;
        }
    }
    Setup {
        board: board.with_wells(wells),
        seats,
        neutral,
        money: money(random),
        tick_limit: Some(300 + random.below(181) as u32),
        seed: random.seed(),
        data,
    }
}

/// Plays one match with random orders that look legal to each player. Fails if one is refused, a
/// repeated one is accepted, or the state stops making sense.
pub fn play(seed: u64) -> Result<Record, String> {
    let mut random = Random::new(seed);
    let setup = random_setup(&mut random);
    let data = setup.data.clone();
    let mut table = Table::new(setup.clone());
    let mut commands: Vec<MatchCommand> = Vec::new();
    let mut marks = vec![table.state.fingerprint()];
    let (mut undos, mut captures) = (0, 0);
    let mut economy = BTreeMap::new();
    // The state when the group opened and the commands standing since, to check undo.
    let mut opened = (table.state.clone(), Vec::new());
    check(&table)?;

    while let Some((player, group)) = table.state.open_group() {
        let command = if random.percent(5) {
            // Rest can be set at any time, by anyone.
            let everyone: Vec<PlayerId> = table.state.players().collect();
            let player = *random.pick(&everyone).expect("there are players");
            let view = table.view(player);
            let Some(own) = random.pick(&view.own) else {
                continue;
            };
            let on = !own.rest;
            let order = Order::Rest {
                actor: own.actor,
                on,
            };
            by(&table, player, view.next_command, order)
        } else if random.percent(1)
            && let Some((player, order)) = vote(&mut random, &table)
        {
            by(&table, player, table.view(player).next_command, order)
        } else if random.percent(3) {
            MatchCommand::GroupClosed { player, group }
        } else {
            let view = table.view(player);
            let order = choose(&mut random, &data, &view);
            let order = Order::InGroup { group, order };
            by(&table, player, view.next_command, order)
        };

        let expected = preview(&table, &command);
        let events = table
            .apply(&command)
            .map_err(|reason| format!("{command:?} looked legal but got {reason:?}"))?;
        let captured = |event: &&Event| matches!(event.kind, EventKind::Captured { .. });
        captures += events.iter().filter(captured).count();
        for name in events.iter().filter_map(economic) {
            *economy.entry(name).or_default() += 1;
        }
        expected.map_or(Ok(()), |expected| kept(&table, &events, &expected))?;
        commands.push(command.clone());
        marks.push(table.state.fingerprint());
        check(&table)?;
        if table.state.apply(&command).is_ok() {
            return Err(format!("{command:?} was accepted twice"));
        }
        if table.state.fingerprint() != marks[marks.len() - 1] {
            return Err("a refused command changed the state".into());
        }

        if table.state.open_group() != Some((player, group)) {
            opened = (table.state.clone(), Vec::new());
        } else if let Some(EventKind::Undone { action, .. }) =
            events.first().map(|event| &event.kind)
        {
            opened.1.retain(|(number, _)| *number != Some(*action));
            same_without(&opened, &table.state)?;
            undos += 1;
        } else {
            let number = events.first().and_then(|event| match &event.kind {
                EventKind::Moved(moved) => Some(moved.action),
                EventKind::Attacked(shot) => Some(shot.action),
                EventKind::Bombarded(fired) => Some(fired.action),
                EventKind::Repaired(repaired) => Some(repaired.action),
                EventKind::Boarded(boarded) => Some(boarded.action),
                EventKind::Unloaded(unloaded) => Some(unloaded.action),
                EventKind::WorkOrdered { action, .. }
                | EventKind::ClaimOrdered { action, .. }
                | EventKind::Scanned { action, .. } => Some(*action),
                _ => None,
            });
            opened.1.push((number, command));
        }
    }
    Ok(Record {
        setup,
        commands,
        marks,
        logs: table.logs,
        end: table.state,
        undos,
        captures,
        economy,
    })
}

fn economic(event: &Event) -> Option<&'static str> {
    Some(match &event.kind {
        EventKind::Bombarded(_) => "blasts",
        EventKind::Built { .. } => "built",
        EventKind::Cleared { .. } => "cleared",
        EventKind::Demolished { .. } => "demolished",
        EventKind::WorkLost { .. } => "jobs lost",
        EventKind::Claimed { .. } => "claims",
        EventKind::Repaired(_) => "repairs",
        EventKind::Boarded(_) => "boarded",
        EventKind::Unloaded(unloaded) => match unloaded.contact {
            None => "unloaded",
            Some(_) => "blocked landings",
        },
        EventKind::CargoLost { .. } => "cargo lost",
        EventKind::Ordered { .. } => "orders",
        EventKind::Canceled { .. } => "cancels",
        EventKind::OrdersLost { .. } => "orders lost",
        EventKind::Deployed { .. } => "deployed",
        EventKind::Upgraded { .. } => "upgrades",
        EventKind::Scanned { heard, .. } if *heard != Players::default() => "sonar contacts",
        EventKind::Scanned { .. } => "scans",
        EventKind::Moved(moved) => match (moved.from.layer, moved.stop.layer) {
            (Layer::Air, Layer::Ground) => "landings",
            (Layer::Air, Layer::Aboard) => "carrier landings",
            (Layer::Aboard, Layer::Air) => "launches",
            (Layer::Surface, Layer::Submerged) => "dives",
            (Layer::Surface, Layer::Ground) => "beachings",
            (Layer::Submerged, Layer::Submerged) => "submerged moves",
            (Layer::Air, Layer::Air) => "flights",
            _ => return None,
        },
        EventKind::DrawOffered { .. } => "draw offers",
        EventKind::Surrendered { .. } => "surrenders",
        _ => return None,
    })
}

/// Draws and, rarely, giving up. Anyone can do these at any time.
fn vote(random: &mut Random, table: &Table) -> Option<(PlayerId, Order<Handle>)> {
    let everyone = table.state.players();
    let playing: Vec<PlayerId> = everyone
        .filter(|&it| !table.state.is_eliminated(it))
        .collect();
    let player = *random.pick(&playing)?;
    let draw = table.view(player).draw;
    if random.percent(2) {
        return Some((player, Order::Surrender));
    }
    match draw.open {
        Some(_) => {
            let agree = random.percent(10);
            Some((player, Order::AnswerDraw { agree }))
        }
        None => draw.may_offer.then_some((player, Order::OfferDraw)),
    }
}

/// What the player was promised.
#[derive(Debug)]
enum Expected {
    /// Land that someone cleared out of sight can only make the move cheaper.
    Move(ActorId, MovePreview, bool),
    Attack(AttackPreview),
    /// Every hit in sight with its damage and the health it leaves.
    Blast(PlayerId, Vec<(Spot, bool, u32, u32)>),
}

fn preview(table: &Table, command: &MatchCommand) -> Option<Expected> {
    let MatchCommand::Player(command) = command else {
        return None;
    };
    let Order::InGroup { order, .. } = &command.order else {
        return None;
    };
    let (data, view) = (table.state.data(), table.view(command.player));
    let known = |id: ActorId| {
        let viewer = &table.viewers[command.player.index()];
        let same = |handle| {
            let order = Order::Rest {
                actor: handle,
                on: true,
            };
            let command = Command {
                player: command.player,
                number: 0,
                order,
            };
            let order = viewer.resolve(&command).map(|command| command.order);
            order
                == Some(Order::Rest {
                    actor: id,
                    on: true,
                })
        };
        let own = view.own.iter().map(|own| own.actor);
        let mut all = own.chain(view.others.iter().map(|other| other.actor));
        all.find(|&handle| same(handle))
            .expect("the order named it")
    };
    match order {
        GroupOrder::Move { actor, route } => {
            let handle = known(*actor);
            let own = view.own.iter().find(|own| own.actor == handle)?;
            let found = preview::route(data, &view, own, route);
            let mut land = route.iter();
            let changed =
                land.any(|&tile| view.board.terrain(tile) != table.state.board().terrain(tile));
            let found = found.expect("the order is legal");
            Some(Expected::Move(*actor, found, changed))
        }
        GroupOrder::Attack {
            actor,
            weapon,
            target,
        } => {
            let (own, target) = (known(*actor), known(*target));
            let own = view.own.iter().find(|it| it.actor == own)?;
            let target = view.others.iter().find(|it| it.actor == target)?;
            let found = preview::attack(data, &view, own, target).expect("the order is legal");
            found
                .into_iter()
                .find(|it| it.weapon == *weapon)
                .map(Expected::Attack)
        }
        GroupOrder::Bombard { actor, weapon, at } => {
            let handle = known(*actor);
            let own = view.own.iter().find(|own| own.actor == handle)?;
            let hits = preview::blast(data, &view, own, *weapon, *at).into_iter();
            let place = |handle| {
                let mut own = view.own.iter();
                let mut others = view.others.iter();
                let own = own.find(|it| it.actor == handle);
                let own = own.map(|it| (it.placed().spot, it.kind.is_unit()));
                own.or_else(|| {
                    let other = others.find(|it| it.actor == handle)?;
                    Some((other.placed().spot, other.kind.is_unit()))
                })
                .expect("it is in sight")
            };
            let hits = hits.map(|hit| {
                let (spot, is_unit) = place(hit.target);
                (spot, is_unit, hit.damage, hit.after)
            });
            let mut hits: Vec<_> = hits.collect();
            hits.sort_unstable();
            Some(Expected::Blast(command.player, hits))
        }
        _ => None,
    }
}

/// Previews are exact unless something hidden got in the way.
fn kept(table: &Table, events: &[Event], expected: &Expected) -> Result<(), String> {
    let right = events.iter().all(|event| match (&event.kind, expected) {
        (EventKind::Moved(moved), Expected::Move(id, expected, changed))
            if moved.contact.is_none() =>
        {
            let steps: Vec<Tile> = moved.steps.iter().map(|step| step.spot.tile).collect();
            let member = table.state.members().find(|(member, _)| member == id);
            let Kind::Unit(unit) = moved.kind else {
                return false;
            };
            let movement = table.state.data().unit_values(unit).movement.quarters();
            steps == expected.route
                && member.is_some_and(|(_, member)| {
                    let points = movement - member.used.quarters();
                    let promised = expected.points_left.quarters();
                    member.ap == expected.ap_left
                        && (points == promised || *changed && points > promised)
                })
        }
        (EventKind::Attacked(shot), Expected::Attack(expected)) => {
            (shot.damage, shot.health_left) == (expected.damage, expected.after)
        }
        (EventKind::Bombarded(fired), Expected::Blast(player, expected)) => {
            let seen = fired.hits.iter().filter(|hit| hit.seen.has(*player));
            let hits = seen.map(|hit| (hit.at, hit.kind.is_unit(), hit.damage, hit.health_left));
            let mut hits: Vec<_> = hits.collect();
            hits.sort_unstable();
            hits == *expected
        }
        _ => true,
    });
    match right {
        true => Ok(()),
        false => Err(format!("a preview was wrong: {expected:?} but {events:?}")),
    }
}

fn by(table: &Table, player: PlayerId, number: u32, order: Order<Handle>) -> MatchCommand {
    let command = Command {
        player,
        number,
        order,
    };
    let viewer = &table.viewers[player.index()];
    MatchCommand::Player(viewer.resolve(&command).expect("handles from this view"))
}

type Standing = (Option<rules::command::ActionNumber>, MatchCommand);

/// Undo equals playing the group again without that action, except for what its player remembers.
fn same_without((start, commands): &(State, Vec<Standing>), now: &State) -> Result<(), String> {
    let mut again = start.clone();
    for (_, command) in commands {
        let mut command = command.clone();
        if let MatchCommand::Player(command) = &mut command {
            command.number = again.next_command(command.player);
        }
        again
            .apply(&command)
            .map_err(|reason| format!("without the undone action {command:?} got {reason:?}"))?;
    }
    let (player, _) = now.open_group().expect("undo keeps the group open");
    let facts = |state: &State| {
        let others: Vec<_> = state
            .players()
            .filter(|&other| other != player)
            .map(|other| state.known(other).clone())
            .collect();
        // Action numbers differ, since undone ones are not used again.
        let locks: Vec<_> = state
            .undo_list()
            .into_iter()
            .map(|(_, actor, blocked)| match blocked {
                Some(Reason::NeededBy(_)) => (actor, "needed".to_owned()),
                other => (actor, format!("{other:?}")),
            })
            .collect();
        let members: Vec<_> = state.members().collect();
        let money = state.ledger(player).money;
        format!(
            "{:#?}\n{money}\n{members:#?}\n{locks:#?}\n{others:#?}",
            state.actors()
        )
    };
    match facts(&again) == facts(now) {
        true => Ok(()),
        false => Err("undo differs from playing without the action".into()),
    }
}

/// Facts that hold after every command.
fn check(table: &Table) -> Result<(), String> {
    let state = &table.state;
    let fail = |what: &str| Err(format!("tick {}: {what}", state.tick()));
    let mut taken = BTreeSet::new();
    for (id, actor) in state.actors() {
        if state.board().terrain(actor.tile).is_none() {
            return fail("an actor left the board");
        }
        if let Kind::Unit(unit) = actor.kind {
            let full = state.data().unit_values(unit).health;
            let named = matches!(id, ActorId::StartUnit(_) | ActorId::Trained { .. });
            if !(1..=full).contains(&actor.health) || !named {
                return fail("a unit has impossible health");
            }
            if actor.layer == Layer::Aboard {
                let deck = state.actors().iter().find(|(_, ship)| {
                    ship.owner == actor.owner
                        && ship.spot() == Spot::new(actor.tile, Layer::Surface)
                });
                let ship = deck.and_then(|(_, ship)| ship.kind.unit());
                let room = ship.map_or(0, |ship| state.data().unit_values(ship).hangar());
                let aboard = state.actors().values();
                let aboard = aboard.filter(|it| it.spot() == actor.spot()).count();
                if aboard > room as usize {
                    return fail("an aircraft is aboard nothing");
                }
            } else if !taken.insert(actor.spot()) {
                return fail("two units share a spot");
            }
            let class = state.data().unit_values(unit).class;
            let land = state.board().terrain(actor.tile);
            let fits = match actor.layer {
                Layer::Air | Layer::Aboard => class == MovementClass::Air,
                Layer::Surface | Layer::Submerged => {
                    class == MovementClass::Sea && land == Some(Terrain::Water)
                }
                Layer::Ground if class == MovementClass::Sea => land == Some(Terrain::Beach),
                Layer::Ground => land != Some(Terrain::Water),
            };
            if !fits {
                return fail("a unit is where it cannot be");
            }
        }
        match (actor.owner, actor.due) {
            (Some(owner), Some(due)) if due >= state.tick() => {
                if state.is_eliminated(owner) {
                    return fail("an eliminated player owns something");
                }
            }
            (None, None) => {}
            (Some(_), None) if !actor.works() && actor.kind.is_building() => {}
            _ => return fail("an actor missed its activation"),
        }
    }
    // Before the first order everything stands where the last group left it.
    if state.undo_list().is_empty() {
        for building in state
            .actors()
            .values()
            .filter(|actor| actor.kind.is_building())
        {
            let occupied = building.owner.is_some()
                && state.actors().values().any(|actor| {
                    let unit = actor.kind.unit();
                    let class = unit.map(|unit| state.data().unit_values(unit).class);
                    actor.tile == building.tile
                        && class.is_some_and(|class| class.is_land())
                        && actor.owner != building.owner
                });
            if state.open_group().is_some() && occupied == building.works() {
                return fail("a building is wrongly suspended");
            }
        }
    }
    for (craft, aboard) in state.cargo() {
        let owner = state.actor(craft).and_then(|craft| craft.owner);
        if aboard.is_empty() || aboard.iter().any(|it| Some(it.owner) != owner) {
            return fail("someone is aboard a craft that is not there");
        }
        if aboard.iter().any(|it| state.actor(it.id).is_some()) {
            return fail("a unit is aboard and on the board");
        }
    }
    let mut sites = BTreeSet::new();
    for building in state.actors().values().filter(|it| it.kind.is_building()) {
        if !sites.insert(building.tile) || state.board().has_well(building.tile) {
            return fail("a building shares its tile");
        }
        let full = state.data().match_values.building_health;
        let hq = building.kind == Kind::Building(Building::Hq);
        if !hq && !(1..=full).contains(&building.health) {
            return fail("a building has impossible health");
        }
    }
    for player in state.players() {
        if !state.ledger(player).adds_up() {
            return fail("money came from nowhere");
        }
        let view = table.view(player);
        if let Some((open, _)) = state.open_group()
            && open == player
        {
            let shown = preview::supply(state.data(), &view);
            // In control the view shows the truth.
            if (shown.living, shown.reserved) != state.supply_used(player)
                || shown.limit != state.supply_limit(player)
                || view.money != state.ledger(player).money
            {
                return fail("a view shows wrong supply or money");
            }
        }
        let seen = visible_tiles(state.data(), &view);
        for (tile, terrain) in state.known_board(player).tiles() {
            // Trees in sight may hide someone, so there a view shows more than the player finds.
            let hides = state.data().terrain(terrain).conceals;
            // Any foot unit or ship there would be found.
            let kind = Kind::Unit(UnitId(0));
            let layer = match terrain {
                Terrain::Water => Layer::Surface,
                _ => Layer::Ground,
            };
            let spot = Spot::new(tile, layer);
            let finds = state.sees(player, Placed { kind, spot });
            if seen.contains(&tile) != finds && !(hides && !finds) {
                return fail("a view shows the wrong tiles as seen");
            }
        }
        for (id, known) in state.known(player) {
            let own = state
                .actor(*id)
                .is_some_and(|actor| actor.owner == Some(player));
            if own || known.visible != state.sees(player, known.placed()) {
                return fail("a player knows something wrong");
            }
        }
    }
    if state.open_group().is_some() == state.outcome().is_some() {
        return fail("a match is neither open nor over");
    }
    Ok(())
}

/// Plays a record again and compares the state after every command and every player's log.
pub fn replay(record: &Record) -> Result<(), String> {
    let mut table = Table::new(record.setup.clone());
    let mut marks = record.marks.iter();
    if marks.next() != Some(&table.state.fingerprint()) {
        return Err("the start differs".into());
    }
    for (index, command) in record.commands.iter().enumerate() {
        table
            .apply(command)
            .map_err(|reason| format!("command {index} got {reason:?}"))?;
        if marks.next() != Some(&table.state.fingerprint()) {
            return Err(format!("the state differs after command {index}"));
        }
    }
    match table.logs == record.logs {
        true => Ok(()),
        false => Err("a player's log differs".into()),
    }
}

/// How many players' groups a record ended through **End**, for a rough picture of its length.
pub fn turns(record: &Record) -> usize {
    let end = |command: &&MatchCommand| match command {
        MatchCommand::GroupClosed { .. } => true,
        MatchCommand::Player(command) => matches!(
            command.order,
            Order::InGroup {
                order: GroupOrder::End,
                ..
            }
        ),
    };
    record.commands.iter().filter(end).count()
}
