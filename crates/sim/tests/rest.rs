//! Rest (12.17), with the cases of M7. M2 follows in stage 4 and M1 in stage 5a.
mod game;

use game::*;
use rules::actor::Opening;
use rules::command::{ActorId, Reason};
use sim::{Event, EventKind, WakeCause};

fn woke(events: &[Event]) -> Vec<(ActorId, WakeCause)> {
    let events = events.iter();
    events
        .filter_map(|event| match event.kind {
            EventKind::Woke { actor, cause, .. } => Some((actor, cause)),
            _ => None,
        })
        .collect()
}

const FAR: &[&str] = &["h.i.t.............I...H"];

#[test]
fn a_fully_resting_group_closes_by_itself_and_saves_all_ap() {
    let (infantry, tank, enemy) = (unit(2, 0), unit(4, 0), unit(18, 0));
    let mut game = Game::ordered(FAR, &[enemy, infantry, tank]);
    game.rest(infantry, true);
    game.rest(tank, true);
    game.end();
    // The group on tick 12 closed without input, and the next came after half the delay.
    let groups = game.groups();
    let mut mine = groups.iter().filter(|group| group.3.contains(&infantry));
    let (first, second) = (mine.next().unwrap(), mine.next().unwrap());
    assert_eq!((first.0, first.2), (12, false));
    assert_eq!((second.0, second.2), (18, false));
    assert_eq!(game.opening(infantry), Opening::Resting);
    assert_eq!(game.turn(), B);
}

#[test]
fn m7_resting_and_skipped_members_count_in_an_open_group() {
    let (infantry, tank) = (unit(2, 0), unit(4, 0));
    let mut game = Game::ordered(FAR, &[unit(18, 0), infantry, tank]);
    game.rest(infantry, true);
    game.end();
    // The turn timer counts 3: one resting, one skipped HQ and one that can act.
    assert_eq!(game.turn(), A);
    assert_eq!(game.members().len(), 3);
    assert_eq!(game.opening(infantry), Opening::Resting);
    assert_eq!(game.opening(hq(0, 0)), Opening::Skipped);
    assert_eq!(game.opening(tank), Opening::CanAct);
}

#[test]
fn m7_only_a_member_with_an_opening_action_can_be_woken() {
    let (infantry, tank) = (unit(2, 0), unit(4, 0));
    let mut game = Game::ordered(FAR, &[unit(18, 0), infantry, tank]);
    game.rest(infantry, true);
    game.end();
    assert_eq!(game.try_move(infantry, &[tile(3, 0)]), Err(Reason::Resting));
    game.rest(infantry, false);
    game.slide(infantry, 3);
    game.slide(infantry, 2);
    game.end();
    assert_eq!(game.due(infantry), 24, "it had its full 2 AP");

    // This one is boxed in by friends, so it skipped and stays skipped.
    let mut start = setup(&["iiti.............I", "h................H"]);
    let kind = start.seats[0].units[0].0;
    for x in 0..3 {
        start.seats[0].units.push((kind, tile(x, 1)));
    }
    start.seed = seed_for(&start, &[unit(17, 0)]);
    let mut game = Game::new(start);
    let boxed = unit(0, 0);
    game.rest(boxed, true);
    game.end();
    assert_eq!(game.opening(boxed), Opening::Skipped);
    game.slide(unit(3, 0), 5);
    game.rest(boxed, false);
    let route = [tile(1, 0), tile(2, 0), tile(3, 0)];
    assert_eq!(game.try_move(boxed, &route), Err(Reason::CannotAct));
}

#[test]
fn rest_during_the_activation_saves_the_ap_left_and_can_be_reversed() {
    let infantry = unit(2, 0);
    let mut game = Game::ordered(FAR, &[infantry]);
    game.slide(infantry, 3);
    game.rest(infantry, true);
    assert_eq!(game.try_move(infantry, &[tile(4, 0)]), Err(Reason::Resting));
    game.rest(infantry, false);
    game.slide(infantry, 2);
    game.try_undo(2).unwrap();
    game.rest(infantry, true);
    game.end();
    assert_eq!(game.due(infantry), 12 + 9);
    assert!(game.rests(infantry));
}

#[test]
fn m7_after_24_ticks_the_next_group_ignores_rest() {
    let (infantry, tank, enemy) = (unit(2, 0), unit(4, 0), unit(18, 0));
    let mut game = Game::ordered(FAR, &[enemy, infantry, tank]);
    game.rest(infantry, true);
    game.rest(tank, true);
    game.until(A);
    // Groups on 12 and 18 closed. The one on 24 opens, with both still resting.
    assert_eq!(game.state.tick(), 24);
    assert_eq!(game.opening(tank), Opening::Resting);
    assert_eq!(game.try_move(tank, &[tile(5, 0)]), Err(Reason::Resting));
    game.end();
    // The count starts again.
    game.until(A);
    assert_eq!(game.state.tick(), 48);
}

#[test]
fn damage_wakes_a_resting_unit() {
    let (tank, enemy) = (unit(2, 0), unit(4, 0));
    let mut game = Game::ordered(&["h.t.I..........H"], &[tank, enemy]);
    game.rest(enemy, true);
    let events = game.try_attack(tank, enemy).unwrap();
    assert_eq!(woke(&events), [(enemy, WakeCause::Damaged)]);
    game.end();
    assert_eq!(game.turn(), B, "it wakes in time for its own group");
}

#[test]
fn a_newly_detected_enemy_wakes_a_resting_unit() {
    let (tank, enemy) = (unit(2, 0), unit(9, 0));
    let mut game = Game::ordered(&["h.t......I..........H"], &[enemy, tank]);
    game.end();
    game.rest(enemy, true);
    let events = game.slide(tank, 5);
    assert_eq!(woke(&events), [], "4 tiles away is out of sight");
    let events = game.slide(tank, 6);
    assert_eq!(woke(&events), [(enemy, WakeCause::Detected(tank))]);
}

#[test]
fn an_undone_move_wakes_nobody() {
    // The first Tank already sees the enemy, so the second can come and go without a sighting.
    let (first, second, enemy) = (unit(6, 0), unit(2, 0), unit(9, 0));
    let mut game = Game::ordered(&["h.t...t..I..........H"], &[enemy, first, second]);
    game.end();
    game.rest(enemy, true);
    let events = game.slide(second, 7);
    assert_eq!(woke(&events), []);
    game.try_undo(1).unwrap();
    assert!(game.rests(enemy));
    game.slide(second, 7);
    let events = game.end();
    assert_eq!(woke(&events), [(enemy, WakeCause::Detected(second))]);
}

#[test]
fn an_enemy_known_from_the_last_activation_wakes_nobody() {
    let (tank, enemy) = (unit(6, 0), unit(9, 0));
    let mut game = Game::ordered(&["h.....t..I..........H"], &[enemy, tank]);
    game.end();
    game.rest(enemy, true);
    let out_and_back = [tile(5, 0), tile(6, 0), tile(7, 0)];
    game.try_move(tank, &out_and_back).unwrap();
    let events = game.end();
    assert_eq!(woke(&events), []);
    assert!(game.rests(enemy));
}
