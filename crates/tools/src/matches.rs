//! Whole random matches, their record and replaying it.

use std::collections::BTreeSet;

use filter::Viewer;
use rules::{
    actor::Kind,
    board::{Board, Tile},
    command::{ActorId, Command, GroupOrder, Order, PlayerId, Reason},
    data::{BUILT_IN, Data, Terrain},
};
use sim::{Event, EventKind, Fingerprint, MatchCommand, Seat, Setup, State};
use view::preview::{self, AttackPreview, MovePreview, visible_tiles};

use crate::{choose::choose, land::random_start, random::Random};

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
}

/// Half the time a random map for two, otherwise two to four players on a smaller board. Both have
/// every kind of land.
pub fn random_setup(random: &mut Random) -> Setup {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    if random.percent(50) {
        let maps::Start { board, seats } = random_start(random, &data);
        let seats = seats.into_iter().map(|(hq, units)| Seat { hq, units });
        return Setup {
            board,
            seats: seats.collect(),
            tick_limit: Some(300 + random.below(181) as u32),
            seed: random.seed(),
            data,
        };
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
    let kinds = ["infantry", "tank"].map(|id| data.unit_id(id).expect("in the data files"));
    let seats = (0..2 + random.below(3))
        .map(|_| {
            let index = |tile: Tile| usize::from(tile.y) * usize::from(width) + usize::from(tile.x);
            let hq = place(random);
            terrain[index(hq)] = Terrain::Plains;
            let mut units = Vec::new();
            for _ in 0..1 + random.below(5) {
                let tile = place(random);
                // Tanks cannot stand on mountains.
                if terrain[index(tile)] == Terrain::Mountain {
                    terrain[index(tile)] = Terrain::Hill;
                }
                units.push((kinds[random.below(2)], tile));
            }
            Seat { hq, units }
        })
        .collect();
    Setup {
        board: Board::new(width, terrain).expect("whole rows"),
        seats,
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
                EventKind::CaptureOrdered { action, .. } => Some(*action),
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
    })
}

/// What the player was promised.
enum Expected {
    Move(ActorId, MovePreview),
    Attack(AttackPreview),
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
            Some(Expected::Move(*actor, found.expect("the order is legal")))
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
        _ => None,
    }
}

/// Previews are exact unless something hidden got in the way.
fn kept(table: &Table, events: &[Event], expected: &Expected) -> Result<(), String> {
    let right = events.iter().all(|event| match (&event.kind, expected) {
        (EventKind::Moved(moved), Expected::Move(id, expected)) if moved.contact.is_none() => {
            let steps: Vec<Tile> = moved.steps.iter().map(|step| step.tile).collect();
            let member = table.state.members().find(|(member, _)| member == id);
            let Kind::Unit(unit) = moved.kind else {
                return false;
            };
            let movement = table.state.data().unit_values(unit).movement.quarters();
            steps == expected.route
                && member.is_some_and(|(_, member)| {
                    member.ap == expected.ap_left
                        && movement - member.used.quarters() == expected.points_left.quarters()
                })
        }
        (EventKind::Attacked(shot), Expected::Attack(expected)) => {
            (shot.damage, shot.health_left) == (expected.damage, expected.after)
        }
        _ => true,
    });
    match right {
        true => Ok(()),
        false => Err("a preview was wrong".into()),
    }
}

fn by(
    table: &Table,
    player: PlayerId,
    number: u32,
    order: Order<rules::command::Handle>,
) -> MatchCommand {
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
        format!(
            "{:#?}\n{members:#?}\n{locks:#?}\n{others:#?}",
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
            if !(1..=full).contains(&actor.health) || !matches!(id, ActorId::StartUnit(_)) {
                return fail("a unit has impossible health");
            }
            if !taken.insert(actor.tile) {
                return fail("two units share a tile");
            }
        }
        match (actor.owner, actor.due) {
            (Some(owner), Some(due)) if due >= state.tick() => {
                if state.is_eliminated(owner) {
                    return fail("an eliminated player owns something");
                }
            }
            (None, None) => {}
            (Some(_), None) if !actor.works() && actor.kind == Kind::Hq => {}
            _ => return fail("an actor missed its activation"),
        }
    }
    // Before the first order everything stands where the last group left it.
    if state.undo_list().is_empty() {
        for building in state
            .actors()
            .values()
            .filter(|actor| actor.kind == Kind::Hq)
        {
            let occupied = building.owner.is_some()
                && state.actors().values().any(|actor| {
                    actor.tile == building.tile
                        && actor.kind != Kind::Hq
                        && actor.owner != building.owner
                });
            if state.open_group().is_some() && occupied == building.works() {
                return fail("a building is wrongly suspended");
            }
        }
    }
    for player in state.players() {
        let seen = visible_tiles(state.data(), &table.view(player));
        for (tile, terrain) in state.board().tiles() {
            // Trees in sight may hide someone, so there a view shows more than the player finds.
            let hides = state.data().terrain(terrain).conceals;
            let finds = state.sees(player, tile);
            if seen.contains(&tile) != finds && !(hides && !finds) {
                return fail("a view shows the wrong tiles as seen");
            }
        }
        for (id, known) in state.known(player) {
            let own = state
                .actor(*id)
                .is_some_and(|actor| actor.owner == Some(player));
            if own || known.visible != state.sees(player, known.tile) {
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
