//! Sight and fire lines, concealment and cover on level ground (docs/rules/lines.md, terrain.md).
use rules::{
    actor::{Kind, Placed},
    board::{Board, Layer, Spot, Tile},
    combat::{
        AttackLimit, Line, aim, attack_ap, cover, detects, line, open_water, sees_tile, shot,
        sonar_tiles, splash,
    },
    data::{BUILT_IN, Data, Fire, Terrain},
};

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

fn at(data: &Data, unit: &str, x: u8, y: u8, layer: Layer) -> Placed {
    Placed {
        kind: Kind::Unit(data.unit_id(unit).unwrap()),
        spot: Spot::new(Tile::new(x, y), layer),
    }
}

fn on(data: &Data, unit: &str, x: u8, y: u8) -> Placed {
    at(data, unit, x, y, Layer::Ground)
}

/// `~` is Water, `b` Beach, `f` is Forest, `^` Mountain, `h` Hill, `u` Urban, `s` Swamp and `.` Plains.
fn board(rows: &[&str]) -> Board {
    let terrain = rows
        .iter()
        .flat_map(|row| row.chars())
        .map(|symbol| match symbol {
            'f' => Terrain::Forest,
            '^' => Terrain::Mountain,
            'h' => Terrain::Hill,
            'u' => Terrain::Urban,
            's' => Terrain::Swamp,
            '~' => Terrain::Water,
            'b' => Terrain::Beach,
            _ => Terrain::Plains,
        });
    Board::new(rows[0].len() as u8, terrain.collect()).unwrap()
}

/// The line both ways, which must always agree.
fn both(rows: &[&str], from: (u8, u8), to: (u8, u8)) -> Line {
    let (data, board) = (data(), board(rows));
    let [from, to] = [from, to].map(|(x, y)| Spot::ground(Tile::new(x, y)));
    let found = line(&data, &board, from, to);
    assert_eq!(found, line(&data, &board, to, from));
    found
}

#[test]
fn trees_and_rock_count_only_between_the_ends() {
    let clear = Line::default();
    assert_eq!(both(&["f..f"], (0, 0), (3, 0)), clear);
    assert_eq!(both(&["^..^"], (0, 0), (3, 0)), clear);
    assert_eq!(both(&["fff."], (0, 0), (3, 0)).trees, 2);
    assert!(both(&[".^.."], (0, 0), (3, 0)).blocked);
    assert_eq!(both(&[".hus."], (0, 0), (4, 0)), clear);
}

#[test]
fn a_slanted_line_crosses_the_tiles_it_really_enters() {
    // From (0, 0) to (2, 1) it passes (1, 0) and (1, 1), and no corner.
    assert_eq!(both(&[".f.", "..."], (0, 0), (2, 1)).trees, 1);
    assert_eq!(both(&["...", ".f."], (0, 0), (2, 1)).trees, 1);
    assert_eq!(both(&["..f", "f.."], (0, 0), (2, 1)).trees, 0);
}

#[test]
fn corners_block_only_between_two_rocks() {
    let diagonal = |rows: &[&str]| both(rows, (0, 0), (1, 1));
    assert_eq!(diagonal(&["..", ".."]), Line::default());
    // Trees that touch only the corner do nothing.
    assert_eq!(diagonal(&[".f", "f."]), Line::default());
    for rows in [[".^", ".."], ["..", "^."], [".^", "f."]] {
        assert_eq!(
            diagonal(&rows),
            Line {
                corners: 1,
                ..Line::default()
            }
        );
    }
    assert!(diagonal(&[".^", "^."]).blocked);
    let long = both(&[".^.", "..^", "..."], (0, 0), (2, 2));
    assert_eq!((long.corners, long.blocked), (2, false));
}

#[test]
fn sight_passes_one_wood_and_ends_in_the_second() {
    let (data, board) = (data(), board(&[".ff."]));
    let sees = |x| sees_tile(&data, &board, on(&data, "infantry", 0, 0), Tile::new(x, 0));
    assert_eq!([1, 2, 3].map(sees), [true, true, false]);
    let rock = self::board(&[".^.."]);
    let sees = |x| sees_tile(&data, &rock, on(&data, "infantry", 0, 0), Tile::new(x, 0));
    assert_eq!([1, 2, 3].map(sees), [true, false, false]);
}

#[test]
fn trees_hide_whoever_is_not_side_by_side() {
    let (data, board) = (data(), board(&["..f", ".f."]));
    let finds = |from: (u8, u8), to: (u8, u8)| {
        let [from, to] = [from, to].map(|(x, y)| on(&data, "infantry", x, y));
        assert!(sees_tile(&data, &board, from, to.spot.tile));
        detects(&data, &board, from, to)
    };
    assert!(finds((1, 0), (2, 0)) && finds((2, 1), (2, 0)));
    // Two tiles away and at a corner.
    assert!(!finds((0, 0), (2, 0)) && !finds((0, 0), (1, 1)));
    assert!(finds((1, 1), (0, 0)), "someone in trees sees out");
}

#[test]
fn damage_falls_by_trees_corners_and_cover_and_rounds_once() {
    let data = data();
    let hit = |rows: &[&str], shooter: &str, target: &str, to: (u8, u8)| {
        let weapon = data.weapon(data.unit(shooter).unwrap().weapons[0]);
        let (from, to) = (on(&data, shooter, 0, 0), on(&data, target, to.0, to.1));
        shot(&data, &board(rows), weapon, from, to)
    };
    // A Tank deals 45 to a Tank and 30 to Infantry in the open.
    assert_eq!(hit(&[".."], "tank", "tank", (1, 0)), Ok(45));
    for (ground, tank, infantry) in [("f", 34, 23), ("h", 34, 23), ("s", 41, 27), ("u", 34, 15)] {
        let row = format!(".{ground}");
        assert_eq!(hit(&[&row], "tank", "tank", (1, 0)), Ok(tank), "{ground}");
        assert_eq!(
            hit(&[&row], "tank", "infantry", (1, 0)),
            Ok(infantry),
            "{ground}"
        );
    }
    assert_eq!(hit(&[".^"], "tank", "infantry", (1, 0)), Ok(15));
    // One wood between halves, and the cover of a second takes a quarter of the rest.
    assert_eq!(hit(&[".f."], "tank", "tank", (2, 0)), Ok(23));
    assert_eq!(hit(&[".ff"], "tank", "tank", (2, 0)), Ok(17));
    assert_eq!(hit(&[".^", ".."], "tank", "tank", (1, 1)), Ok(41));
    assert_eq!(
        hit(&[".^", "^."], "tank", "tank", (1, 1)),
        Err(AttackLimit::Blocked)
    );
    assert_eq!(
        hit(&[".^."], "tank", "tank", (2, 0)),
        Err(AttackLimit::Blocked)
    );
}

#[test]
fn indirect_fire_ignores_what_is_between() {
    let data = data();
    let mortar = data.weapon(data.unit("mortar").unwrap().weapons[0]);
    assert_eq!(mortar.fire, Fire::Indirect);
    let from = on(&data, "mortar", 0, 0);
    let tank = |x| on(&data, "tank", x, 0);
    let to = Tile::new(mortar.range.min as u8, 0);
    let hit = |ground: char| {
        let row: String = (0..=to.x)
            .map(|x| if x == to.x { ground } else { '^' })
            .collect();
        {
            let board = board(&[&row]);
            aim(&data, &board, mortar, from, to)
                .map(|()| splash(&data, &board, mortar, to, tank(to.x)))
        }
    };
    assert_eq!((hit('.'), hit('f'), hit('h')), (Ok(25), Ok(19), Ok(25)));
    let row = board(&["f"]);
    assert_eq!(cover(&data, &row, tank(0), Fire::Indirect), 25);
}

#[test]
fn lines_to_the_air_clear_what_is_low_under_them() {
    let (data, rows) = (data(), board(&["..^.....", "........"]));
    let sees = |to: u8| {
        let plane = at(&data, "awacs", 0, 0, Layer::Air);
        sees_tile(&data, &rows, plane, Tile::new(to, 0))
    };
    // From level 5 the line to a tile 3 away is still at 1.7 over the mountain, below its 2.
    assert!(!sees(3));
    // Farther away it is higher there.
    assert!([2, 4, 5, 7].into_iter().all(sees));
    let sam = on(&data, "sam", 0, 0);
    let missile = data.weapon(data.unit("sam").unwrap().weapons[0]);
    let low = shot(
        &data,
        &rows,
        missile,
        sam,
        at(&data, "bomber", 5, 0, Layer::Air),
    );
    assert_eq!(low, Ok(60), "2 levels over the mountain are enough");
    let near = shot(
        &data,
        &rows,
        missile,
        sam,
        at(&data, "bomber", 3, 0, Layer::Air),
    );
    assert!(
        near.is_ok(),
        "the line to the air rises faster to something near"
    );
    // Between two in the air nothing stands in the way.
    let clear = line(&data, &rows, plane(&data, 0), plane(&data, 3));
    assert_eq!(clear, Line::default());
}

fn plane(data: &Data, x: u8) -> Spot {
    at(data, "fighter", x, 0, Layer::Air).spot
}

#[test]
fn a_stealth_fighter_is_seen_at_half_sight_and_never_from_under_water() {
    let (data, open) = (data(), board(&["~~~~~~~~~~~~"]));
    let finds = |unit: &str, layer, target: &str, x| {
        let eye = at(&data, unit, 0, 0, layer);
        detects(&data, &open, eye, at(&data, target, x, 0, Layer::Air))
    };
    assert!(finds("fighter", Layer::Air, "bomber", 5));
    assert!(finds("fighter", Layer::Air, "stealth_fighter", 2));
    assert!(!finds("fighter", Layer::Air, "stealth_fighter", 3));
    assert!(finds("awacs", Layer::Air, "stealth_fighter", 5));
    assert!(!finds("submarine", Layer::Submerged, "bomber", 0));
    let parked = at(&data, "stealth_fighter", 4, 0, Layer::Ground);
    assert!(detects(
        &data,
        &open,
        at(&data, "fighter", 0, 0, Layer::Air),
        parked
    ));
}

#[test]
fn submerged_submarines_are_found_from_above_and_by_sonar_only() {
    let (data, sea) = (data(), board(&["~~~~~", "~~.~~", "~.~~~"]));
    let deep = |x, y| at(&data, "submarine", x, y, Layer::Submerged);
    for (unit, layer) in [("destroyer", Layer::Surface), ("fighter", Layer::Air)] {
        assert!(detects(
            &data,
            &sea,
            at(&data, unit, 0, 0, layer),
            deep(0, 0)
        ));
        assert!(!detects(
            &data,
            &sea,
            at(&data, unit, 1, 0, layer),
            deep(0, 0)
        ));
    }
    let found: Vec<Tile> = sonar_tiles(&data, &sea, Tile::new(1, 1)).collect();
    // Land blocks the line east, and both sides of the corner to the south-east.
    assert!(!found.contains(&Tile::new(3, 1)) && !found.contains(&Tile::new(2, 2)));
    assert!(found.contains(&Tile::new(2, 0)) && found.contains(&Tile::new(0, 2)));
    assert!(!found.contains(&Tile::new(2, 1)), "land hides no submarine");
}

#[test]
fn torpedoes_need_open_water_and_reach_a_beached_lander() {
    let data = data();
    let torpedo = data.weapon(data.unit("submarine").unwrap().weapons[0]);
    let fire = |row: &str, layer, target: Placed| {
        let from = at(&data, "submarine", 0, 0, layer);
        shot(&data, &board(&[row]), torpedo, from, target)
    };
    let ship = |x| at(&data, "gun_boat", x, 0, Layer::Surface);
    assert_eq!(fire("~~~", Layer::Submerged, ship(2)), Ok(60));
    assert_eq!(
        fire("~~~", Layer::Submerged, ship(0)),
        Ok(60),
        "right above"
    );
    assert_eq!(
        fire("~.~", Layer::Surface, ship(2)),
        Err(AttackLimit::Blocked)
    );
    let beached = at(&data, "lander", 2, 0, Layer::Ground);
    assert_eq!(fire("~~b", Layer::Submerged, beached), Ok(60));
    let tank = on(&data, "tank", 2, 0);
    assert_eq!(
        fire("~~b", Layer::Submerged, tank),
        Err(AttackLimit::WrongTarget)
    );
    assert!(open_water(
        &board(&["~~", ".~"]),
        Tile::new(0, 0),
        Tile::new(1, 1)
    ));
}

#[test]
fn weapons_hit_only_the_layers_in_their_list() {
    let (data, sea) = (data(), board(&["~~~~"]));
    let hit = |shooter: &str, weapon: usize, target: Placed| {
        let layer = match shooter {
            "tank" | "sam" => Layer::Ground,
            "helicopter" | "bomber" => Layer::Air,
            _ => Layer::Surface,
        };
        let from = at(&data, shooter, 0, 0, layer);
        let weapon = data.weapon(data.unit(shooter).unwrap().weapons[weapon]);
        shot(&data, &sea, weapon, from, target)
    };
    let sub = |layer| at(&data, "submarine", 1, 0, layer);
    let wrong = Err(AttackLimit::WrongTarget);
    // The torpedo of a Destroyer is for submarines at any depth, its cannon for all on top.
    assert_eq!(hit("destroyer", 1, sub(Layer::Submerged)), Ok(60));
    assert_eq!(hit("destroyer", 1, sub(Layer::Surface)), Ok(60));
    assert_eq!(hit("destroyer", 0, sub(Layer::Submerged)), wrong);
    assert_eq!(
        hit("destroyer", 1, at(&data, "gun_boat", 1, 0, Layer::Surface)),
        wrong
    );
    let jet = |layer| at(&data, "fighter", 1, 0, layer);
    assert_eq!(hit("tank", 0, jet(Layer::Air)), wrong);
    assert_eq!(hit("tank", 0, jet(Layer::Ground)), Ok(60), "parked");
    assert_eq!(hit("sam", 0, jet(Layer::Ground)), wrong);
    assert_eq!(hit("sam", 0, jet(Layer::Aboard)), wrong);
    let parked = on(&data, "helicopter", 0, 0);
    let gun = data.weapon(data.unit("helicopter").unwrap().weapons[1]);
    assert_eq!(
        shot(&data, &sea, gun, parked, jet(Layer::Air)),
        Err(AttackLimit::Parked)
    );
}

#[test]
fn submarine_missiles_cost_more_and_never_fall_into_the_sea() {
    let (data, coast) = (data(), board(&["~~~~~~~."]));
    let missile = data.weapon(data.unit("missile_submarine").unwrap().weapons[1]);
    let ap = |layer, left| attack_ap(&data, missile, layer, left);
    assert_eq!(
        (ap(Layer::Surface, 3), ap(Layer::Surface, 1)),
        (Some(2), None)
    );
    assert_eq!(
        (ap(Layer::Submerged, 3), ap(Layer::Submerged, 2)),
        (Some(3), None)
    );
    let aims = |layer, x| {
        let from = at(&data, "missile_submarine", 0, 0, layer);
        aim(&data, &coast, missile, from, Tile::new(x, 0))
    };
    assert_eq!(aims(Layer::Surface, 7), Ok(()));
    assert_eq!(aims(Layer::Submerged, 7), Err(AttackLimit::OutOfRange));
    assert_eq!(aims(Layer::Surface, 3), Err(AttackLimit::WrongTarget));
}
