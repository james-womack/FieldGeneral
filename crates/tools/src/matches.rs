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

use crate::{choose::choose, random::Random};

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

/// Two to four players with a few units on a small open map.
pub fn random_setup(random: &mut Random) -> Setup {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    let (width, height) = (8 + random.below(9) as u8, 8 + random.below(9) as u8);
    let ground = [
        Terrain::Plains,
        Terrain::Plains,
        Terrain::Road,
        Terrain::Desert,
        Terrain::Beach,
    ];
    let mut terrain: Vec<Terrain> = (0..usize::from(width) * usize::from(height))
        .map(|_| ground[random.below(ground.len())])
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
            let hq = place(random);
            let index = usize::from(hq.y) * usize::from(width) + usize::from(hq.x);
            terrain[index] = Terrain::Plains;
            let units = (0..1 + random.below(5))
                .map(|_| (kinds[random.below(2)], place(random)))
                .collect();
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
    check(&table.state)?;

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

        let events = table
            .apply(&command)
            .map_err(|reason| format!("{command:?} looked legal but got {reason:?}"))?;
        let captured = |event: &&Event| matches!(event.kind, EventKind::Captured { .. });
        captures += events.iter().filter(captured).count();
        commands.push(command.clone());
        marks.push(table.state.fingerprint());
        check(&table.state)?;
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
fn check(state: &State) -> Result<(), String> {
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
