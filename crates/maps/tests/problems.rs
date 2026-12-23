//! One map for every error and warning (10.12).
use maps::{Problem, What, built_in, check, crossroads, read, start, write};
use rules::{
    board::Tile,
    data::{BUILT_IN, Data},
};

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

/// Every error in the built-in map after these changes to its file.
fn after(changes: &[(&str, &str)]) -> Vec<Problem> {
    let mut found = all(changes);
    found.retain(Problem::is_error);
    found
}

/// The same with warnings.
fn all(changes: &[(&str, &str)]) -> Vec<Problem> {
    let mut text = write(&crossroads());
    for (from, to) in changes {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let map = read(&text).unwrap();
    let found = check(&map, &data());
    assert_eq!(
        start(&map, &data()).is_err(),
        found.iter().any(Problem::is_error)
    );
    found
}

fn at(what: What, x: u8, y: u8) -> Problem {
    let tile = Some(Tile::new(x, y));
    Problem { what, tile }
}

fn whole(what: What) -> Problem {
    Problem { what, tile: None }
}

const WEST_HQ: &str = "        (kind: \"hq\", seat: Some(1), x: 1, y: 5),\n";
const NORTH_ROW: &str = "\"............\",\n        \"...::.......\"";

fn ground(row: &str) -> (&'static str, String) {
    (NORTH_ROW, format!("\"{row}\",\n        \"...::.......\""))
}

#[test]
fn the_built_in_map_is_fine() {
    assert_eq!(after(&[]), []);
    // Its Tanks start within reach of each other, and both sides have the same army.
    let found = all(&[]);
    assert!(found.contains(&at(What::Threatened(0), 3, 2)), "{found:?}");
    assert!(!found.contains(&whole(What::Uneven)));
}

#[test]
fn every_seat_needs_exactly_one_hq() {
    assert_eq!(after(&[(WEST_HQ, "")]), [whole(What::NoHq(0))]);
    let two = format!("{WEST_HQ}        (kind: \"hq\", seat: Some(1), x: 0, y: 0),\n");
    assert_eq!(after(&[(WEST_HQ, &two)]), [at(What::ExtraHq(0), 1, 5)]);
    let nobody = format!("{WEST_HQ}        (kind: \"hq\", seat: None, x: 0, y: 0),\n");
    assert_eq!(
        after(&[(WEST_HQ, &nobody)]),
        [at(What::HqWithoutSeat, 0, 0)]
    );
}

#[test]
fn hqs_need_plains_or_road() {
    let hq = |ground: &str| {
        let (from, to) = self::ground(ground);
        after(&[(from, &to), ("x: 1, y: 5", "x: 0, y: 0")])
    };
    for row in ["............", "=..........."] {
        assert_eq!(hq(row), [], "{row}");
    }
    for symbol in "fs:bh^u".chars() {
        assert_eq!(
            hq(&format!("{symbol}...........")),
            [at(What::HqGround, 0, 0)]
        );
    }
}

#[test]
fn units_need_ground_they_can_enter() {
    let (from, to) = ground("^^..........");
    let found = after(&[
        (from, &to),
        // A Tank and an Infantry of the west on the mountains.
        ("x: 3, y: 2", "x: 0, y: 0"),
        ("x: 1, y: 3", "x: 1, y: 0"),
    ]);
    assert_eq!(found, [at(What::UnitGround("tank".into()), 0, 0)]);
}

#[test]
fn units_stand_on_no_building_of_others() {
    let kind = || "infantry".into();
    let found = after(&[("x: 1, y: 3", "x: 10, y: 6")]);
    assert_eq!(found, [at(What::UnitOnBuilding(kind()), 10, 6)]);
    assert_eq!(after(&[("x: 1, y: 3", "x: 1, y: 5")]), []);
}

#[test]
fn every_seat_needs_a_unit() {
    let mut text = write(&crossroads());
    text = text.replace("seat: 2, x", "seat: 1, x");
    let found = check(&read(&text).unwrap(), &data());
    assert_eq!(found, [whole(What::NoUnits(1))]);
}

#[test]
fn whatever_a_match_cannot_hold_yet_is_marked() {
    assert_eq!(
        after(&[("seats: 2", "seats: 3")]),
        [
            whole(What::NoHq(2)),
            whole(What::NoUnits(2)),
            whole(What::SeatsNotReady(3)),
        ]
    );
    let found = after(&[("\"tank\"", "\"battleship\"")]);
    assert_eq!(found, [at(What::UnitNotReady("battleship".into()), 3, 2)]);
}

#[test]
fn unknown_names_are_errors() {
    let (from, to) = ground("~~~~........");
    assert_eq!(after(&[(from, &to)]), [at(What::UnknownGround('~'), 0, 0)]);
    let found = after(&[("\"tank\"", "\"walker\"")]);
    assert_eq!(found, [at(What::UnknownUnit("walker".into()), 3, 2)]);
    let found = after(&[("(kind: \"hq\"", "(kind: \"moon_base\"")]);
    assert_eq!(
        found,
        [
            whole(What::NoHq(0)),
            at(What::UnknownBuilding("moon_base".into()), 1, 5),
        ]
    );
}

#[test]
fn enemies_that_start_too_close_give_a_warning() {
    // An Infantry of the west beside the east's HQ and among its units.
    let found = all(&[("x: 1, y: 3", "x: 10, y: 5")]);
    assert!(found.iter().all(|problem| !problem.is_error()));
    assert!(found.contains(&at(What::Threatened(1), 10, 6)), "{found:?}");
    assert!(found.contains(&at(What::Threatened(1), 9, 5)), "{found:?}");
    assert!(found.contains(&at(What::Threatened(0), 10, 5)), "{found:?}");
}

#[test]
fn unequal_armies_give_a_warning() {
    let found = all(&[("        (kind: \"tank\", seat: 1, x: 3, y: 8),\n", "")]);
    assert!(found.contains(&whole(What::Uneven)), "{found:?}");
}

#[test]
fn every_map_of_the_game_is_fair() {
    let data = Data::load(&BUILT_IN).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for map in built_in() {
        assert!(ids.insert(map.id().clone()), "two maps share an ID");
        let mut found = check(&map, &data);
        // The small one starts within reach on purpose.
        if map.id() == crossroads().id() {
            found.retain(Problem::is_error);
        }
        assert_eq!(found, [], "{}", map.name());

        // Turned by half or mirrored, each side has the same land and army as the other.
        let start = start(&map, &data).unwrap();
        let (right, bottom) = (map.width() - 1, map.height() - 1);
        let turned = |tile: Tile| Tile::new(right - tile.x, bottom - tile.y);
        let mirrored = |tile: Tile| Tile::new(right - tile.x, tile.y);
        let same = |other: &dyn Fn(Tile) -> Tile| {
            let [(hq, army), (other_hq, other_army)] = &start.seats[..] else {
                panic!("two seats");
            };
            let mut moved: Vec<_> = army.iter().map(|(unit, at)| (*unit, other(*at))).collect();
            let mut theirs = other_army.clone();
            moved.sort();
            theirs.sort();
            let mut land = start.board.tiles();
            land.all(|(tile, terrain)| start.board.terrain(other(tile)) == Some(terrain))
                && other(*hq) == *other_hq
                && moved == theirs
        };
        assert!(
            same(&turned) || same(&mirrored),
            "{} favors a side",
            map.name()
        );
    }
}
