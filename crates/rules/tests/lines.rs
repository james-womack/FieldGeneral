//! Sight and fire lines, concealment and cover on level ground (docs/rules/lines.md, terrain.md).
use rules::{
    board::{Board, Tile},
    combat::{AttackLimit, Body, Line, aim, cover, detects, line, sees_tile, shot, splash},
    data::{BUILT_IN, Data, Fire, Terrain},
};

fn data() -> Data {
    Data::load(&BUILT_IN).unwrap()
}

/// `f` is Forest, `^` Mountain, `h` Hill, `u` Urban, `s` Swamp and `.` Plains.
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
            _ => Terrain::Plains,
        });
    Board::new(rows[0].len() as u8, terrain.collect()).unwrap()
}

/// The line both ways, which must always agree.
fn both(rows: &[&str], from: (u8, u8), to: (u8, u8)) -> Line {
    let (data, board) = (data(), board(rows));
    let (from, to) = (Tile::new(from.0, from.1), Tile::new(to.0, to.1));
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
    let (data, board) = (data(), board(&[".ff.."]));
    let sees = |x| sees_tile(&data, &board, 9, Tile::new(0, 0), Tile::new(x, 0));
    assert_eq!([1, 2, 3, 4].map(sees), [true, true, false, false]);
    let rock = self::board(&[".^.."]);
    let sees = |x| sees_tile(&data, &rock, 9, Tile::new(0, 0), Tile::new(x, 0));
    assert_eq!([1, 2, 3].map(sees), [true, false, false]);
}

#[test]
fn trees_hide_whoever_is_not_side_by_side() {
    let (data, board) = (data(), board(&["..f", ".f."]));
    let finds = |from: (u8, u8), to: (u8, u8)| {
        let (from, to) = (Tile::new(from.0, from.1), Tile::new(to.0, to.1));
        assert!(sees_tile(&data, &board, 3, from, to));
        detects(&data, &board, 3, from, to)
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
        let target = data.unit(target).unwrap();
        let to = Tile::new(to.0, to.1);
        shot(
            &data,
            &board(rows),
            weapon,
            Body::Unit(target),
            Tile::new(0, 0),
            to,
        )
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
    let tank = data.unit("tank").unwrap();
    let from = Tile::new(0, 0);
    let to = Tile::new(mortar.range.min as u8, 0);
    let at = |ground: char| {
        let row: String = (0..=to.x)
            .map(|x| if x == to.x { ground } else { '^' })
            .collect();
        {
            let board = board(&[&row]);
            aim(&data, &board, mortar, from, to)
                .map(|()| splash(&data, &board, mortar, Body::Unit(tank), to, to))
        }
    };
    assert_eq!((at('.'), at('f'), at('h')), (Ok(25), Ok(19), Ok(25)));
    let row = board(&["f"]);
    assert_eq!(cover(&data, &row, tank, from, Fire::Indirect), 25);
}
