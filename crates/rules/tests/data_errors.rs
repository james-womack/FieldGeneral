//! Broken data files are refused with the file, the line and a clear reason (13.40).
use rules::data::{BUILT_IN, Data, Files, Names};

fn load(files: &Files) -> Result<(), String> {
    let data = Data::load(files).map_err(|error| error.to_string())?;
    Names::load(files, &data).map_err(|error| error.to_string())?;
    Ok(())
}

/// Replaces the first `old` in one file, then expects this message on the changed line.
#[track_caller]
fn refuses(file: &str, old: &str, new: &str, message: &str) {
    let mut files = BUILT_IN;
    let place = match file {
        "units.ron" => &mut files.units,
        "weapons.ron" => &mut files.weapons,
        "damage.ron" => &mut files.damage,
        "terrain.ron" => &mut files.terrain,
        "match.ron" => &mut files.match_values,
        "text/en.ron" => &mut files.text_en,
        _ => panic!("unknown file {file}"),
    };
    let start = place
        .find(old)
        .unwrap_or_else(|| panic!("{file} has no {old:?}"));
    let line = place[..start].matches('\n').count() + 1;
    let changed = place.replacen(old, new, 1);
    *place = &changed;
    let error = load(&files).expect_err("should be refused");
    println!("{error}");
    assert_eq!(error, format!("{file}:{line}: {message}"));
}

#[test]
fn built_in_files_load() {
    assert_eq!(load(&BUILT_IN), Ok(()));
}

#[test]
fn wrong_values() {
    refuses(
        "units.ron",
        "speed: 100",
        "speed: 0",
        "speed: `0` must be a whole number, 1 or more",
    );
    refuses(
        "units.ron",
        "speed: 100",
        "speed: 99.5",
        "speed: `99.5` must be a whole number, 1 or more",
    );
    refuses(
        "units.ron",
        "speed: 100",
        "speed: -1",
        "speed: `-1` must be a whole number, 1 or more",
    );
    refuses(
        "units.ron",
        "health: 100",
        "health: 4294967296",
        "health: `4294967296` must be a whole number, 1 or more",
    );
    refuses(
        "units.ron",
        "ap: 2",
        "ap: 4",
        "ap: `4` must be a whole number from 1 to 3",
    );
    refuses(
        "units.ron",
        "movement: 3",
        "movement: 3.1",
        "movement: `3.1` must be above 0 in steps of 0.25",
    );
    refuses(
        "units.ron",
        "armor: Foot",
        "armor: Structure",
        "armor: Structure is for buildings only",
    );
    refuses(
        "terrain.ron",
        "Some(1.5)",
        "Some(0.6)",
        "wheeled: `0.6` must be above 0 in steps of 0.25",
    );
    refuses(
        "terrain.ron",
        "direct: 25",
        "direct: 101",
        "direct: `101` must be a whole number from 0 to 100",
    );
    refuses(
        "damage.ron",
        "foot: 100",
        "foot: \"all\"",
        "foot: `\"all\"` must be a whole number, 0 or more",
    );
    refuses(
        "weapons.ron",
        "range: (1, 2)",
        "range: (3, 2)",
        "range: (3, 2) must start with the shorter range",
    );
    refuses(
        "weapons.ron",
        "overwatch: Some(2)",
        "overwatch: Some(3)",
        "overwatch: 3 is outside the weapon's range",
    );
}

#[test]
fn wrong_match_values() {
    refuses(
        "match.ron",
        "base_cooldown: 12",
        "base_cooldown: 0",
        "base_cooldown: `0` must be a whole number, 1 or more",
    );
    refuses(
        "match.ron",
        "(1, 2)",
        "(3, 2)",
        "unit_discount: (3, 2) must be a fraction from 0 to 1",
    );
}

fn units_error(old: &str, new: &str) -> String {
    let units = BUILT_IN.units.replacen(old, new, 1);
    let error = load(&Files {
        units: &units,
        ..BUILT_IN
    })
    .expect_err("should be refused");
    println!("{error}");
    error
}

#[test]
fn unknown_words() {
    let error = units_error("class: Foot", "class: Hover");
    assert!(
        error.starts_with("units.ron:5: class: `Hover` does not fit: "),
        "{error}"
    );
    let error = units_error("[Capture]", "[Fly]");
    assert!(
        error.starts_with("units.ron:18: abilities: `[Fly]` does not fit: "),
        "{error}"
    );
}

#[test]
fn unknown_and_missing_fields() {
    let error = units_error("speed: 100,", "speed: 100, sped: 100,");
    assert!(
        error.starts_with("units.ron:8: ") && error.contains("`sped`"),
        "{error}"
    );
    let error = units_error("        speed: 100,\n", "");
    assert!(
        error.starts_with("units.ron:18: ") && error.contains("`speed`"),
        "{error}"
    );
}

#[test]
fn broken_links() {
    refuses(
        "units.ron",
        "[\"infantry_bullets\"]",
        "[\"laser\"]",
        "weapons: \"laser\" is not in weapons.ron",
    );
    refuses(
        "weapons.ron",
        "damage_type: \"cannon\"",
        "damage_type: \"plasma\"",
        "damage_type: \"plasma\" is not in damage.ron",
    );
    refuses(
        "text/en.ron",
        "\"tank\":",
        "\"tonk\":",
        "units: \"tonk\" is not in the data files",
    );
}

#[test]
fn repeated_entries() {
    refuses(
        "units.ron",
        "id: \"engineer\"",
        "id: \"infantry\"",
        "id: \"infantry\" is already used",
    );
    refuses(
        "terrain.ron",
        "terrain: Road",
        "terrain: Plains",
        "terrain: Plains is listed twice",
    );
    refuses(
        "text/en.ron",
        "\"engineer\":",
        "\"infantry\":",
        "units: \"infantry\" is named twice",
    );
}

#[test]
fn missing_names() {
    refuses(
        "text/en.ron",
        "\"Tank\"",
        "\"\"",
        "units: \"tank\" has an empty name",
    );
    let without = BUILT_IN
        .text_en
        .replacen("        \"tank\": \"Tank\",\n", "", 1);
    let error = load(&Files {
        text_en: &without,
        ..BUILT_IN
    })
    .unwrap_err();
    assert_eq!(error, "text/en.ron:3: units: no name for \"tank\"");
}

#[test]
fn missing_terrain() {
    let start = BUILT_IN.terrain.rfind("    (\n").unwrap();
    let without = format!("{}]\n", &BUILT_IN.terrain[..start]);
    let error = load(&Files {
        terrain: &without,
        ..BUILT_IN
    })
    .unwrap_err();
    assert_eq!(error, "terrain.ron:3: terrain: Water is missing");
}
