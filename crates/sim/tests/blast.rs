//! Attacks on an area (docs/rules/combat.md).
mod game;

use game::*;
use rules::{
    combat::AttackLimit,
    command::{ActorId, GroupOrder, Lock, Reason},
};
use sim::{Bombarded, Event, EventKind, Setup};

/// A match in which the Tank here is an Artillery instead, and acts first.
fn guns(rows: &[&str], ground: &[&str], gun: ActorId) -> Game {
    let mut start = setup_on(rows, ground);
    let artillery = start.data.unit_id("artillery").unwrap();
    // As fast as the others, so that all act on the same tick.
    start.data.units[artillery.0].speed = 100;
    let mut seats = start.seats;
    for (unit, tile) in seats.iter_mut().flat_map(|seat| &mut seat.units) {
        if ActorId::StartUnit(*tile) == gun {
            *unit = artillery;
        }
    }
    Game::first(Setup { seats, ..start }, &[gun])
}

fn fire(game: &mut Game, gun: ActorId, x: u8, y: u8) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Bombard {
        actor: gun,
        weapon: 0,
        at: tile(x, y),
    })
}

#[track_caller]
fn blast(events: &[Event]) -> &Bombarded {
    match &events[0].kind {
        EventKind::Bombarded(fired) => fired,
        other => panic!("a blast comes first, not {other:?}"),
    }
}

const OPEN: &str = "..................";

#[test]
fn a_blast_hits_everyone_around_and_its_own_side_too() {
    let gun = unit(2, 0);
    let mut game = guns(&["h.t..i.IT........H"], &[OPEN], gun);
    let events = fire(&mut game, gun, 6, 0).unwrap();
    let hit: Vec<_> = blast(&events).hits.iter().map(|hit| hit.target).collect();
    assert_eq!(hit, [unit(5, 0), unit(7, 0)]);
    let damage: Vec<_> = blast(&events).hits.iter().map(|hit| hit.damage).collect();
    assert_eq!(damage[0], damage[1], "friends are hit just as hard");
    assert_eq!(
        game.state.undo_list()[0].2,
        Some(Reason::Locked(Lock::Attack))
    );
}

#[test]
fn headquarters_take_no_harm() {
    let gun = unit(2, 0);
    let mut game = guns(&["h.t..iH..........I"], &[OPEN], gun);
    let events = fire(&mut game, gun, 7, 0).unwrap();
    assert!(blast(&events).hits.is_empty());
}

#[test]
fn rock_between_the_impact_and_a_target_halves_the_damage() {
    let damage = |ground: &str| {
        let gun = unit(2, 0);
        let start = setup_on(&["h.t..i.I.........H"], &[ground]);
        let mut data = start.data.clone();
        let weapon = data
            .weapons
            .iter_mut()
            .find(|it| it.id == "artillery_explosive");
        weapon.unwrap().blast = Some(2);
        let mut game = {
            let artillery = data.unit_id("artillery").unwrap();
            data.units[artillery.0].speed = 100;
            let mut seats = start.seats;
            seats[0].units[0].0 = artillery;
            Game::first(
                Setup {
                    seats,
                    data,
                    ..start
                },
                &[gun],
            )
        };
        let events = fire(&mut game, gun, 5, 0).unwrap();
        let hits = &blast(&events).hits;
        hits.iter()
            .find(|hit| hit.target == unit(7, 0))
            .unwrap()
            .damage
    };
    assert_eq!(damage(OPEN), 2 * damage("......^..........."));
}

#[test]
fn a_hit_on_someone_hidden_is_not_told() {
    let gun = unit(2, 0);
    let shoot = |rows: &[&str]| {
        let mut game = guns(rows, &["......f..........."], gun);
        let events = fire(&mut game, gun, 6, 0).unwrap();
        (game, events)
    };
    let (game, events) = shoot(&["h.ti..I..........H"]);
    let fired = blast(&events);
    assert_eq!(fired.hits.len(), 1);
    assert!(!fired.hits[0].seen.has(A) && fired.hits[0].seen.has(B));
    let known = game.state.known(A)[&unit(6, 0)];
    assert!(
        !known.visible && known.health == 100,
        "the marker stays as it was"
    );
    assert!(game.state.actor(unit(6, 0)).unwrap().health < 100);
}

#[test]
fn a_gun_needs_a_tile_in_sight_and_in_range() {
    let gun = unit(2, 0);
    let mut game = guns(&["h.t.........I....H"], &[OPEN], gun);
    let limit = |limit| Err(Reason::Attack(limit));
    assert_eq!(fire(&mut game, gun, 3, 0), limit(AttackLimit::OutOfRange));
    assert_eq!(fire(&mut game, gun, 6, 0), Err(Reason::NotInSight));
    // Empty ground in sight will do.
    let events = fire(&mut game, gun, 4, 0).unwrap();
    assert!(blast(&events).hits.is_empty());
}

#[test]
fn each_weapon_aims_only_its_own_way() {
    let gun = unit(2, 0);
    let mut game = guns(&["h.t..iI..........H"], &[OPEN], gun);
    assert_eq!(
        game.try_attack(gun, unit(6, 0)),
        Err(Reason::Attack(AttackLimit::Area))
    );
    let mut game = Game::ordered(&["h.t..I...........H"], &[gun]);
    assert_eq!(
        fire(&mut game, gun, 4, 0),
        Err(Reason::Attack(AttackLimit::NoArea))
    );
}
