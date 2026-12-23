//! One map for every error and warning (10.12).
use std::collections::BTreeSet;

use maps::{OIL_WELL, Problem, Side, What, built_in, check, crossroads, read, start, write};
use rules::{
    board::Tile,
    data::{BUILT_IN, Building, Data},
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
            [at(What::BuildingGround("hq".into()), 0, 0)]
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

/// One more building in the file.
fn site(kind: &str, seat: &str, x: u8, y: u8) -> String {
    format!("{WEST_HQ}        (kind: \"{kind}\", seat: {seat}, x: {x}, y: {y}),\n")
}

#[test]
fn every_building_needs_plains_or_road_and_wells_open_land() {
    let (from, to) = ground("f^:.........");
    for (kind, x, wrong) in [
        ("city", 0, Some(What::BuildingGround("city".into()))),
        ("city", 2, Some(What::BuildingGround("city".into()))),
        ("city", 3, None),
        (OIL_WELL, 0, Some(What::WellGround)),
        (OIL_WELL, 1, Some(What::WellGround)),
        (OIL_WELL, 2, None),
    ] {
        let more = site(kind, "None", x, 0);
        let expected: Vec<_> = wrong.map(|what| at(what, x, 0)).into_iter().collect();
        assert_eq!(
            after(&[(from, &to), (WEST_HQ, &more)]),
            expected,
            "{kind} {x}"
        );
    }
    let owned = after(&[(WEST_HQ, &site(OIL_WELL, "Some(1)", 5, 0))]);
    assert_eq!(owned, [at(What::WellWithSeat, 5, 0)]);
}

#[test]
fn producers_need_a_way_out() {
    // Mountains stop vehicles but not foot units.
    let (from, to) = ground(".^..........");
    let row = ("\"...::.......\"", "\"^..::.......\"");
    let found = after(&[
        (from, &to),
        row,
        (WEST_HQ, &site("factory", "Some(1)", 0, 0)),
    ]);
    assert_eq!(found, [at(What::Shut("factory".into()), 0, 0)]);
    let found = all(&[(from, &to), (WEST_HQ, &site("factory", "Some(1)", 0, 0))]);
    let narrow = at(What::OneExit("factory".into()), 0, 0);
    assert!(found.contains(&narrow), "{found:?}");
    assert_eq!(
        after(&[(from, &to), row, (WEST_HQ, &site("factory", "None", 0, 0))]),
        []
    );
}

#[test]
fn a_seat_may_start_with_an_hq_alone() {
    let text = write(&crossroads());
    let lines = text.lines().filter(|line| !line.contains("seat: 2, x"));
    let text: Vec<&str> = lines.collect();
    let map = read(&text.join("\n")).unwrap();
    assert!(!check(&map, &data()).iter().any(Problem::is_error));
}

#[test]
fn an_army_needs_enough_supply() {
    let mut units = String::new();
    // A dozen Tanks of 4 supply each against 24.
    for x in 0..12 {
        units.push_str(&format!(
            "        (kind: \"tank\", seat: 1, x: {x}, y: 0),\n"
        ));
    }
    let found = after(&[("    units: [\n", &format!("    units: [\n{units}"))]);
    assert_eq!(found, [whole(What::Supply(0))]);
}

#[test]
fn every_seat_needs_an_hq() {
    assert_eq!(after(&[("seats: 2", "seats: 3")]), [whole(What::NoHq(2))]);
}

#[test]
fn unknown_names_are_errors() {
    let (from, to) = ground("????........");
    assert_eq!(after(&[(from, &to)]), [at(What::UnknownGround('?'), 0, 0)]);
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
    let mut ids = BTreeSet::new();
    for map in built_in() {
        assert!(ids.insert(map.id().clone()), "two maps share an ID");
        let mut found = check(&map, &data);
        // The small one starts within reach on purpose.
        if map.id() == crossroads().id() {
            found.retain(Problem::is_error);
        }
        // Islands need ships or aircraft, and that is what this map is about.
        if map.name() == "Island Chain" {
            found.retain(|problem| problem.what != What::NoLandRoute);
        }
        assert_eq!(found, [], "{}", map.name());

        // The random generator made these, whose own tests compare every part.
        if map.seats() > 2 {
            continue;
        }
        // Turned by half or mirrored, each side has the same land and army as the other.
        let start = start(&map, &data).unwrap();
        let (right, bottom) = (map.width() - 1, map.height() - 1);
        let turned = |tile: Tile| Tile::new(right - tile.x, bottom - tile.y);
        let mirrored = |tile: Tile| Tile::new(right - tile.x, tile.y);
        let same = |other: &dyn Fn(Tile) -> Tile| {
            let [mine, theirs] = &start.seats[..] else {
                panic!("two seats");
            };
            let units = |side: &Side, place: &dyn Fn(Tile) -> Tile| {
                let units = side.units.iter().map(|&(unit, at)| (unit, place(at)));
                units.collect::<BTreeSet<_>>()
            };
            let sites = |sites: &[(Building, Tile)], place: &dyn Fn(Tile) -> Tile| {
                let sites = sites.iter().map(|&(site, at)| (site, place(at)));
                sites.collect::<BTreeSet<_>>()
            };
            let stay = |tile| tile;
            let wells = start.board.wells();
            let mut land = start.board.tiles();
            land.all(|(tile, terrain)| start.board.terrain(other(tile)) == Some(terrain))
                && other(mine.hq) == theirs.hq
                && units(mine, other) == units(theirs, &stay)
                && sites(&mine.buildings, other) == sites(&theirs.buildings, &stay)
                && sites(&start.neutral, other) == sites(&start.neutral, &stay)
                && wells.iter().all(|&tile| wells.contains(&other(tile)))
        };
        assert!(
            same(&turned) || same(&mirrored),
            "{} favors a side",
            map.name()
        );
    }
}
