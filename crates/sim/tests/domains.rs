//! Ships, submarines and aircraft (docs/rules/naval.md, aircraft.md and transport.md).
mod game;

use game::*;
use rules::{
    board::{Board, Layer, Tile},
    combat::AttackLimit,
    command::{ActorId, GroupOrder, Lock, PlayerId, Reason},
    data::{Building, Terrain},
    route::RouteError,
};
use sim::{Event, Setup};

type Piece = (&'static str, u8, u8);

/// `~` is water, `_` Beach and `.` Plains. The HQs stand in the first and last corner. Every unit
/// is equally fast, and those in `order` act first.
fn sea(rows: &[&str], ours: &[Piece], theirs: &[Piece], order: &[ActorId]) -> Game {
    base(rows, &[], ours, theirs, order)
}

fn base(
    rows: &[&str],
    airfields: &[(u8, u8)],
    ours: &[Piece],
    theirs: &[Piece],
    order: &[ActorId],
) -> Game {
    let (width, height) = (rows[0].len() as u8, rows.len() as u8);
    let mut hqs = vec![".".repeat(width.into()); height.into()];
    hqs[0].replace_range(..1, "h");
    hqs.last_mut()
        .unwrap()
        .replace_range(usize::from(width) - 1.., "H");
    let hqs: Vec<&str> = hqs.iter().map(String::as_str).collect();
    let mut start: Setup = setup(&hqs);
    let ground = rows.iter().flat_map(|row| row.chars()).map(|it| match it {
        '~' => Terrain::Water,
        '_' => Terrain::Beach,
        _ => Terrain::Plains,
    });
    start.board = Board::new(width, ground.collect()).unwrap();
    for unit in &mut start.data.units {
        unit.speed = 100;
    }
    for (seat, pieces) in start.seats.iter_mut().zip([ours, theirs]) {
        let units = pieces.iter();
        seat.units
            .extend(units.map(|&(kind, x, y)| (start.data.unit_id(kind).unwrap(), tile(x, y))));
    }
    // Both sides need a unit.
    if theirs.is_empty() {
        let guard = start.data.unit_id("infantry").unwrap();
        let hq = start.seats[1].hq;
        start.seats[1].units.push((guard, hq));
    }
    let fields = airfields
        .iter()
        .map(|&(x, y)| (Building::Airfield, tile(x, y)));
    start.seats[0].buildings.extend(fields);
    Game::first(start, order)
}

/// Ends groups until this one can act again.
fn next(game: &mut Game, actor: ActorId) {
    game.end();
    while !game.members().contains(&actor) {
        game.end();
    }
}

fn dive(game: &mut Game, actor: ActorId) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Dive { actor })
}

fn surface(game: &mut Game, actor: ActorId) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Surface { actor })
}

fn scan(game: &mut Game, actor: ActorId) -> Result<Vec<Event>, Reason> {
    game.try_order(GroupOrder::Scan { actor })
}

fn land(game: &mut Game, actor: ActorId, route: &[Tile]) -> Result<Vec<Event>, Reason> {
    let route = route.to_vec();
    game.try_order(GroupOrder::Land { actor, route })
}

fn shoot(game: &mut Game, actor: ActorId, on: ActorId, with: &str) -> Result<Vec<Event>, Reason> {
    let data = &game.state.setup().data;
    let rules::actor::Kind::Unit(unit) = game.state.actor(actor).unwrap().kind else {
        panic!("a building")
    };
    let mut weapons = data.units[unit.0].weapons.iter();
    let weapon = weapons.position(|it| data.weapons[it.0].id.ends_with(with));
    game.try_order(GroupOrder::Attack {
        actor,
        weapon: weapon.expect("it has this weapon"),
        target: on,
    })
}

fn layer(game: &Game, actor: ActorId) -> Layer {
    game.state.actor(actor).unwrap().layer
}

fn sees(game: &Game, player: PlayerId, actor: ActorId) -> bool {
    let placed = game.state.actor(actor).unwrap().placed();
    game.state.sees(player, placed)
}

const WATER: [&str; 3] = [".~~~~~~~~~~.", "~~~~~~~~~~~~", ".~~~~~~~~~~."];

#[test]
fn diving_costs_2_ap_and_surfacing_1() {
    let sub = unit(3, 1);
    let mut game = sea(&WATER, &[("submarine", 3, 1)], &[], &[sub]);
    assert_eq!(surface(&mut game, sub), Err(Reason::CannotDive));
    dive(&mut game, sub).unwrap();
    assert_eq!(layer(&game, sub), Layer::Submerged);
    assert_eq!(dive(&mut game, sub), Err(Reason::CannotDive));
    // 3 AP: dive and surface, and nothing is left.
    surface(&mut game, sub).unwrap();
    assert_eq!(layer(&game, sub), Layer::Surface);
    assert_eq!(dive(&mut game, sub), Err(Reason::Finished));
    // Nobody saw it, so it can be taken back.
    game.try_undo(game.state.undo_list().last().unwrap().0.0)
        .unwrap();
    assert_eq!(layer(&game, sub), Layer::Submerged);
}

#[test]
fn steps_under_water_cost_twice_as_much() {
    let sub = unit(1, 1);
    let mut game = sea(&WATER, &[("submarine", 1, 1)], &[], &[sub]);
    dive(&mut game, sub).unwrap();
    let route: Vec<Tile> = (2..=5).map(|x| tile(x, 1)).collect();
    let far = game.try_move(sub, &route);
    assert_eq!(far, Err(Reason::Route(RouteError::TooFar)));
    game.try_move(sub, &route[..3]).unwrap();
    assert_eq!(game.at(sub), tile(4, 1));
}

#[test]
fn a_submarine_passes_under_ships_but_never_shares_their_layer() {
    let (sub, ship) = (unit(3, 1), unit(4, 1));
    let start = &[("submarine", 3, 1)];
    let mut game = sea(&WATER, start, &[("gun_boat", 4, 1)], &[sub, ship]);
    let through = [tile(4, 1), tile(5, 1)];
    let blocked = game.try_move(sub, &through);
    assert_eq!(blocked, Err(Reason::Route(RouteError::EnemyInTheWay)));
    dive(&mut game, sub).unwrap();
    game.try_move(sub, &through[..1]).unwrap();
    assert_eq!(game.at(sub), game.at(ship));
    // The ship right above detects it.
    assert!(sees(&game, B, sub));
}

#[test]
fn only_sonar_finds_a_submarine_under_water() {
    let (sub, hunter) = (unit(3, 1), unit(6, 1));
    let start = &[("submarine", 3, 1)];
    let mut game = sea(&WATER, start, &[("destroyer", 6, 1)], &[sub, hunter]);
    assert!(sees(&game, B, sub));
    dive(&mut game, sub).unwrap();
    assert!(!sees(&game, B, sub), "not even from nearby");
    game.end();
    game.until(B);
    scan(&mut game, hunter).unwrap();
    assert!(sees(&game, B, sub));
    let last = game.state.undo_list().last().unwrap().2;
    assert_eq!(last, Some(Reason::Locked(Lock::Scan)));
    // Found, it can be hit with the last AP, but not by guns.
    let gun = shoot(&mut game, hunter, sub, "cannon");
    assert!(matches!(gun, Err(Reason::Attack(_))), "{gun:?}");
    game.end();
    assert!(!sees(&game, B, sub), "the scan ends with the turn");
}

#[test]
fn land_stops_sonar_and_torpedoes() {
    let rows = [".~~~~~~~~.", "~~~~.~~~~~", ".~~~~~~~~."];
    let (hunter, sub) = (unit(3, 1), unit(5, 1));
    let start = &[("destroyer", 3, 1)];
    let mut game = sea(&rows, start, &[("submarine", 5, 1)], &[hunter, sub]);
    let blocked = shoot(&mut game, hunter, sub, "torpedo");
    assert_eq!(blocked, Err(Reason::Attack(AttackLimit::Blocked)));
    game.end();
    game.until(B);
    dive(&mut game, sub).unwrap();
    game.end();
    game.until(A);
    scan(&mut game, hunter).unwrap();
    assert!(!sees(&game, A, sub));
}

#[test]
fn torpedoes_are_fired_from_below_without_coming_up() {
    let (sub, ship) = (unit(3, 1), unit(4, 1));
    let start = &[("submarine", 3, 1)];
    let mut game = sea(&WATER, start, &[("carrier", 4, 1)], &[sub, ship]);
    dive(&mut game, sub).unwrap();
    let before = game.state.actor(ship).unwrap().health;
    shoot(&mut game, sub, ship, "torpedo").unwrap();
    assert!(game.state.actor(ship).unwrap().health < before);
    assert_eq!(layer(&game, sub), Layer::Submerged);
}

#[test]
fn ships_stay_on_water_and_landers_reach_the_beach() {
    let rows = [".._~~~~.", ".._~~~~.", ".._____."];
    let (foot, boat, ship) = (unit(1, 1), unit(3, 1), unit(3, 0));
    let ours = &[("infantry", 1, 1), ("lander", 3, 1), ("gun_boat", 3, 0)];
    let mut game = sea(&rows, ours, &[], &[boat, foot, ship]);
    let aground = game.try_move(ship, &[tile(2, 0)]);
    assert_eq!(aground, Err(Reason::Route(RouteError::Impassable)));
    // From the water it can only take in units on a beach.
    let board = |actor| GroupOrder::Board {
        actor,
        passenger: foot,
        craft: boat,
    };
    assert_eq!(game.try_order(board(boat)), Err(Reason::CannotBoard));
    game.try_move(boat, &[tile(2, 1)]).unwrap();
    assert_eq!(layer(&game, boat), Layer::Ground);
    game.try_order(board(boat)).unwrap();
    assert_eq!(game.state.aboard(boat).len(), 1);
    // Off again across the water, onto the beach on the other side.
    next(&mut game, boat);
    game.try_move(boat, &[tile(3, 1), tile(4, 1)]).unwrap();
    let off = |y| GroupOrder::Unload {
        actor: boat,
        passenger: foot,
        at: tile(4, y),
    };
    assert_eq!(game.try_order(off(0)), Err(Reason::CannotUnload));
    game.try_order(off(2)).unwrap();
    assert_eq!(game.at(foot), tile(4, 2));
}

const FIELD: [&str; 3] = ["............"; 3];

#[test]
fn landing_takes_all_ap_and_only_an_own_free_airfield() {
    let (one, two) = (unit(4, 1), unit(4, 2));
    let ours = &[("fighter", 4, 1), ("fighter", 4, 2)];
    let mut game = base(&FIELD, &[(2, 1)], ours, &[], &[one, two]);
    assert_eq!(layer(&game, one), Layer::Air);
    assert_eq!(land(&mut game, one, &[]), Err(Reason::CannotLand));
    let way = [tile(3, 1), tile(2, 1)];
    land(&mut game, one, &way).unwrap();
    assert_eq!(layer(&game, one), Layer::Ground);
    let more = game.try_move(one, &[tile(1, 1)]);
    assert_eq!(more, Err(Reason::Finished));
    let taken = land(&mut game, two, &[tile(3, 2), tile(2, 2), tile(2, 1)]);
    assert_eq!(taken, Err(Reason::CannotLand));
    // The first move of the next turn takes off.
    next(&mut game, one);
    game.try_move(one, &[tile(1, 1)]).unwrap();
    assert_eq!(layer(&game, one), Layer::Air);
}

#[test]
fn parked_aircraft_cannot_attack_and_aircraft_fly_over_anyone() {
    let (parked, enemy) = (unit(2, 1), unit(4, 1));
    let start = &[("fighter", 2, 1)];
    let theirs = &[("helicopter", 4, 1)];
    let mut game = base(&FIELD, &[(2, 1)], start, theirs, &[parked, enemy]);
    assert_eq!(layer(&game, parked), Layer::Ground);
    let grounded = game.try_attack(parked, enemy);
    assert_eq!(grounded, Err(Reason::Attack(AttackLimit::Parked)));
    let onto = [tile(3, 1), tile(4, 1)];
    let taken = game.try_move(parked, &onto);
    assert_eq!(taken, Err(Reason::Route(RouteError::StopTaken)));
    game.try_move(parked, &[tile(3, 1), tile(4, 1), tile(5, 1)])
        .unwrap();
    game.try_attack(parked, enemy).unwrap();
}

#[test]
fn a_carrier_holds_two_aircraft_and_carries_them_along() {
    let ship = unit(4, 1);
    let planes = [unit(3, 0), unit(4, 0), unit(5, 0)];
    let ours = &[
        ("carrier", 4, 1),
        ("fighter", 3, 0),
        ("helicopter", 4, 0),
        ("fighter", 5, 0),
    ];
    let mut order = planes.to_vec();
    order.push(ship);
    let mut game = sea(&WATER, ours, &[], &order);
    land(&mut game, planes[0], &[tile(3, 1), tile(4, 1)]).unwrap();
    land(&mut game, planes[1], &[tile(4, 1)]).unwrap();
    let full = land(&mut game, planes[2], &[tile(5, 1), tile(4, 1)]);
    assert_eq!(full, Err(Reason::CannotLand));
    assert_eq!(layer(&game, planes[0]), Layer::Aboard);
    // They go where the ship goes, and nobody sees them there.
    game.try_move(ship, &[tile(5, 1), tile(6, 1)]).unwrap();
    assert_eq!(game.at(planes[0]), tile(6, 1));
    assert_eq!(game.at(planes[1]), tile(6, 1));
}

#[test]
fn bombers_are_too_big_for_a_carrier() {
    let (plane, ship) = (unit(3, 1), unit(4, 1));
    let ours = &[("bomber", 3, 1), ("carrier", 4, 1)];
    let mut game = sea(&WATER, ours, &[], &[plane, ship]);
    let big = land(&mut game, plane, &[tile(4, 1)]);
    assert_eq!(big, Err(Reason::CannotLand));
}

#[test]
fn a_sinking_carrier_takes_its_aircraft_along() {
    let (plane, ship, sub) = (unit(4, 0), unit(4, 1), unit(5, 1));
    let ours = &[("carrier", 4, 1), ("fighter", 4, 0)];
    let mut game = sea(&WATER, ours, &[("submarine", 5, 1)], &[plane, ship, sub]);
    land(&mut game, plane, &[tile(4, 1)]).unwrap();
    for _ in 0..20 {
        game.end();
        game.until(B);
        if game.members().contains(&sub) {
            shoot(&mut game, sub, ship, "torpedo").unwrap();
        }
        if game.state.actor(ship).is_none() {
            assert!(game.state.actor(plane).is_none());
            return;
        }
    }
    panic!("it never sank");
}

#[test]
fn a_stealth_fighter_is_seen_at_half_the_distance() {
    let far = sea(
        &FIELD,
        &[("stealth_fighter", 7, 1)],
        &[("infantry", 9, 1)],
        &[],
    );
    assert!(!sees(&far, B, unit(7, 1)), "2 of 3 tiles");
    let near = sea(
        &FIELD,
        &[("stealth_fighter", 8, 1)],
        &[("infantry", 9, 1)],
        &[],
    );
    assert!(sees(&near, B, unit(8, 1)));
    let plain = sea(&FIELD, &[("fighter", 7, 1)], &[("infantry", 9, 1)], &[]);
    assert!(sees(&plain, B, unit(7, 1)));
}

#[test]
fn a_transport_copter_takes_units_aboard_without_landing() {
    let (copter, foot) = (unit(3, 1), unit(4, 1));
    let ours = &[("transport_copter", 3, 1), ("infantry", 4, 1)];
    let mut game = sea(&FIELD, ours, &[], &[copter, foot]);
    let board = GroupOrder::Board {
        actor: copter,
        passenger: foot,
        craft: copter,
    };
    game.try_order(board).unwrap();
    assert_eq!(layer(&game, copter), Layer::Air);
    game.try_move(copter, &[tile(3, 0)]).unwrap();
    game.end();
    game.until(A);
    let at = tile(4, 0);
    let off = GroupOrder::Unload {
        actor: copter,
        passenger: foot,
        at,
    };
    game.try_order(off).unwrap();
    assert_eq!((game.at(foot), layer(&game, foot)), (at, Layer::Ground));
}
