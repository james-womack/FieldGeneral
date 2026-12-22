//! Ground routes and their tie breaks, from docs/rules/movement.md.
use rules::{
    board::{Board, Tile},
    data::{BUILT_IN, Data, MovementClass, Terrain},
    numbers::Quarters,
    route::{Occupant, RouteError, Walker},
};

const fn tile(x: u8, y: u8) -> Tile {
    Tile::new(x, y)
}

fn points(points: u32) -> Quarters {
    Quarters::from_quarters(points * 4)
}

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

fn walker<'a>(data: &'a Data, board: &'a Board, class: MovementClass, points_: u32) -> Walker<'a> {
    Walker {
        data,
        board,
        class,
        allowance: points(points_),
        used: Quarters::default(),
    }
}

fn free(_: Tile) -> Occupant {
    Occupant::None
}

#[test]
fn equal_routes_prefer_fewer_turns_then_north() {
    let (data, board) = (data(), Board::filled(5, 5, Terrain::Plains));
    let routes = walker(&data, &board, MovementClass::Foot, 3).routes(tile(2, 2), free);
    assert_eq!(routes.len(), 20, "a diamond of 3, cut by the board");
    // Two ways with one turn each, and north comes before east.
    assert_eq!(
        routes[&tile(3, 0)].steps,
        [tile(2, 1), tile(2, 0), tile(3, 0)]
    );
    assert_eq!(routes[&tile(3, 0)].used, points(3));
}

#[test]
fn cheaper_ground_beats_fewer_steps() {
    let data = data();
    // A road around the forest: 0.5 for each step on wheels against 3.
    let mut terrain = vec![Terrain::Road; 9];
    terrain[1] = Terrain::Forest;
    terrain[4] = Terrain::Forest;
    let board = Board::new(3, terrain).unwrap();
    let routes = walker(&data, &board, MovementClass::Wheeled, 4).routes(tile(0, 0), free);
    assert_eq!(routes[&tile(2, 0)].steps.len(), 6);
    assert_eq!(routes[&tile(2, 0)].used, points(3));
}

#[test]
fn friends_can_be_passed_and_enemies_cannot() {
    let (data, board) = (data(), Board::filled(5, 1, Terrain::Plains));
    let walker = walker(&data, &board, MovementClass::Foot, 3);
    let beside = |who| {
        move |at: Tile| {
            if at == tile(1, 0) {
                who
            } else {
                Occupant::None
            }
        }
    };

    let past_friend = walker.routes(tile(0, 0), beside(Occupant::Friend));
    assert_eq!(
        past_friend.keys().copied().collect::<Vec<_>>(),
        [tile(2, 0), tile(3, 0)]
    );
    assert!(!walker.can_move(tile(0, 0), beside(Occupant::Enemy)));

    let steps = [tile(1, 0), tile(2, 0)];
    let check = |steps: &[Tile], who| walker.check(tile(0, 0), steps, beside(who));
    assert_eq!(check(&steps, Occupant::Friend), Ok(points(2)));
    assert_eq!(
        check(&steps[..1], Occupant::Friend),
        Err(RouteError::StopTaken)
    );
    assert_eq!(
        check(&steps, Occupant::Enemy),
        Err(RouteError::EnemyInTheWay)
    );
    assert_eq!(check(&[], Occupant::None), Err(RouteError::Empty));
    assert_eq!(check(&[tile(2, 0)], Occupant::None), Err(RouteError::Gap));
}

#[test]
fn an_untouched_allowance_pays_for_one_costly_step() {
    let (data, board) = (data(), Board::filled(3, 1, Terrain::Swamp));
    let mut walker = walker(&data, &board, MovementClass::Wheeled, 3);
    let check = |walker: &Walker, steps: &[Tile]| walker.check(tile(0, 0), steps, free);
    assert_eq!(check(&walker, &[tile(1, 0)]), Ok(points(3)));
    let two = [tile(1, 0), tile(2, 0)];
    assert_eq!(check(&walker, &two), Err(RouteError::TooFar));
    walker.used = Quarters::from_quarters(1);
    assert_eq!(check(&walker, &two[..1]), Err(RouteError::TooFar));
}

#[test]
fn ground_a_class_cannot_enter_and_board_edges_stop_it() {
    let (data, board) = (data(), Board::filled(2, 1, Terrain::Mountain));
    let foot = walker(&data, &board, MovementClass::Foot, 3);
    let tank = walker(&data, &board, MovementClass::Tracked, 5);
    assert!(foot.can_move(tile(0, 0), free));
    assert!(!tank.can_move(tile(0, 0), free));
    assert_eq!(
        foot.check(tile(1, 0), &[tile(2, 0)], free),
        Err(RouteError::Impassable)
    );
}
