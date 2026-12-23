//! Routes and their tie breaks, from docs/rules/movement.md, naval.md and transport.md.
use rules::{
    board::{Board, Layer, Spot, Tile},
    data::{BUILT_IN, Data, MovementClass, Terrain, Unit},
    numbers::Quarters,
    route::{Occupant, RouteError, Walker},
};

const fn ground(x: u8, y: u8) -> Spot {
    Spot::ground(tile(x, y))
}

const fn tile(x: u8, y: u8) -> Tile {
    Tile::new(x, y)
}

fn points(points: u32) -> Quarters {
    Quarters::from_quarters(points * 4)
}

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

/// Any unit of a class, with this allowance.
fn some(data: &Data, class: MovementClass, allowance: u32) -> Unit {
    let mut units = data.units.iter();
    let unit = units.find(|unit| unit.class == class).unwrap();
    Unit {
        movement: points(allowance),
        ..unit.clone()
    }
}

fn walker<'a>(data: &'a Data, board: &'a Board, unit: &'a Unit) -> Walker<'a> {
    Walker {
        data,
        board,
        unit,
        used: Quarters::default(),
    }
}

fn free(_: Spot) -> Occupant {
    Occupant::None
}

#[test]
fn equal_routes_prefer_fewer_turns_then_north() {
    let (data, board) = (data(), Board::filled(5, 5, Terrain::Plains));
    let routes =
        walker(&data, &board, &some(&data, MovementClass::Foot, 3)).routes(ground(2, 2), free);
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
    let routes =
        walker(&data, &board, &some(&data, MovementClass::Wheeled, 4)).routes(ground(0, 0), free);
    assert_eq!(routes[&tile(2, 0)].steps.len(), 6);
    assert_eq!(routes[&tile(2, 0)].used, points(3));
}

#[test]
fn friends_can_be_passed_and_enemies_cannot() {
    let (data, board) = (data(), Board::filled(5, 1, Terrain::Plains));
    let unit = some(&data, MovementClass::Foot, 3);
    let walker = walker(&data, &board, &unit);
    let beside = |who| {
        move |at: Spot| {
            if at == ground(1, 0) {
                who
            } else {
                Occupant::None
            }
        }
    };

    let past_friend = walker.routes(ground(0, 0), beside(Occupant::Friend));
    assert_eq!(
        past_friend.keys().copied().collect::<Vec<_>>(),
        [tile(2, 0), tile(3, 0)]
    );
    assert!(!walker.can_move(ground(0, 0), beside(Occupant::Enemy)));

    let steps = [tile(1, 0), tile(2, 0)];
    let check = |steps: &[Tile], who| walker.check(ground(0, 0), steps, beside(who));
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
    let unit = some(&data, MovementClass::Wheeled, 3);
    let mut walker = walker(&data, &board, &unit);
    let check = |walker: &Walker, steps: &[Tile]| walker.check(ground(0, 0), steps, free);
    assert_eq!(check(&walker, &[tile(1, 0)]), Ok(points(3)));
    let two = [tile(1, 0), tile(2, 0)];
    assert_eq!(check(&walker, &two), Err(RouteError::TooFar));
    walker.used = Quarters::from_quarters(1);
    assert_eq!(check(&walker, &two[..1]), Err(RouteError::TooFar));
}

#[test]
fn ground_a_class_cannot_enter_and_board_edges_stop_it() {
    let (data, board) = (data(), Board::filled(2, 1, Terrain::Mountain));
    let foot = some(&data, MovementClass::Foot, 3);
    let tank = some(&data, MovementClass::Tracked, 5);
    let [foot, tank] = [&foot, &tank].map(|unit| walker(&data, &board, unit));
    assert!(foot.can_move(ground(0, 0), free));
    assert!(!tank.can_move(ground(0, 0), free));
    assert_eq!(
        foot.check(ground(1, 0), &[tile(2, 0)], free),
        Err(RouteError::Impassable)
    );
}

/// Water with a beach on the east and grass behind it.
fn shore() -> Board {
    let row = [
        Terrain::Water,
        Terrain::Water,
        Terrain::Beach,
        Terrain::Beach,
        Terrain::Plains,
    ];
    let below = [Terrain::Water; 5];
    Board::new(5, [row, below].concat()).unwrap()
}

#[test]
fn landers_go_ashore_on_beaches_and_other_ships_do_not() {
    let (data, board) = (data(), shore());
    let sea = Spot::new(tile(0, 0), Layer::Surface);
    let go = |unit: &str, steps: &[Tile]| {
        let walker = walker(&data, &board, data.unit(unit).unwrap());
        walker.follow(sea, steps, free)
    };
    let ashore = [tile(1, 0), tile(2, 0), tile(3, 0)];
    // Water to beach costs 1, beach to beach 2.
    assert_eq!(go("lander", &ashore), Ok((ground(3, 0), points(4))));
    assert_eq!(go("gun_boat", &ashore), Err(RouteError::Impassable));
    let inland = [&ashore[..], &[tile(4, 0)]].concat();
    assert_eq!(go("lander", &inland), Err(RouteError::Impassable));
}

#[test]
fn submerged_steps_cost_twice_and_stay_under_water() {
    let (data, board) = (data(), shore());
    let submarine = data.unit("submarine").unwrap();
    let walker = walker(&data, &board, submarine);
    let step = [tile(1, 0)];
    let from = |layer| walker.follow(Spot::new(tile(0, 0), layer), &step, free);
    let at = |layer| Spot::new(tile(1, 0), layer);
    assert_eq!(from(Layer::Surface), Ok((at(Layer::Surface), points(1))));
    assert_eq!(
        from(Layer::Submerged),
        Ok((at(Layer::Submerged), points(2)))
    );
}

#[test]
fn aircraft_fly_over_everything_and_past_each_other() {
    let (data, board) = (data(), Board::filled(4, 1, Terrain::Mountain));
    let walker = walker(&data, &board, data.unit("fighter").unwrap());
    let enemy = |at: Spot| match at == Spot::new(tile(1, 0), Layer::Air) {
        true => Occupant::Enemy,
        false => Occupant::None,
    };
    let steps = [tile(1, 0), tile(2, 0)];
    // It starts parked, and the step into the air is part of the move.
    assert_eq!(walker.check(ground(0, 0), &steps, enemy), Ok(points(2)));
    let over = walker.check(ground(0, 0), &steps[..1], enemy);
    assert_eq!(over, Err(RouteError::StopTaken));
    let route = walker.route_over(ground(0, 0), tile(1, 0), enemy);
    assert_eq!(route.unwrap().steps, [tile(1, 0)], "to land there");
}
