//! Undo, dependency locks, sightings and contact (13.13, 13.14).
mod game;

use game::*;
use rules::{
    command::{ActionNumber, ActorId, Lock, Reason},
    numbers::Quarters,
};
use sim::{Event, EventKind, Setup, SightChange};

fn needed_by(action: u32) -> Reason {
    Reason::NeededBy(ActionNumber(action))
}

fn committed(events: &[Event]) -> Vec<u32> {
    let events = events.iter();
    events
        .filter_map(|event| match event.kind {
            EventKind::Committed { action, .. } => Some(action.0),
            _ => None,
        })
        .collect()
}

/// Sight changes of one player.
fn sight(events: &[Event], to: rules::command::PlayerId) -> Vec<(ActorId, SightChange)> {
    let events = events.iter();
    events
        .filter_map(|event| match event.kind {
            EventKind::Sight {
                player,
                actor,
                change,
            } if player == to => Some((actor, change)),
            _ => None,
        })
        .collect()
}

#[test]
fn undo_restores_position_movement_and_ap_in_any_order() {
    let (infantry, tank) = (unit(2, 0), unit(5, 0));
    let mut game = Game::ordered(&["h.i..t.................I...H"], &[infantry, tank]);
    let fresh: Vec<_> = game.state.members().collect();
    game.slide(infantry, 3);
    game.slide(tank, 8);
    game.slide(tank, 9);
    // Independent units in either order, but one unit's moves from last to first.
    assert_eq!(game.try_undo(2), Err(needed_by(3)));
    game.try_undo(1).unwrap();
    assert_eq!(game.at(infantry), tile(2, 0));
    game.try_undo(3).unwrap();
    assert_eq!(game.at(tank), tile(8, 0));
    let (_, member) = game.state.members().find(|(id, _)| *id == tank).unwrap();
    assert_eq!((member.ap, member.used), (1, Quarters::from_quarters(12)));
    game.try_undo(2).unwrap();
    assert_eq!(game.state.members().collect::<Vec<_>>(), fresh);
    assert_eq!(game.try_undo(2), Err(Reason::NoSuchAction));
    game.end();
    assert_eq!(game.due(tank), 18, "undone moves cost nothing");
}

#[test]
fn an_ally_on_the_vacated_tile_blocks_undo_while_it_stands_there() {
    let (infantry, tank) = (unit(2, 0), unit(4, 0));
    let mut game = Game::ordered(&["h.i.t................I...H"], &[infantry, tank]);
    game.slide(tank, 6);
    game.slide(infantry, 4);
    assert_eq!(game.try_undo(1), Err(needed_by(2)));
    let blocks: Vec<_> = game.state.undo_list().iter().map(|entry| entry.2).collect();
    assert_eq!(blocks, [Some(needed_by(2)), None]);
    game.try_undo(2).unwrap();
    game.try_undo(1).unwrap();
    assert_eq!(game.at(tank), tile(4, 0));
}

#[test]
fn a_sighting_locks_the_whole_move_even_after_losing_sight() {
    let infantry = unit(2, 0);
    let mut game = Game::ordered(&["h.i...I..........H"], &[infantry]);
    let events = game
        .try_move(infantry, &[tile(3, 0), tile(2, 0), tile(1, 0)])
        .unwrap();
    let EventKind::Moved(moved) = &events[0].kind else {
        panic!("{events:?}")
    };
    assert_eq!(moved.steps[0].sighted, [unit(6, 0)]);
    assert!(moved.steps[1..].iter().all(|step| step.sighted.is_empty()));
    assert_eq!(committed(&events), [1], "permanent at once");
    assert_eq!(game.try_undo(1), Err(Reason::Locked(Lock::Sighting)));
    // Out of sight again, the enemy leaves a marker.
    let marker = game.state.known(A)[&unit(6, 0)];
    assert_eq!((marker.tile, marker.visible), (tile(6, 0), false));
}

#[test]
fn an_enemy_already_in_sight_causes_no_sighting() {
    let infantry = unit(2, 0);
    let mut game = Game::ordered(&["h.i..I..........H"], &[infantry]);
    // Out of sight and back within one move is no sighting either.
    let events = game
        .try_move(infantry, &[tile(1, 0), tile(2, 0), tile(3, 0)])
        .unwrap();
    assert_eq!(committed(&events), []);
    game.try_undo(1).unwrap();
}

#[test]
fn a_hidden_blocker_ends_the_move_in_contact() {
    // With 1 sight the Tank finds the enemy only when it stands beside it.
    let mut start = setup(&["h.t...I..........H"]);
    let tank = start.data.unit_id("tank").unwrap();
    start.data.units[tank.0].sight = 1;
    start.seed = seed_for(&start, &[unit(2, 0)]);
    let mut game = Game::new(start);
    let events = game.slide(unit(2, 0), 7);
    let EventKind::Moved(moved) = &events[0].kind else {
        panic!("{events:?}")
    };
    assert_eq!(moved.contact, Some(unit(6, 0)));
    assert_eq!(moved.stop.tile, tile(5, 0));
    let member = game.state.members().find(|(id, _)| *id == unit(2, 0));
    let member = member.unwrap().1;
    assert_eq!(member.ap, 1, "one move, blocked or not");
    assert_eq!(member.used, Quarters::from_quarters(12), "3 tiles entered");
    // The rest of the activation stays open.
    game.try_attack(unit(2, 0), unit(6, 0)).unwrap();
}

#[test]
fn an_attack_locks_what_it_needed_and_nothing_else() {
    // The Tank makes room, the Infantry takes its place and fires. The other Infantry is unrelated.
    let (tank, infantry, other) = (unit(5, 1), unit(3, 1), unit(3, 3));
    let rows = &[
        "............",
        "...i.t.I....",
        "............",
        "h..i.......H",
    ];
    let mut game = Game::ordered(rows, &[tank, infantry, other]);
    game.try_move(tank, &[tile(5, 0)]).unwrap();
    game.try_move(other, &[tile(2, 3)]).unwrap();
    game.slide(infantry, 5);
    let events = game.try_attack(infantry, unit(7, 1)).unwrap();
    assert_eq!(committed(&events), [1, 3, 4], "in the order they happened");
    assert_eq!(game.try_undo(4), Err(Reason::Locked(Lock::Attack)));
    assert_eq!(game.try_undo(3), Err(Reason::Locked(Lock::Needed)));
    assert_eq!(game.try_undo(1), Err(Reason::Locked(Lock::Needed)));
    game.try_undo(2).unwrap();
}

/// The Tank sees 1 tile and needs someone else to spot (5, 2).
fn spotting() -> (Game, [ActorId; 4]) {
    let mut start = setup(&[
        "............",
        ".i.......i..",
        "...t.I......",
        "............",
        "............",
        ".....i......",
        "............",
        "h..........H",
    ]);
    let tank = start.data.unit_id("tank").unwrap();
    start.data.units[tank.0].sight = 1;
    let units = [unit(3, 2), unit(5, 5), unit(1, 1), unit(9, 1)];
    start.seed = seed_for(&start, &units);
    (Game::new(start), units)
}

#[test]
fn moves_supplying_the_only_spotting_are_locked() {
    let (mut game, [tank, first, left, _]) = spotting();
    let enemy = unit(5, 2);
    game.try_move(left, &[tile(2, 1), tile(3, 1)]).unwrap();
    game.try_move(first, &[tile(5, 6)]).unwrap();
    let events = game.try_attack(tank, enemy).unwrap();
    assert_eq!(committed(&events), [1, 3]);
    assert_eq!(game.try_undo(1), Err(Reason::Locked(Lock::Needed)));
    game.try_undo(2).unwrap();
}

#[test]
fn the_last_of_two_spotters_becomes_locked_when_the_other_is_undone() {
    let (mut game, [tank, first, left, right]) = spotting();
    game.try_move(left, &[tile(2, 1), tile(3, 1)]).unwrap();
    game.try_move(right, &[tile(8, 1), tile(7, 1)]).unwrap();
    game.try_move(first, &[tile(5, 6)]).unwrap();
    let events = game.try_attack(tank, unit(5, 2)).unwrap();
    assert_eq!(committed(&events), [4]);
    let events = game.try_undo(1).unwrap();
    assert_eq!(committed(&events), [2]);
    assert_eq!(game.try_undo(2), Err(Reason::Locked(Lock::Needed)));
}

#[test]
fn undo_cannot_change_a_later_sighting() {
    // The Tank leaves the only place that saw the enemy, then the Infantry finds it again.
    let (tank, infantry) = (unit(5, 0), unit(2, 0));
    let mut game = Game::ordered(&["h.i..t..I....H"], &[tank, infantry]);
    game.slide(tank, 1);
    game.slide(infantry, 5);
    // Without the first move the enemy would never have left sight.
    assert_eq!(game.try_undo(1), Err(Reason::Locked(Lock::Needed)));
}

#[test]
fn undo_keeps_what_was_seen_13_13() {
    // The enemy starts at 8 and leaves unseen. The Infantry walks over to look at the empty tile.
    let (infantry, enemy) = (unit(2, 0), unit(8, 0));
    let mut game = Game::ordered(&["h.i.....I..........H"], &[enemy, infantry]);
    game.slide(enemy, 11);
    game.end();
    assert!(!game.state.known(A)[&enemy].visible);
    let events = game.slide(infantry, 5);
    assert_eq!(sight(&events, A), [(enemy, SightChange::Cleared)]);
    game.try_undo(1).unwrap();
    assert_eq!(game.at(infantry), tile(2, 0));
    assert!(!game.state.known(A).contains_key(&enemy));
}

#[test]
fn opponents_learn_of_a_move_only_when_it_is_committed() {
    let (infantry, enemy) = (unit(4, 0), unit(7, 0));
    let mut game = Game::ordered(&["h...i..I..........H"], &[infantry]);
    let shown = |game: &Game| game.state.known(B)[&infantry];
    let events = game.slide(infantry, 5);
    assert_eq!(sight(&events, B), []);
    assert_eq!(shown(&game).tile, tile(4, 0));
    let events = game.try_undo(1).unwrap();
    assert_eq!(sight(&events, B), [], "an undone move leaves no trace");
    game.slide(infantry, 5);
    game.end();
    assert_eq!(
        (shown(&game).tile, shown(&game).visible),
        (tile(5, 0), true)
    );

    // Leaving sight. The last seen tile is still in sight and empty, so no marker stays.
    game.until(A);
    game.slide(infantry, 3);
    let events = game.end();
    let lost = SightChange::Lost { marker: None };
    assert!(sight(&events, B).contains(&(infantry, lost)));
    assert!(game.state.known(B).get(&infantry).is_none());
    assert_eq!(game.at(enemy), tile(7, 0));
}

#[test]
fn starting_units_out_of_sight_are_markers_10_6() {
    let game = Game::new(setup(&["h.i.....I..........H"]));
    let known = game.state.known(A);
    assert!(!known[&unit(8, 0)].visible);
    assert!(!known[&hq(19, 0)].visible);
}

#[test]
fn a_destroyed_spotter_leaves_markers_behind() {
    // Two Tanks destroy the only unit that sees them.
    let mut start = setup(&["h..t.t", "......", "...I..", "......", ".....H"]);
    let data = &mut start.data;
    let infantry = data.unit_id("infantry").unwrap();
    data.units[infantry.0].health = 60;
    // Someone must survive.
    start.seats[1].units.push((infantry, tile(0, 4)));
    let start = Setup {
        seed: seed_for(&start, &[unit(3, 0), unit(5, 0)]),
        ..start
    };
    let mut game = Game::new(start);
    let (left, right, target) = (unit(3, 0), unit(5, 0), unit(3, 2));
    game.try_attack(left, target).unwrap();
    // Not committed yet, so the enemy still knows the second Tank where it last was.
    game.try_move(right, &[tile(4, 0), tile(4, 1)]).unwrap();
    let events = game.try_attack(right, target).unwrap();
    assert_eq!(committed(&events), [2, 3]);
    let known = game.state.known(B);
    for (tank, at) in [(left, tile(3, 0)), (right, tile(4, 1))] {
        assert_eq!((known[&tank].tile, known[&tank].visible), (at, false));
    }
}

#[test]
fn a_unit_seen_leaving_leaves_no_marker_even_if_its_watcher_dies_first() {
    // The Infantry walks out of sight, then the Tanks destroy the only unit that saw it go.
    let mut start = setup(&[
        "h..t......",
        "..........",
        "...I.t....",
        "..........",
        "..........",
        "...i......",
        "..........",
        "I........H",
    ]);
    let kind = start.data.unit_id("infantry").unwrap();
    start.data.units[kind.0].health = 60;
    let (left, right, walker) = (unit(3, 0), unit(5, 2), unit(3, 5));
    start.seed = seed_for(&start, &[left, right, walker]);
    let mut game = Game::new(start);
    game.try_move(walker, &[tile(4, 5), tile(5, 5)]).unwrap();
    game.try_attack(left, unit(3, 2)).unwrap();
    game.try_attack(right, unit(3, 2)).unwrap();
    assert!(game.state.actor(unit(3, 2)).is_none());
    // Until the move is committed they remember it where they last saw it.
    assert_eq!(game.state.known(B)[&walker].tile, tile(3, 5));
    game.end();
    assert!(!game.state.known(B).contains_key(&walker));
}
