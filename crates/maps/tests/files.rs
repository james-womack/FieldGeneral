//! Reading and writing map files, and refusing hostile ones (13.31).
use maps::{FORMAT, Ground, LARGEST, Map, MapId, ReadError, crossroads, read, text_is_fine, write};
use rules::{board::Tile, data::Terrain};

fn text() -> String {
    write(&crossroads())
}

/// The built-in file with one part changed.
fn changed(from: &str, to: &str) -> String {
    let text = text();
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

#[track_caller]
fn refused(text: &str, why: &str) {
    match read(text) {
        Err(ReadError::NotAMap(found)) => assert!(found.contains(why), "{found}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn saving_and_loading_changes_nothing() {
    let built_in = include_str!("../data/crossroads.ron");
    assert_eq!(text(), built_in);
    assert_eq!(read(built_in).unwrap(), crossroads());
    // A file that went through Windows still reads the same.
    assert_eq!(read(&built_in.replace('\n', "\r\n")).unwrap(), crossroads());
    let odd = r#"A "quoted" \ map é"#;
    let id = MapId::parse("00000000000000ff").unwrap();
    let copy = crossroads().copy(id, odd, "Somebody").unwrap();
    assert_eq!(copy.earlier(), ["Field General"]);
    assert_eq!(read(&write(&copy)).unwrap(), copy);
}

#[test]
fn unknown_names_are_kept() {
    let text = changed("............", "~...........")
        .replacen("\"tank\"", "\"walker\"", 1)
        .replacen("\"hq\"", "\"moon_base\"", 1);
    let map = read(&text).unwrap();
    assert_eq!(map.ground(Tile::new(0, 0)), Some(Ground::Unknown('~')));
    assert_eq!(write(&map), text);
}

#[test]
fn a_map_from_a_newer_game_says_so() {
    let text = "(format: 7, clouds: [(1, 2)], name: Whatever(3))";
    assert_eq!(read(text), Err(ReadError::Newer(7)));
    refused(
        &changed(&format!("format: {FORMAT}"), "format: 0"),
        "format 0",
    );
}

#[test]
fn hostile_files_are_refused() {
    assert_eq!(read(&" ".repeat(LARGEST + 1)), Err(ReadError::TooLarge));
    refused("", "line 1");
    refused("not a map", "line 1");
    refused(&"(".repeat(100_000), "line 1");
    refused(
        &format!("(format: 1, id: {}", "[".repeat(500_000)),
        "line 1",
    );
    refused(
        &changed("triggers: []", "triggers: [\"run me\"]"),
        "triggers",
    );
    refused(&changed("seats: 2,", "seats: 2, script: \"x\","), "script");
    refused(&changed("    version: 1,\n", ""), "version");
    refused(&changed("version: 1", "version: -1"), "line");
    refused(&changed("version: 1", "version: 4294967296"), "line");
}

#[test]
fn sizes_and_rows_must_fit() {
    for side in [0, 11, 97, 255] {
        refused(&changed("width: 12", &format!("width: {side}")), "size");
        refused(&changed("height: 12", &format!("height: {side}")), "size");
    }
    refused(&changed("width: 12", "width: 13"), "row 1 has 12 tiles");
    refused(&changed("height: 12", "height: 13"), "12 rows");
    refused(&changed("............", "..........."), "row 1");
    refused(&changed("............", "......é....."), "no terrain");
    refused(&changed("............", "...... ....."), "no terrain");
    refused(&changed("............", "......\\\"....."), "no terrain");
}

#[test]
fn objects_must_be_on_the_map_once() {
    refused(&changed("x: 3, y: 2", "x: 12, y: 2"), "outside");
    refused(&changed("x: 3, y: 2", "x: 255, y: 255"), "outside");
    refused(&changed("x: 3, y: 2", "x: 1, y: 3"), "two units at 1, 3");
    refused(&changed("x: 10, y: 6", "x: 1, y: 5"), "two buildings");
    for seat in ["0", "3", "255"] {
        refused(
            &changed("seat: 1, x: 3", &format!("seat: {seat}, x: 3")),
            "seat",
        );
        refused(&changed("Some(1)", &format!("Some({seat})")), "seat");
    }
    refused(&changed("seats: 2", "seats: 1"), "1 seats");
    refused(&changed("seats: 2", "seats: 9"), "9 seats");
}

#[test]
fn names_are_short_plain_text_and_never_a_path() {
    for id in [
        "",
        "../../../../etc",
        "C405500AD5000001",
        "c405500ad500000",
        "c405500ad500000/",
    ] {
        refused(&changed("c405500ad5000001", id), "ID");
    }
    let long = "x".repeat(33);
    for name in [
        "",
        " x",
        "a\\nb",
        "\\u{202e}abc",
        "a\\u{200b}b",
        long.as_str(),
    ] {
        refused(&changed("\"Crossroads\"", &format!("\"{name}\"")), "name");
        refused(
            &changed("\"Field General\"", &format!("\"{name}\"")),
            "name",
        );
        refused(
            &changed("earlier: []", &format!("earlier: [\"{name}\"]")),
            "name",
        );
    }
    refused(
        &changed(
            "earlier: []",
            &format!("earlier: [{}]", "\"x\",".repeat(17)),
        ),
        "makers",
    );
    for kind in ["", "../tank", "Tank", "tank tank"] {
        refused(&changed("\"tank\"", &format!("\"{kind}\"")), "name");
    }
    assert!(text_is_fine("Zürich, 1945!") && !text_is_fine("a\tb"));
}

/// Damaged files of every sort give an error or a whole map, and never stop the game.
#[test]
fn random_damage_never_stops_the_reader() {
    let good = text().into_bytes();
    let mut number = 1_u64;
    let mut draw = |end: usize| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (number >> 33) as usize % end
    };
    let mut read_well = 0;
    for _ in 0..20_000 {
        let mut bytes = good.clone();
        for _ in 0..1 + draw(4) {
            let at = draw(bytes.len().max(1));
            if bytes.is_empty() {
                break;
            }
            match draw(4) {
                0 => bytes[at] = draw(128) as u8,
                1 => drop(bytes.remove(at)),
                2 => bytes.insert(at, b"()[]\",:0.9-"[draw(11)]),
                _ => bytes.truncate(at + 1),
            }
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok(map) = read(&text) {
            assert_eq!(read(&write(&map)).unwrap(), map);
            read_well += 1;
        }
    }
    assert!(read_well > 500, "{read_well}");
}

#[test]
fn new_maps_keep_the_limits() {
    let id = || MapId::parse("0123456789abcdef").unwrap();
    assert!(Map::new(id(), "A", "B", 11, 12).is_none());
    assert!(Map::new(id(), "A", "B", 12, 97).is_none());
    assert!(Map::new(id(), "", "B", 12, 12).is_none());
    let largest = Map::new(id(), "A", "B", 96, 96).unwrap();
    assert_eq!(largest.terrain(Tile::new(95, 95)), Some(Terrain::Plains));
    assert_eq!(largest.terrain(Tile::new(96, 0)), None);
    assert!(write(&largest).len() < LARGEST / 2);
}
