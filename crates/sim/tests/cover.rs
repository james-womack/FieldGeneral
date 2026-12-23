//! Hiding in trees, contact there, cover, and nobody able to act (docs/rules/lines.md).
mod game;

use game::*;
use rules::{
    actor::Outcome,
    combat::AttackLimit,
    command::{Lock, Reason},
};
use sim::{EventKind, State};

fn knows(
    game: &Game,
    player: rules::command::PlayerId,
    id: rules::command::ActorId,
) -> Option<bool> {
    let known = game.state.known(player).get(&id);
    known.map(|known| known.visible)
}

#[test]
fn an_enemy_in_trees_is_found_only_side_by_side() {
    // Sight 3 reaches the wood from the start, but not who is in it.
    let rows = &["h..i..I..........H"];
    let mut game = Game::on(rows, &["......f..........."], &[unit(3, 0)]);
    assert_eq!(
        knows(&game, A, unit(6, 0)),
        Some(false),
        "a marker from the start"
    );
    game.slide(unit(3, 0), 4);
    // Seeing the ground alone does not clear the marker.
    assert_eq!(knows(&game, A, unit(6, 0)), Some(false));
    assert_eq!(
        knows(&game, B, unit(3, 0)),
        Some(true),
        "whoever hides sees out"
    );
    let events = game.slide(unit(3, 0), 5);
    assert_eq!(knows(&game, A, unit(6, 0)), Some(true));
    let EventKind::Moved(moved) = &events[0].kind else {
        panic!("a move comes first")
    };
    assert_eq!(moved.steps[0].sighted, [unit(6, 0)]);
}

#[test]
fn the_same_enemy_in_the_open_is_seen_at_once() {
    let game = Game::ordered(&["h..i..I..........H"], &[unit(3, 0)]);
    assert_eq!(knows(&game, A, unit(6, 0)), Some(true));
}

#[test]
fn contact_in_trees_reveals_the_blocker_and_locks_the_move() {
    // The enemy moves into the wood unseen, so its marker stays at the start.
    let rows = &["h.i.............H", "......I.........."];
    let ground = &["......f..........", "................."];
    let mut game = Game::on(rows, ground, &[unit(6, 1), unit(2, 0)]);
    game.try_move(unit(6, 1), &[tile(6, 0)]).unwrap();
    game.end();
    game.until(A);
    game.slide(unit(2, 0), 4);
    // Its start is in sight and empty, and nothing tells where it went.
    assert_eq!(knows(&game, A, unit(6, 1)), None);
    game.end();
    game.until(A);
    // It enters the last tile before the wood, sights the enemy and is stopped by it.
    let events = game.slide(unit(2, 0), 6);
    let EventKind::Moved(moved) = &events[0].kind else {
        panic!("a move comes first")
    };
    assert_eq!(
        (moved.contact, moved.stop),
        (Some(unit(6, 1)), rules::board::Spot::ground(tile(5, 0)))
    );
    let list = game.state.undo_list();
    assert_eq!(list[0].2, Some(Reason::Locked(Lock::Sighting)));
    assert_eq!(knows(&game, A, unit(6, 1)), Some(true));
}

#[test]
fn a_shot_from_the_trees_leaves_a_marker_there() {
    let rows = &["h..t.I...........H"];
    let mut game = Game::on(rows, &["...f.............."], &[unit(3, 0)]);
    assert_eq!(knows(&game, B, unit(3, 0)), Some(false));
    game.try_attack(unit(3, 0), unit(5, 0)).unwrap();
    // The defender sees the shooter only during the shot.
    let known = game.state.known(B)[&unit(3, 0)];
    assert_eq!((known.visible, known.tile), (false, tile(3, 0)));
}

#[test]
fn rock_blocks_a_shot_that_another_unit_spots() {
    // The Infantry above the mountain sees the enemy, the Tank behind it does not.
    let rows = &["h...i............", "..t.I...........H"];
    let ground = &[".................", "...^............."];
    let mut game = Game::on(rows, ground, &[unit(2, 1)]);
    assert_eq!(knows(&game, A, unit(4, 1)), Some(true));
    assert_eq!(
        game.try_attack(unit(2, 1), unit(4, 1)),
        Err(Reason::Attack(AttackLimit::Blocked))
    );
}

#[test]
fn a_spotter_beside_the_trees_lets_others_shoot_into_them() {
    let ground = &[".................", "...ff............"];
    let shot = |rows: &[&str]| {
        let mut game = Game::on(rows, ground, &[unit(2, 1)]);
        game.try_attack(unit(2, 1), unit(4, 1))
    };
    // The Tank alone does not find who is in the second wood.
    let alone = shot(&["h................", "..t.I...........H"]);
    assert_eq!(alone, Err(Reason::NotInSight));
    // The first wood halves the damage of 30, and the cover of the second takes a quarter.
    let events = shot(&["h...i............", "..t.I...........H"]).unwrap();
    let EventKind::Attacked(shot) = &events[0].kind else {
        panic!("a shot comes first")
    };
    assert_eq!(shot.damage, 11);
}

#[test]
fn a_match_ends_when_nobody_can_ever_act() {
    let rows = &["ht........TH"];
    let ground = &["..^......^.."];
    let mut start = setup_on(rows, ground);
    // Each Tank could still step onto its own HQ and back, so it is shut in there.
    for (seat, x) in [(0, 0), (1, 11)] {
        start.seats[seat].units[0].1 = tile(x, 0);
    }
    start.board = {
        let mut ground = vec![rules::data::Terrain::Mountain; 12];
        ground[0] = rules::data::Terrain::Plains;
        ground[11] = rules::data::Terrain::Plains;
        rules::board::Board::new(12, ground).unwrap()
    };
    let (state, _) = State::start(start).unwrap();
    assert_eq!(state.outcome(), Some(Outcome::Stalemate));
    assert!(state.open_group().is_none());
}
