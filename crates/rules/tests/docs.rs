//! Compares the data files with the tables in `docs/rules`. Both change together (13.40).
use std::{collections::BTreeMap, fs, path::Path};

use rules::{
    data::{
        Ability::*, Armor, BUILT_IN, Building, Cover, Data, Fire, MovementClass, Names, Producer,
        Target, Terrain, Tier, Unit, Weapon,
    },
    numbers::{Fraction, Quarters, delay, round_damage},
};

type Table = Vec<Vec<String>>;

fn doc(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs")
        .join(name);
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    plain(&text.replace("\r\n", "\n"))
}

/// Replaces every `[text](link)` with its text.
fn plain(text: &str) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some(middle) = rest.find("](") {
        let start = rest[..middle].rfind('[').expect("a link has a start");
        let end = middle + rest[middle..].find(')').expect("a link has an end");
        result.push_str(&rest[..start]);
        result.push_str(&rest[start + 1..middle]);
        rest = &rest[end + 1..];
    }
    result + rest
}

/// The rows below every table with exactly these column titles.
fn table(doc: &str, titles: &str) -> Table {
    let mut rows = Table::new();
    let mut inside = false;
    for line in doc.lines() {
        if !line.starts_with('|') {
            inside = false;
        } else if line == titles {
            inside = true;
        } else if inside && !line.starts_with("| ---") {
            let cells = line.trim_matches('|').split('|');
            rows.push(cells.map(|cell| cell.trim().to_owned()).collect());
        }
    }
    assert!(!rows.is_empty(), "no table with the columns {titles}");
    rows
}

#[track_caller]
fn states(doc: &str, sentence: &str) {
    assert!(
        doc.contains(sentence),
        "the rules no longer say: {sentence}"
    );
}

struct Loaded {
    data: Data,
    names: Names,
}

impl Loaded {
    fn new() -> Self {
        let data = Data::load(&BUILT_IN).unwrap_or_else(|error| panic!("{error}"));
        let names = Names::load(&BUILT_IN, &data).unwrap_or_else(|error| panic!("{error}"));
        Self { data, names }
    }

    fn unit(&self, name: &str) -> &Unit {
        let index = self.names.units.iter().position(|other| other == name);
        &self.data.units[index.unwrap_or_else(|| panic!("no unit named {name}"))]
    }

    fn weapons(&self, name: &str) -> Vec<&Weapon> {
        self.unit(name)
            .weapons
            .iter()
            .map(|&id| self.data.weapon(id))
            .collect()
    }

    fn type_name(&self, weapon: &Weapon) -> &str {
        &self.names.damage_types[weapon.damage_type.0]
    }

    /// Names of the units that pass a test, in roster order.
    fn named(&self, test: impl Fn(&Unit) -> bool) -> Vec<&str> {
        let units = self.data.units.iter().zip(&self.names.units);
        units
            .filter(|(unit, _)| test(unit))
            .map(|(_, name)| name.as_str())
            .collect()
    }

    /// Every unit appears once in these table rows.
    #[track_caller]
    fn covers_all<'a>(&self, listed: impl Iterator<Item = &'a str>) {
        let mut listed: Vec<&str> = listed.collect();
        let mut all: Vec<&str> = self.names.units.iter().map(String::as_str).collect();
        listed.sort();
        all.sort();
        assert_eq!(listed, all);
    }
}

fn number(text: &str) -> u32 {
    text.parse()
        .unwrap_or_else(|_| panic!("{text:?} is not a number"))
}

fn tier(text: &str) -> Tier {
    match text {
        "Basic" => Tier::Basic,
        "Advanced" => Tier::Advanced,
        _ => panic!("unknown tier {text}"),
    }
}

fn producers(text: &str) -> Vec<Producer> {
    text.split(", ")
        .map(|name| match name {
            "HQ" => Producer::Hq,
            "Barracks" => Producer::Barracks,
            "Factory" => Producer::Factory,
            "Airfield" => Producer::Airfield,
            "Naval yard" => Producer::NavalYard,
            _ => panic!("unknown producer {name}"),
        })
        .collect()
}

#[test]
fn roster_producers_and_tiers() {
    let loaded = Loaded::new();
    let roster = doc("rules/roster.md");
    let ground = table(&roster, "| Producer | Unit | Tier | Role |");
    let other = table(&roster, "| Unit | Tier | Role |");
    loaded.covers_all(
        ground
            .iter()
            .map(|row| &*row[1])
            .chain(other.iter().map(|row| &*row[0])),
    );
    for row in &ground {
        assert_eq!(
            loaded.unit(&row[1]).producers,
            producers(&row[0]),
            "{}",
            row[1]
        );
        assert_eq!(loaded.unit(&row[1]).tier, tier(&row[2]), "{}", row[1]);
    }
    for row in &other {
        assert_eq!(loaded.unit(&row[0]).tier, tier(&row[1]), "{}", row[0]);
    }
}

#[test]
fn roster_movement_and_tempo_8_8() {
    let loaded = Loaded::new();
    let rows = table(
        &doc("rules/roster.md"),
        "| Class | Unit | Movement | Speed | Delay |",
    );
    loaded.covers_all(rows.iter().map(|row| &*row[1]));
    for row in &rows {
        let unit = loaded.unit(&row[1]);
        assert_eq!(format!("{:?}", unit.class), row[0], "{}", row[1]);
        assert_eq!(Some(unit.movement), Quarters::parse(&row[2]), "{}", row[1]);
        assert_eq!(unit.speed, number(&row[3]), "{}", row[1]);
        let full = delay(12, unit.speed, Fraction::new(1, 2), 0, unit.ap);
        assert_eq!(full, number(&row[4]), "{}", row[1]);
    }
}

#[test]
fn roster_sight_8_9() {
    let loaded = Loaded::new();
    let rows = table(
        &doc("rules/roster.md"),
        "| Class | Unit | Sight | Against stealth |",
    );
    loaded.covers_all(rows.iter().map(|row| &*row[1]));
    for row in &rows {
        let sight = loaded.unit(&row[1]).sight;
        assert_eq!(sight, number(&row[2]), "{}", row[1]);
        assert_eq!((sight / 2).max(1), number(&row[3]), "{}", row[1]);
    }
}

#[test]
fn roster_weapons_and_health_8_11() {
    let loaded = Loaded::new();
    let titles = "| Unit | Health | Weapon | Base | Range | Blast | Targets |";
    let mut expected: BTreeMap<String, Table> = BTreeMap::new();
    let mut last = String::new();
    for row in table(&doc("rules/roster.md"), titles) {
        let unarmed = row[2] == "Unarmed";
        if !row[0].is_empty() {
            last = row[0].split(", ").last().unwrap().to_owned();
            for name in row[0].split(", ") {
                assert_eq!(loaded.unit(name).health, number(&row[1]), "{name}");
                assert!(
                    expected.insert(name.to_owned(), Table::new()).is_none(),
                    "{name} twice"
                );
            }
        }
        if !unarmed {
            expected.get_mut(&last).unwrap().push(row[2..].to_vec());
        }
    }
    loaded.covers_all(expected.keys().map(String::as_str));
    for (name, rows) in &expected {
        let written: Table = loaded
            .weapons(name)
            .into_iter()
            .map(|weapon| row_of(&loaded, weapon))
            .collect();
        assert_eq!(&written, rows, "{name}");
    }
}

/// Writes a weapon the way the roster does.
fn row_of(loaded: &Loaded, weapon: &Weapon) -> Vec<String> {
    let mut range = format!("{}–{}", weapon.range.min, weapon.range.max);
    if let Some(submerged) = weapon.submerged_range {
        range += &format!(" surfaced, {}–{} submerged,", submerged.min, submerged.max);
    }
    if weapon.fire == Fire::Indirect {
        range += " indirect";
    }
    let targets: Vec<&str> = weapon
        .targets
        .iter()
        .map(|target| match target {
            Target::Ground => "ground",
            Target::Surface => "surface",
            Target::Air => "air",
            Target::Submerged => "submerged",
            Target::Submarine => "submarines in either state",
        })
        .collect();
    let mut targets = targets.join(", ");
    targets[..1].make_ascii_uppercase();
    vec![
        loaded.type_name(weapon).to_owned(),
        weapon.base.to_string(),
        range,
        weapon
            .blast
            .map_or("—".to_owned(), |blast| blast.to_string()),
        targets,
    ]
}

#[test]
fn roster_prices_8_14() {
    let loaded = Loaded::new();
    let rows = table(
        &doc("rules/roster.md"),
        "| Producer | Unit | Price | Supply | Ticks |",
    );
    loaded.covers_all(rows.iter().map(|row| &*row[1]));
    for row in &rows {
        let unit = loaded.unit(&row[1]);
        assert_eq!(unit.producers, producers(&row[0]), "{}", row[1]);
        assert_eq!(unit.price, number(&row[2]), "{}", row[1]);
        assert_eq!(unit.supply, number(&row[3]), "{}", row[1]);
        // HQs build at half speed (10.3), a building value that comes with `buildings.ron`.
        let ticks = match unit.producers.contains(&Producer::Hq) {
            true => format!("{}, or {} at an HQ", unit.build_ticks, unit.build_ticks * 2),
            false => unit.build_ticks.to_string(),
        };
        assert_eq!(ticks, row[4], "{}", row[1]);
    }
}

#[test]
fn action_points() {
    let loaded = Loaded::new();
    let rows = table(
        &doc("rules/activation.md"),
        "| Domain | 1 AP | 2 AP | 3 AP |",
    );
    let mut listed = Vec::new();
    for row in &rows {
        for (ap, cell) in (1..).zip(&row[1..]) {
            for name in cell.split(", ").filter(|name| *name != "—") {
                assert_eq!(loaded.unit(name).ap, ap, "{name}");
                listed.push(name);
            }
        }
    }
    loaded.covers_all(listed.into_iter());
}

#[test]
fn damage_types_8_10() {
    let loaded = Loaded::new();
    let titles =
        "| Damage type | Foot | Light vehicle | Heavy armor | Aircraft | Vessel | Structure |";
    let written: Table = loaded
        .data
        .damage_types
        .iter()
        .zip(&loaded.names.damage_types)
        .map(|(kind, name)| {
            let armors = [
                Armor::Foot,
                Armor::LightVehicle,
                Armor::HeavyArmor,
                Armor::Aircraft,
                Armor::Vessel,
                Armor::Structure,
            ];
            let percents = armors.iter().map(|&armor| kind.percent(armor).to_string());
            std::iter::once(name.clone()).chain(percents).collect()
        })
        .collect();
    assert_eq!(written, table(&doc("rules/combat.md"), titles));
}

#[test]
fn match_values() {
    let values = Loaded::new().data.match_values;
    let scheduling = doc("rules/scheduling.md");
    states(
        &scheduling,
        "**Provisional** unit maximum 50%. Units use base cooldown 12",
    );
    states(
        &scheduling,
        "All buildings use speed 100, base cooldown 12 and maximum discount ⅓. With 2 AP",
    );
    states(&scheduling, "no playable group for 24 ticks");
    states(&doc("rules/lines.md"), "ground observers with base sight 1");
    assert_eq!(values.base_cooldown, 12);
    assert_eq!(values.unit_discount, Fraction::new(1, 2));
    assert_eq!(values.building_discount, Fraction::new(1, 3));
    assert_eq!((values.building_speed, values.building_ap), (100, 2));
    assert_eq!((values.building_sight, values.rest_limit), (1, 24));
}

#[test]
fn building_prices_and_effects() {
    let Loaded { data, names } = &Loaded::new();
    let doc = doc("rules/buildings.md");
    states(&doc, "One step is 200");
    let rows = table(&doc, "| Multiple | Purchase |");
    let mut priced = Vec::new();
    for row in &rows {
        let price = number(&row[0]) * 200;
        let listed = row[1].to_lowercase();
        for (building, name) in Building::ALL.into_iter().zip(&names.buildings) {
            if listed.contains(&name.to_lowercase()) {
                assert_eq!(data.building(building).price, Some(price), "{name}");
                priced.push(building);
            }
        }
        if listed.contains("producer upgrade") {
            assert_eq!(data.match_values.upgrade_price, price);
        }
    }
    priced.sort();
    let mut all: Vec<_> = Building::ALL
        .into_iter()
        .filter(|it| *it != Building::Hq)
        .collect();
    all.sort();
    assert_eq!(priced, all, "every building but the HQ has one price");
    assert_eq!(data.building(Building::Hq).price, None);
    let pays = |building| data.building(building).income;
    assert_eq!((pays(Building::Hq), pays(Building::Refinery)), (150, 100));
    let economy = self::doc("rules/economy.md");
    let well = data.match_values.oil_well_income;
    for (name, value, each) in [
        ("Starting funds", data.match_values.starting_money, ""),
        ("HQ payment", pays(Building::Hq), " per activation"),
        (
            "Refinery payment",
            pays(Building::Refinery),
            " per activation",
        ),
        ("Oil Well payment", well, " per holder activation"),
    ] {
        states(&economy, &format!("| {name} | {value}{each} |"));
    }
    let supply = self::doc("rules/supply.md");
    let values = data.match_values;
    states(
        &supply,
        &format!("start at {} supply per player", values.base_supply),
    );
    states(&supply, &format!("up to {} total", values.largest_supply));
    assert_eq!(data.building(Building::City).supply, 12);
    states(
        &self::doc("rules/health.md"),
        "Restore 20 HP for the first AP plus 10 per extra AP",
    );
    assert_eq!(values.repair, (20, 10));
    states(&self::doc("rules/lines.md"), "a provisional 5-tile diamond");
    assert_eq!(values.radar_radius, 5);
    let naval = self::doc("rules/naval.md");
    states(
        &naval,
        "Only the Destroyer, Submarine and Missile Submarine have sonar",
    );
    states(&naval, "Deliberate scan costs 2 AP");
    states(&naval, "**Provisional** radius 4");
    assert_eq!((values.sonar_ap, values.sonar_radius), (2, 4));
    states(&naval, "Dive for 2 AP or surface for 1 AP");
    assert_eq!((values.dive_ap, values.surface_ap), (2, 1));
    states(&naval, "| Surfaced | 2 | Longer |");
    states(
        &naval,
        "| Submerged | All remaining, minimum 3 | Slightly shorter |",
    );
    assert_eq!(values.missile_ap, (2, 3));
    let points = Quarters::from_quarters;
    assert_eq!(
        (values.sail_cost, values.submerged_cost),
        (points(4), points(8))
    );
    states(&self::doc("rules/transport.md"), "| Beach ↔ beach | 2 |");
    assert_eq!(values.beach_cost, points(8));
    states(
        &self::doc("rules/aircraft.md"),
        "One movement point per orthogonal step",
    );
    assert_eq!(values.fly_cost, points(4));
    states(
        &self::doc("rules/lines.md"),
        "All airborne units stay at +5",
    );
    assert_eq!(values.flight_level, 5);
    states(&doc, "start at 200 HP");
    assert_eq!(data.match_values.building_health, 200);
    states(&doc, "takes 20 ticks instead of 10");
    assert_eq!(data.match_values.hq_build_factor, 2);
}

#[test]
fn armor_classes() {
    let loaded = Loaded::new();
    states(
        &doc("rules/combat.md"),
        "**Heavy armor** Tank, Battle Tank and Howitzer. **Light vehicle** all other ground vehicles. \
         **Aircraft** in flight or parked. **Vessel** ships and submarines.",
    );
    let heavy = ["Tank", "Battle Tank", "Howitzer"];
    for (unit, name) in loaded.data.units.iter().zip(&loaded.names.units) {
        let armor = match unit.class {
            MovementClass::Foot => Armor::Foot,
            MovementClass::Air => Armor::Aircraft,
            MovementClass::Sea => Armor::Vessel,
            _ if heavy.contains(&name.as_str()) => Armor::HeavyArmor,
            _ => Armor::LightVehicle,
        };
        assert_eq!(unit.armor, armor, "{name}");
    }
}

#[test]
fn overwatch_ranges_8_12() {
    let loaded = Loaded::new();
    let overwatch = doc("rules/overwatch.md");
    let missiles_only = ", air-defense missiles only (**F12**)";
    states(&overwatch, &format!("| Cruiser{missiles_only} |"));
    let mut expected = BTreeMap::new();
    for row in table(&overwatch, "| Unit | Range |") {
        let shorter = row[1]
            .split_once(", reduced from ")
            .map(|(now, full)| (number(now), number(full)));
        assert!(
            shorter.is_some() || row[1] == "Normal",
            "unknown range {}",
            row[1]
        );
        for name in row[0].replace(missiles_only, "").split(", ") {
            expected.insert(name.to_owned(), shorter);
        }
    }

    for name in &loaded.names.units {
        for weapon in loaded.weapons(name) {
            let unused = name == "Cruiser" && loaded.type_name(weapon) != "Air-defense missile";
            let range = match expected.get(name) {
                Some(_) if unused => None,
                Some(Some((now, full))) => {
                    assert_eq!(weapon.range.max, *full, "{name}");
                    Some(*now)
                }
                Some(None) => Some(weapon.range.max),
                None => None,
            };
            assert_eq!(weapon.overwatch, range, "{name}");
        }
        expected.remove(name);
    }
    assert!(expected.is_empty(), "not in the data files: {expected:?}");
}

#[test]
fn terrain_costs_and_cover() {
    let loaded = Loaded::new();
    let titles = "| Terrain | Foot | Wheeled | Tracked | Occupant reduction, direct / indirect |";
    let mut listed = 0;
    for row in table(&doc("rules/terrain.md"), titles) {
        for name in row[0].split(" or ") {
            let index = loaded
                .names
                .terrain
                .iter()
                .position(|other| other.eq_ignore_ascii_case(name));
            let index = index.unwrap_or_else(|| panic!("no terrain named {name}"));
            let values = &loaded.data.terrain[index];
            assert_eq!(values.terrain, Terrain::ALL[index]);
            let cost = |text: &str| (text != "—").then(|| Quarters::parse(text).expect("a cost"));
            assert_eq!(values.foot, cost(&row[1]), "{name}");
            assert_eq!(values.wheeled, cost(&row[2]), "{name}");
            assert_eq!(values.tracked, cost(&row[3]), "{name}");
            let urban = "Provisional 50% / 50% foot, 25% / 25% wheeled, tracked and permitted parked aircraft";
            let (foot, other) = match row[4] == urban {
                true => (cover("50% / 50%"), cover("25% / 25%")),
                false => (cover(&row[4]), cover(&row[4])),
            };
            assert_eq!(
                (values.foot_cover, values.other_cover),
                (foot, other),
                "{name}"
            );
            listed += 1;
        }
    }
    // Water is for vessels only.
    let water = loaded.data.terrain(Terrain::Water);
    assert_eq!(
        (water.foot, water.wheeled, water.tracked),
        (None, None, None)
    );
    assert_eq!(listed + 1, Terrain::ALL.len());
}

fn cover(text: &str) -> Cover {
    let (direct, indirect) = text.split_once(" / ").expect("direct / indirect");
    let percent = |text: &str| number(text.trim_end_matches('%'));
    Cover {
        direct: percent(direct),
        indirect: percent(indirect),
    }
}

#[test]
fn terrain_lines_and_concealment() {
    let loaded = Loaded::new();
    let lines = doc("rules/lines.md");
    states(
        &lines,
        "| Mountain with less than 2 levels clearance above its ground |",
    );
    states(&lines, "| Forest with less than 1 level clearance |");
    states(&lines, "Seeing forest does not reveal ground occupants.");
    states(
        &doc("rules/terrain.md"),
        "all except forest and mountain are open for sight and fire",
    );
    for values in &loaded.data.terrain {
        let clearance = match values.terrain {
            Terrain::Mountain => 2,
            Terrain::Forest => 1,
            _ => 0,
        };
        assert_eq!(values.line_clearance, clearance, "{:?}", values.terrain);
        assert_eq!(
            values.conceals,
            values.terrain == Terrain::Forest,
            "{:?}",
            values.terrain
        );
    }
}

#[test]
fn abilities() {
    let loaded = Loaded::new();
    let with = |ability| loaded.named(|unit| unit.abilities.contains(&ability));
    let carry = |foot, vehicles, mixed| {
        with(Carry {
            foot,
            vehicles,
            mixed,
        })
    };

    states(&doc("rules/roster.md"), "Any foot unit can capture.");
    assert_eq!(
        with(Capture),
        loaded.named(|unit| unit.class == MovementClass::Foot)
    );

    states(&doc("rules/buildings.md"), "**7.9** Only the Engineer");
    assert_eq!(with(Construct), ["Engineer"]);

    states(
        &doc("rules/health.md"),
        "Mobile providers are the Carrier for aircraft aboard, the Engineer for ground vehicles, \
         and the Humvee and Armored Personnel Carrier for foot units.",
    );
    assert_eq!(with(RepairVehicles), ["Engineer"]);
    let mut healers = with(RepairFoot);
    healers.sort();
    assert_eq!(healers, ["Armored Personnel Carrier", "Humvee"]);

    let aircraft = doc("rules/aircraft.md");
    states(&aircraft, "holds up to two aircraft in total");
    states(&aircraft, "excluding the Bomber and Strategic Bomber");
    assert_eq!(with(HoldAircraft(2)), ["Carrier"]);
    let bombers = ["Bomber", "Strategic Bomber"];
    let mut landing = loaded.named(|unit| unit.class == MovementClass::Air);
    landing.retain(|name| !bombers.contains(name));
    assert_eq!(with(LandOnCarrier), landing);
    assert_eq!(with(Stealth), ["Stealth Fighter"]);

    let naval = doc("rules/naval.md");
    states(
        &naval,
        "Only the Destroyer, Submarine and Missile Submarine have sonar.",
    );
    assert_eq!(with(Sonar), ["Destroyer", "Submarine", "Missile Submarine"]);
    assert_eq!(with(Dive), ["Submarine", "Missile Submarine"]);

    let transport = doc("rules/transport.md");
    states(
        &transport,
        "The Humvee carries one foot unit and the Armored Personnel Carrier two.",
    );
    states(&transport, "| Transport Copter | One foot unit |");
    states(
        &transport,
        "| Heavy Transport Copter | Two foot units or one ground vehicle, never both |",
    );
    states(&transport, "**Provisional** two slots.");
    states(
        &transport,
        "The Heavy Lander carries any mix of foot units and ground vehicles.",
    );
    assert_eq!(carry(1, 0, false), ["Humvee", "Transport Copter"]);
    assert_eq!(carry(2, 0, false), ["Armored Personnel Carrier", "Lander"]);
    assert_eq!(carry(2, 1, false), ["Heavy Transport Copter"]);
    assert_eq!(carry(2, 2, true), ["Heavy Lander"]);
    let carriers = loaded.named(|unit| {
        unit.abilities
            .iter()
            .any(|ability| matches!(ability, Carry { .. }))
    });
    assert_eq!(carriers.len(), 6);
}

#[test]
fn worked_damage_examples() {
    let loaded = Loaded::new();
    let combat = doc("playtesting/combat.md");
    let hits = |health: u32, damage: u32| health.div_ceil(damage);
    let damage = |weapon: &Weapon, armor| round_damage(loaded.data.typed_damage(weapon, armor));

    for row in table(&combat, "| Attacker | Weapon | Target | Damage | Hits |") {
        let weapons = loaded.weapons(&row[0]);
        let weapon = weapons
            .iter()
            .find(|weapon| loaded.type_name(weapon) == row[1])
            .unwrap();
        let target = loaded.unit(&row[2]);
        let damage = damage(weapon, target.armor);
        assert_eq!(damage, number(&row[3]), "{row:?}");
        assert_eq!(hits(target.health, damage), number(&row[4]), "{row:?}");
    }
    states(&combat, "Buildings have 200 HP:");
    for row in table(&combat, "| Attacker | Damage | Hits |") {
        let weapons = loaded.weapons(&row[0]);
        let best = weapons
            .iter()
            .map(|weapon| damage(weapon, Armor::Structure))
            .max()
            .unwrap();
        assert_eq!(best, number(&row[1]), "{row:?}");
        assert_eq!(hits(200, best), number(&row[2]), "{row:?}");
    }
}
