//! Getting on and off (docs/rules/transport.md).
mod game;

use game::*;
use rules::{
    actor::Opening,
    command::{ActorId, GroupOrder, Lock, PlayerId, Reason},
    data::UnitId,
};
use sim::{Event, EventKind, Setup};

/// A match in which the Tanks of the first player are other units, equally fast as everyone.
fn with(rows: &[&str], ground: &[&str], kind: &str, order: &[ActorId]) -> Game {
    let mut start = setup_on(rows, ground);
    let unit = start.data.unit_id(kind).unwrap();
    start.data.units[unit.0].speed = 100;
    let tank = start.data.unit_id("tank").unwrap();
    for (it, _) in &mut start.seats[0].units {
        if *it == tank {
            *it = unit;
        }
    }
    Game::first(start, order)
}

fn board(
    game: &mut Game,
    actor: ActorId,
    passenger: ActorId,
    craft: ActorId,
) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Board {
        actor,
        passenger,
        craft,
    })
}

fn unload(
    game: &mut Game,
    craft: ActorId,
    passenger: ActorId,
    x: u8,
) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Unload {
        actor: craft,
        passenger,
        at: tile(x, 0),
    })
}

const OPEN: &str = "..................";
fn ride(rows: &[&str]) -> (Game, ActorId, ActorId) {
    let (foot, car) = (unit(2, 0), unit(3, 0));
    (with(rows, &[OPEN], "humvee", &[foot, car]), foot, car)
}

#[test]
fn a_ride_stops_the_countdown_until_the_unit_gets_off() {
    let (mut game, foot, car) = ride(&["h.it...........I.H"]);
    // The Infantry pays, and its turn ends with 1 of 2 AP kept.
    board(&mut game, foot, foot, car).unwrap();
    assert!(game.state.actor(foot).is_none());
    assert!(!game.members().contains(&foot));
    let left = game.state.aboard(car)[0].left;
    assert!(left < 12, "kept AP shortens the delay: {left}");
    assert_eq!(
        game.state.undo_list()[0].2,
        Some(Reason::Locked(Lock::Transfer))
    );
    game.slide(car, 7);
    game.end();
    game.until(A);
    // However long the ride took, the same ticks are left.
    assert_eq!(game.state.aboard(car)[0].left, left);
    let now = game.state.tick();
    unload(&mut game, car, foot, 8).unwrap();
    assert_eq!((game.at(foot), game.due(foot)), (tile(8, 0), now + left));
    // Nobody takes it aboard again before its next turn.
    assert_eq!(board(&mut game, car, foot, car), Err(Reason::JustLanded));
    game.end();
    while !(game.turn() == A && game.members().contains(&foot)) {
        game.end();
    }
    assert_eq!(game.opening(foot), Opening::CanAct);
    board(&mut game, foot, foot, car).unwrap();
}

#[test]
fn a_craft_carries_only_what_it_has_room_for() {
    let (first, car, second) = (unit(2, 0), unit(3, 0), unit(4, 0));
    let rows = &["h.iti..........I.H"];
    let mut game = with(rows, &[OPEN], "humvee", &[first, car, second]);
    board(&mut game, car, first, car).unwrap();
    assert_eq!(board(&mut game, second, second, car), Err(Reason::NoRoom));
    let mut game = with(
        rows,
        &[OPEN],
        "armored_personnel_carrier",
        &[first, car, second],
    );
    board(&mut game, car, first, car).unwrap();
    board(&mut game, second, second, car).unwrap();
    assert_eq!(game.state.supply_used(A).0, 1 + 1 + 3);
    // A Tank carries nobody, and nobody boards from afar.
    let mut game = Game::ordered(&["h.iti..........I.H"], &[first, car]);
    assert_eq!(board(&mut game, first, first, car), Err(Reason::NoRoom));
    assert_eq!(
        board(&mut game, first, first, second),
        Err(Reason::CannotBoard)
    );
}

#[test]
fn nobody_gets_off_where_the_craft_finds_an_enemy() {
    let (foot, car) = (unit(2, 0), unit(3, 0));
    let mut game = with(
        &["h.it..I..........H"],
        &["......f..........."],
        "humvee",
        &[foot, car],
    );
    // Trees hide the enemy until something stands beside them.
    board(&mut game, foot, foot, car).unwrap();
    let known = game.state.known(A)[&unit(6, 0)];
    assert!(!known.visible);
    game.slide(car, 5);
    // Beside the wood the craft detects it, so the tile is known to be taken.
    assert!(game.state.known(A)[&unit(6, 0)].visible);
    assert_eq!(unload(&mut game, car, foot, 6), Err(Reason::CannotUnload));
    unload(&mut game, car, foot, 4).unwrap();
}

#[test]
fn passengers_go_down_with_their_craft_and_only_their_owner_hears_of_it() {
    let (foot, car, enemy) = (unit(2, 0), unit(3, 0), unit(5, 0));
    let mut start: Setup = setup(&["h.it.T...........H"]);
    let humvee: UnitId = start.data.unit_id("humvee").unwrap();
    start.data.units[humvee.0].speed = 100;
    start.data.units[humvee.0].health = 5;
    start.seats[0].units.retain(|(_, at)| *at != tile(3, 0));
    start.seats[0].units.push((humvee, tile(3, 0)));
    let mut game = Game::first(start, &[foot, car, enemy]);
    board(&mut game, foot, foot, car).unwrap();
    game.end();
    game.until(B);
    game.try_attack(enemy, car).unwrap();
    let lost = game
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.kind {
            EventKind::CargoLost { player, units, .. } => Some((*player, units.len())),
            _ => None,
        });
    assert_eq!(lost, Some((PlayerId(0), 1)));
    assert!(game.state.actor(car).is_none() && game.state.cargo().next().is_none());
}
