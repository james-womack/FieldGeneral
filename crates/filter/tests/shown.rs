//! What each player is shown, and the hidden twin tests (12.1, 13.16, 13.17).
#[path = "../../sim/tests/game/mod.rs"]
mod game;

use filter::Viewer;
use game::*;
use rules::{
    actor::Opening,
    board::Tile,
    command::{ActorId, Command, GroupOrder, Handle, Job, Order, PlayerId},
};
use view::{Shown, ShownEvent, View};

/// A match with both players' screens.
struct Table {
    game: Game,
    viewers: [Viewer; 2],
    read: usize,
    logs: [Vec<Shown>; 2],
}

impl Table {
    fn new(game: Game) -> Self {
        let mut table = Self {
            game,
            viewers: [Viewer::new(A), Viewer::new(B)],
            read: 0,
            logs: [vec![], vec![]],
        };
        table.release();
        table
    }

    /// Shows both players the new events and returns them.
    fn release(&mut self) -> [Vec<ShownEvent>; 2] {
        let events = &self.game.events[self.read..];
        self.read = self.game.events.len();
        [0, 1].map(|player| {
            let shown = self.viewers[player].release(events);
            self.logs[player].extend(shown.iter().cloned());
            shown.into_iter().map(|shown| shown.event).collect()
        })
    }

    fn view(&self, player: PlayerId) -> View {
        self.viewers[player.index()].view(&self.game.state)
    }

    /// Everything sent to a player so far.
    fn sent(&self, player: PlayerId) -> String {
        format!("{:#?}\n{:#?}", self.logs[player.index()], self.view(player))
    }

    fn handle(&self, player: PlayerId, tile: Tile) -> Handle {
        let view = self.view(player);
        let own = view.own.iter().map(|own| (own.actor, own.tile));
        let others = view.others.iter().map(|other| (other.actor, other.tile));
        own.chain(others).find(|found| found.1 == tile).unwrap().0
    }
}

#[test]
fn readme_example_a_hidden_activation_shows_nothing() {
    // The left side acts, then the hidden right side.
    let order = [unit(2, 0), unit(4, 0), hq(0, 0), unit(18, 0)];
    let mut table = Table::new(Game::ordered(&["h.i.t.............I...H"], &order));
    table.game.slide(unit(2, 0), 3);
    table.game.end();
    let [left, right] = table.release();
    assert!(
        matches!(left.last(), Some(ShownEvent::TurnEnded { timer: false })),
        "{left:?}"
    );
    assert_eq!(table.view(A).turn, None);
    assert!(
        right
            .iter()
            .any(|event| matches!(event, ShownEvent::TurnStarted { .. }))
    );
    assert!(
        !right
            .iter()
            .any(|event| matches!(event, ShownEvent::SeenMove { .. }))
    );

    table.game.slide(unit(18, 0), 17);
    let [left, right] = table.release();
    assert_eq!(left, []);
    assert!(matches!(right[..], [ShownEvent::Moved { .. }]));
}

#[test]
fn only_the_owner_sees_a_skip() {
    let mut table = Table::new(Game::new(setup(&["h.i...............I...H"])));
    while table.game.state.tick() < 40 {
        table.game.end();
    }
    table.release();
    for (player, base) in [(A, tile(0, 0)), (B, tile(22, 0))] {
        let base = table.handle(player, base);
        for shown in &table.logs[player.index()] {
            if let ShownEvent::TurnSkipped { members } = &shown.event {
                assert_eq!(members[..], [(base, Opening::Skipped)]);
            }
        }
    }
    let log = &table.logs[0];
    let skips = log
        .iter()
        .filter(|shown| matches!(shown.event, ShownEvent::TurnSkipped { .. }));
    assert!(skips.count() >= 2);
}

#[test]
fn shown_events_are_numbered_without_gaps() {
    let mut table = Table::new(Game::new(setup(&["h.i..t....I.T.H"])));
    for _ in 0..10 {
        table.game.end();
        table.release();
    }
    for log in &table.logs {
        assert!(log.iter().map(|shown| shown.number).eq(0..log.len() as u32));
    }
}

#[test]
fn opponents_see_a_reversible_move_only_after_the_end() {
    let (infantry, enemy) = (unit(4, 0), unit(7, 0));
    let mut table = Table::new(Game::ordered(&["h...i..I..........H"], &[infantry, enemy]));
    table.game.slide(infantry, 5);
    assert_eq!(table.release()[1], []);
    table.game.try_undo(1).unwrap();
    assert_eq!(table.release()[1], []);
    // Out of sight, back into sight and out again.
    let route = [3, 4, 3].map(|x| tile(x, 0));
    table.game.try_move(infantry, &route).unwrap();
    assert_eq!(table.release()[1], []);
    assert_eq!(
        table.handle(B, tile(4, 0)),
        Handle(2),
        "still where it was last shown"
    );
    table.game.end();
    let shown = &table.release()[1];
    let ShownEvent::SeenMove { parts, .. } = &shown[0] else {
        panic!("{shown:?}")
    };
    assert_eq!(parts[..], [vec![ground(4, 0)], vec![ground(4, 0)]]);
    assert!(matches!(
        shown[1],
        ShownEvent::LostSight { marker: None, .. }
    ));
}

#[test]
fn a_forecast_entry_leaves_with_its_actor_and_the_rest_stay_frozen() {
    let (infantry, enemy) = (unit(4, 0), unit(7, 0));
    let mut table = Table::new(Game::ordered(&["h...i..I..........H"], &[enemy, infantry]));
    let before = table.view(A).forecast;
    assert_eq!(
        before.entries.len(),
        3,
        "both own actors and the visible enemy"
    );
    table.game.slide(enemy, 9);
    table.game.end();
    let shown = &table.release()[0];
    let gone = shown
        .iter()
        .position(|event| matches!(event, ShownEvent::LostSight { .. }));
    let refresh = shown
        .iter()
        .position(|event| matches!(event, ShownEvent::Forecast(_)));
    assert!(gone < refresh, "{shown:?}");
    assert_eq!(table.view(A).forecast.entries.len(), 2);
}

#[test]
fn a_sighting_adds_its_real_countdown() {
    let (infantry, enemy) = (unit(2, 0), unit(8, 0));
    let mut table = Table::new(Game::ordered(&["h.i.....I..........H"], &[enemy, infantry]));
    table.game.slide(enemy, 7);
    table.game.end();
    table.release();
    table.game.slide(infantry, 4);
    let shown = &table.release()[0];
    let spotted = shown.iter().find_map(|event| match event {
        ShownEvent::Spotted { entry, .. } => *entry,
        _ => None,
    });
    assert_eq!(spotted.unwrap().remaining, 9, "it saved 1 of 2 AP");
    assert_eq!(table.view(A).forecast.entries.len(), 3);
}

#[test]
fn handles_translate_only_what_the_player_was_shown() {
    let game = Game::new(setup(&["h.i...............I...H"]));
    let table = Table::new(game);
    let command = |handle| Command {
        player: A,
        number: 0,
        order: Order::Rest {
            actor: Handle(handle),
            on: true,
        },
    };
    let own = table.handle(A, tile(2, 0));
    let found = table.viewers[0].resolve(&command(own.0)).unwrap();
    let Order::Rest { actor, .. } = found.order else {
        panic!()
    };
    assert_eq!(actor, unit(2, 0));
    assert_eq!(table.viewers[0].resolve(&command(99)), None);
}

/// What the hidden side does with its far Tank on each of its turns.
#[derive(Clone, Copy, Debug)]
enum Hidden {
    Nothing,
    Move,
    MoveTwice,
    MoveAndUndo,
    Rest,
    Timeout,
}

const HIDDEN: [Hidden; 6] = [
    Hidden::Nothing,
    Hidden::Move,
    Hidden::MoveTwice,
    Hidden::MoveAndUndo,
    Hidden::Rest,
    Hidden::Timeout,
];

impl Hidden {
    fn act(self, game: &mut Game, tank: ActorId) {
        let here = game.at(tank);
        let there = tile(here.x, 1 - here.y);
        let ready = game.members().contains(&tank) && !game.rests(tank);
        match self {
            Self::Nothing | Self::Timeout => {}
            Self::Rest => {
                game.rest(tank, true);
            }
            _ if !ready => {}
            Self::Move => {
                game.try_move(tank, &[there]).unwrap();
            }
            Self::MoveTwice => {
                game.try_move(tank, &[there]).unwrap();
                game.try_move(tank, &[here]).unwrap();
            }
            Self::MoveAndUndo => {
                let action = game.state.undo_list().len() as u32 + 1;
                game.try_move(tank, &[there]).unwrap();
                game.try_undo(action).unwrap();
            }
        }
    }

    fn close(self, game: &mut Game) {
        if let Self::Timeout = self {
            let (player, group) = game.state.open_group().unwrap();
            let close = sim::MatchCommand::GroupClosed { player, group };
            game.send(&close).unwrap();
        } else {
            game.end();
        }
    }
}

/// Plays the left side's fixed plan against each hidden plan and compares all it was ever sent.
#[track_caller]
fn twins(
    rows: &[&str],
    plans: &[Hidden],
    unit: ActorId,
    resting: Option<ActorId>,
    mut plan: impl FnMut(&mut Game, usize),
) {
    let mut first: Option<Vec<String>> = None;
    for &hidden in plans {
        let mut table = Table::new(Game::new(setup(rows)));
        if let Some(actor) = resting {
            table.game.rest(actor, true);
        }
        let mut sent = Vec::new();
        let mut turn = 0;
        while turn < 10 {
            if table.game.turn() == A {
                table.release();
                sent.push(table.sent(A));
                plan(&mut table.game, turn);
                table.release();
                sent.push(table.sent(A));
                table.game.end();
                turn += 1;
            } else {
                hidden.act(&mut table.game, unit);
                hidden.close(&mut table.game);
            }
        }
        match &first {
            None => first = Some(sent),
            Some(first) => assert!(*first == sent, "{hidden:?} can be told from Nothing"),
        }
    }
}

#[test]
fn hidden_twin_a_far_unit_changes_nothing() {
    let rows = &["h.i.t..............T..H", "......................."];
    twins(rows, &HIDDEN, unit(19, 0), None, |game, turn| {
        for id in game.members() {
            if id == hq(0, 0) {
                continue;
            }
            // One step down or up, sometimes taken back.
            let at = game.at(id);
            let events = game.try_move(id, &[tile(at.x, 1 - at.y)]).unwrap();
            if let (0, sim::EventKind::Moved(moved)) = (turn % 3, &events[0].kind) {
                game.try_undo(moved.action.0).unwrap();
            }
        }
    });
}

#[test]
fn hidden_twin_a_far_unit_grouped_with_a_visible_one_changes_nothing() {
    // The visible Infantry sees the left side all the time, so both sides split groups alike.
    let rows = &["hi.I...............T..H", "......................."];
    twins(rows, &HIDDEN, unit(19, 0), None, |_, _| {});
}

#[test]
fn hidden_twin_a_visible_resting_unit_gives_no_cue() {
    // The group opens or closes at once depending on the hidden Tank alone.
    let rows = &["hi.I...............T..H", "......................."];
    twins(rows, &HIDDEN, unit(19, 0), Some(unit(3, 0)), |_, _| {});
}

#[test]
fn hidden_twin_an_undone_move_in_plain_sight_leaves_no_trace() {
    let rows = &["hi.I...............T..H", "......................."];
    let plans = [Hidden::Nothing, Hidden::MoveAndUndo];
    twins(rows, &plans, unit(3, 0), None, |_, _| {});
}

/// Shows whether `event` is in a list, without its details.
fn has(shown: &[ShownEvent], event: impl Fn(&ShownEvent) -> bool) -> bool {
    shown.iter().any(event)
}

#[test]
fn a_capture_warns_the_owner_only_once_committed_and_names_only_the_building() {
    let (infantry, enemy) = (unit(6, 0), unit(20, 0));
    let mut table = Table::new(Game::ordered(
        &["h.....iH............I"],
        &[infantry, enemy],
    ));
    let base = table.handle(B, tile(7, 0));
    table.game.slide(infantry, 7);
    let capture = GroupOrder::Work {
        actor: infantry,
        job: Job::Capture(hq(7, 0)),
    };
    table.game.try_order(capture).unwrap();
    let [left, right] = table.release();
    assert!(has(&left, |event| matches!(
        event,
        ShownEvent::WorkOrdered { .. }
    )));
    assert_eq!(right, []);
    table.game.end();
    let [left, right] = table.release();
    assert!(has(&left, |event| matches!(
        event,
        ShownEvent::CaptureStarted { .. }
    )));
    assert!(right.contains(&ShownEvent::CaptureWarning { building: base }));
    assert!(right.contains(&ShownEvent::Suspended { building: base }));
    let view = table.view(B);
    let own = view.own.iter().find(|own| own.actor == base).unwrap();
    assert!(own.suspended);
    assert!(
        view.forecast
            .entries
            .iter()
            .all(|entry| entry.actor != base)
    );
    let seen = table.view(A);
    let unit = seen.own.iter().find(|own| own.tile == tile(7, 0)).unwrap();
    assert!(unit.job.is_some());
}

#[test]
fn an_owner_sees_frozen_ticks_only_after_the_next_refresh() {
    let (infantry, enemy) = (unit(6, 0), unit(20, 0));
    let mut table = Table::new(Game::ordered(
        &["h.....iH............I"],
        &[infantry, enemy],
    ));
    let base = table.handle(B, tile(7, 0));
    table.game.slide(infantry, 7);
    table.game.end();
    let shown = &table.release()[1];
    let place = |found: fn(&ShownEvent) -> bool| shown.iter().position(found);
    let suspended = place(|event| matches!(event, ShownEvent::Suspended { .. }));
    let refresh = place(|event| matches!(event, ShownEvent::Forecast(_)));
    assert!(suspended < refresh, "{shown:?}");
    assert_eq!(table.view(B).forecast.frozen, [(base, 0)]);
}

#[test]
fn an_undone_capture_warns_nobody() {
    let (infantry, enemy) = (unit(6, 0), unit(20, 0));
    let [plain, undone] = [false, true].map(|tried| {
        let rows = &["h.....iH............I"];
        let mut table = Table::new(Game::ordered(rows, &[infantry, enemy]));
        table.game.slide(infantry, 7);
        if tried {
            let capture = GroupOrder::Work {
                actor: infantry,
                job: Job::Capture(hq(7, 0)),
            };
            table.game.try_order(capture).unwrap();
            table.game.try_undo(2).unwrap();
        }
        table.game.end();
        table.release();
        table.sent(B)
    });
    assert_eq!(plain, undone);
}

fn ground(x: u8, y: u8) -> rules::board::Spot {
    rules::board::Spot::ground(tile(x, y))
}
