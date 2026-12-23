//! Occupation and capture (7.24–7.26, M1 and the capture rules in docs/rules/buildings.md).
mod game;

use game::*;
use rules::{
    actor::{Defeat, Outcome},
    command::{ActionNumber, ActorId, GroupOrder, Job, PlayerId, Reason},
};
use sim::{Event, EventKind, Seat, Setup};

impl Game {
    fn capture(&mut self, actor: ActorId) -> Result<Vec<Event>, Reason> {
        // Without a building there, any name will do.
        let tile = self.at(actor);
        let actors = self.state.actors().iter();
        let mut here = actors.filter(|(_, it)| it.kind.is_building() && it.tile == tile);
        let job = Job::Capture(here.next().map_or(BASE, |(&id, _)| id));
        self.try_order(GroupOrder::Work { actor, job })
    }

    /// The first half: onto the HQ and capture, then End.
    #[track_caller]
    fn start_capture(&mut self, actor: ActorId, to: u8) -> Vec<Event> {
        self.slide(actor, to);
        self.capture(actor).unwrap();
        self.end()
    }

    fn suspended(&self, building: ActorId) -> Option<u32> {
        self.state.actor(building).unwrap().suspended
    }
}

fn started(events: &[Event]) -> bool {
    let mut events = events.iter();
    events.any(|event| matches!(event.kind, EventKind::CaptureStarted { .. }))
}

const ROW: &[&str] = &["h.....iH......I"];
const FOOT: ActorId = unit(6, 0);
const FAR: ActorId = unit(14, 0);
const BASE: ActorId = hq(7, 0);

#[test]
fn an_hq_falls_on_the_second_activation_in_a_row() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    let events = game.start_capture(FOOT, 7);
    assert!(started(&events));
    assert_eq!(game.state.actor(BASE).unwrap().owner, Some(B));
    assert_eq!(game.due(FOOT), 24, "both AP are spent, so nothing is saved");
    game.until(A);
    game.capture(FOOT).unwrap();
    assert_eq!(game.state.outcome(), None, "never in the middle of a group");
    game.end();
    let (winner, by) = (A, Defeat::HqCaptured);
    assert_eq!(game.state.outcome(), Some(Outcome::Won { winner, by }));
    let gone = game.state.actor(FAR).is_none();
    assert!(gone, "the loser's units are gone");
    assert_eq!(game.due(BASE), 36, "a full first delay");
}

#[test]
fn the_timer_commits_a_capture_like_end() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.slide(FOOT, 7);
    game.capture(FOOT).unwrap();
    let (player, group) = game.state.open_group().unwrap();
    let events = game.send(&sim::MatchCommand::GroupClosed { player, group });
    assert!(started(&events.unwrap()));
}

#[test]
fn a_tank_occupies_but_cannot_capture() {
    let mut game = Game::ordered(&["h.....tH......I"], &[unit(6, 0), FAR]);
    game.slide(unit(6, 0), 7);
    assert_eq!(game.capture(unit(6, 0)), Err(Reason::NothingToCapture));
    game.end();
    assert!(game.suspended(BASE).is_some());
}

#[test]
fn foot_units_capture_only_what_they_stand_on() {
    let mut game = Game::ordered(&["ih.....H......I"], &[unit(0, 0), FAR]);
    assert_eq!(game.capture(unit(0, 0)), Err(Reason::NothingToCapture));
    game.slide(unit(0, 0), 1);
    let own = game.capture(unit(0, 0));
    assert_eq!(own, Err(Reason::NothingToCapture), "it is already theirs");
}

#[test]
fn crossing_an_hq_does_not_suspend_it() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.slide(FOOT, 8);
    game.end();
    assert_eq!(game.suspended(BASE), None);
}

#[test]
fn occupation_freezes_the_countdown_and_release_resumes_it() {
    // The Infantry acts before the HQ on tick 12, so the HQ freezes with nothing left.
    let mut game = Game::ordered(ROW, &[FOOT, FAR, BASE]);
    game.slide(FOOT, 7);
    assert_eq!(game.suspended(BASE), None, "not before the group ends");
    game.end();
    assert_eq!(game.suspended(BASE), Some(0));
    assert_eq!(game.state.actor(BASE).unwrap().due, None);
    game.until(A);
    let left = game.state.tick();
    game.slide(FOOT, 8);
    let events = game.end();
    let acted = events.iter().any(|event| {
        let skipped = |members: &Vec<(ActorId, _)>| members.iter().any(|(id, _)| *id == BASE);
        event.tick == left
            && matches!(&event.kind, EventKind::Opened { members, .. } if skipped(members))
    });
    assert!(
        acted,
        "zero is kept, so it acts on the tick it was released"
    );
    assert_eq!(game.due(BASE), left + 8);
}

#[test]
fn undoing_a_departure_keeps_occupation_and_progress() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.start_capture(FOOT, 7);
    let frozen = game.suspended(BASE);
    game.until(A);
    game.slide(FOOT, 8);
    game.try_undo(1).unwrap();
    assert_eq!(game.suspended(BASE), frozen);
    game.capture(FOOT).unwrap();
    game.end();
    assert!(game.state.outcome().is_some());
}

#[test]
fn undoing_a_capture_gives_the_ap_back() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.slide(FOOT, 7);
    game.capture(FOOT).unwrap();
    let needed = Err(Reason::NeededBy(ActionNumber(2)));
    assert_eq!(game.try_undo(1), needed, "the capture needs the move");
    game.try_undo(2).unwrap();
    let ap = game
        .state
        .members()
        .find(|(id, _)| *id == FOOT)
        .unwrap()
        .1
        .ap;
    assert_eq!(ap, 1);
    assert!(!started(&game.end()));
}

#[test]
fn leaving_and_coming_back_starts_over() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.start_capture(FOOT, 7);
    game.until(A);
    let route = [tile(8, 0), tile(7, 0)];
    game.try_move(FOOT, &route).unwrap();
    game.capture(FOOT).unwrap();
    assert!(started(&game.end()));
    assert_eq!(game.state.outcome(), None);
}

#[test]
fn a_missed_activation_starts_over() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.start_capture(FOOT, 7);
    game.until(A);
    game.end();
    game.until(A);
    game.capture(FOOT).unwrap();
    assert!(started(&game.end()));
}

#[test]
fn a_resting_unit_still_gets_the_turn_that_finishes_its_capture() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    game.start_capture(FOOT, 7);
    game.rest(FOOT, true);
    game.until(A);
    assert_eq!(game.state.tick(), 24);
    assert_eq!(game.capture(FOOT), Err(Reason::Resting));
    game.rest(FOOT, false);
    game.capture(FOOT).unwrap();
    game.end();
    assert!(game.state.outcome().is_some());
}

#[test]
fn a_suspended_hq_sees_nothing() {
    let mut game = Game::ordered(ROW, &[FOOT, FAR]);
    assert!(sees(&game, B, 6));
    game.slide(FOOT, 7);
    assert!(sees(&game, B, 6), "not before the group ends");
    game.end();
    assert!(!sees(&game, B, 7));
    let known = game.state.known(B)[&FOOT];
    assert_eq!((known.tile, known.visible), (tile(7, 0), false));
}

#[test]
fn killing_the_capturer_frees_the_hq() {
    let mut game = Game::ordered(&["h.....iHTT"], &[FOOT, unit(8, 0), unit(9, 0)]);
    game.start_capture(FOOT, 7);
    while game.state.actor(FOOT).is_some() {
        assert_eq!(game.turn(), B);
        for tank in [unit(8, 0), unit(9, 0)] {
            if game.state.actor(FOOT).is_some() && game.members().contains(&tank) {
                game.try_attack(tank, FOOT).unwrap();
            }
        }
        game.end();
        if game.state.outcome().is_some() {
            break;
        }
    }
    assert_eq!(game.suspended(BASE), None);
    assert_eq!(game.state.actor(BASE).unwrap().owner, Some(B));
}

/// Three players. The first captures the second's HQ while the third stands by.
fn three() -> Game {
    let start = setup(&["h.....iH......I", "..............."]);
    let infantry = start.seats[0].units[0].0;
    let mut seats = start.seats.clone();
    seats.push(Seat {
        hq: tile(0, 1),
        buildings: vec![],
        units: vec![(infantry, tile(14, 1))],
    });
    Game::new(Setup { seats, ..start })
}

#[test]
fn with_three_players_a_captured_hq_removes_only_its_owner() {
    let mut game = three();
    game.until(A);
    game.start_capture(FOOT, 7);
    while game.state.actor(BASE).unwrap().owner == Some(B) {
        if game.turn() == A {
            game.capture(FOOT).unwrap();
        }
        game.end();
    }
    let base = game.state.actor(BASE).unwrap();
    assert_eq!((base.owner, base.works()), (Some(A), true));
    assert!(game.state.is_eliminated(B));
    assert!(game.state.actor(FAR).is_none());
    assert_eq!(game.state.outcome(), None);
    // A former HQ is no defeat point, and belongs to its new owner.
    assert!(!game.state.known(A).contains_key(&BASE));
    assert_eq!(game.state.known(B)[&BASE].owner, None);
    let third = game.state.known(PlayerId(2))[&BASE];
    assert_eq!(third.owner, Some(B), "nobody showed the third player");
}

fn sees(game: &Game, player: rules::command::PlayerId, x: u8) -> bool {
    let kind = game.state.setup().data.unit_id("infantry").unwrap();
    let spot = rules::board::Spot::ground(tile(x, 0));
    let kind = rules::actor::Kind::Unit(kind);
    game.state.sees(player, rules::actor::Placed { kind, spot })
}
