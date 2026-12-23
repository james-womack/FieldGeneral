//! The balance values in `data/*.ron` (13.40).
//!
//! Reading has two steps. Serde checks the shape and refuses unknown and missing fields. Each
//! value stays a slice of the original text until it is checked here, so every error can name its
//! line, and movement costs never pass through floating point.

use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use ron::value::RawValue;
use serde::{Deserialize, Serialize, de};

use crate::numbers::{Fraction, Quarters};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum MovementClass {
    Foot,
    Wheeled,
    Tracked,
    Air,
    Sea,
}

impl MovementClass {
    /// Whether units of this class go on land. Only they occupy buildings or ride in a craft.
    pub fn is_land(self) -> bool {
        matches!(self, Self::Foot | Self::Wheeled | Self::Tracked)
    }
}

/// The columns of the damage table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Armor {
    Foot,
    LightVehicle,
    HeavyArmor,
    Aircraft,
    Vessel,
    Structure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Producer {
    Hq,
    Barracks,
    Factory,
    Airfield,
    NavalYard,
}

/// Every kind of building. The rules for each stay in code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum Building {
    Hq,
    Barracks,
    Factory,
    Airfield,
    NavalYard,
    City,
    Refinery,
    Radar,
}

impl Building {
    pub const ALL: [Self; 8] = [
        Self::Hq,
        Self::Barracks,
        Self::Factory,
        Self::Airfield,
        Self::NavalYard,
        Self::City,
        Self::Refinery,
        Self::Radar,
    ];

    /// The name in files.
    pub fn id(self) -> &'static str {
        match self {
            Self::Hq => "hq",
            Self::Barracks => "barracks",
            Self::Factory => "factory",
            Self::Airfield => "airfield",
            Self::NavalYard => "naval_yard",
            Self::City => "city",
            Self::Refinery => "refinery",
            Self::Radar => "radar",
        }
    }

    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|building| building.id() == id)
    }

    /// What it makes, if anything.
    pub fn producer(self) -> Option<Producer> {
        match self {
            Self::Hq => Some(Producer::Hq),
            Self::Barracks => Some(Producer::Barracks),
            Self::Factory => Some(Producer::Factory),
            Self::Airfield => Some(Producer::Airfield),
            Self::NavalYard => Some(Producer::NavalYard),
            Self::City | Self::Refinery | Self::Radar => None,
        }
    }

    /// Only producers other than HQs have an advanced tier.
    pub fn upgrades(self) -> bool {
        self != Self::Hq && self.producer().is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Tier {
    Basic,
    Advanced,
}

/// What a unit can do beyond moving and attacking. The rules for each stay in code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Ability {
    /// Captures and claims sites.
    Capture,
    /// Builds, clears, demolishes and repairs buildings.
    Construct,
    /// Repairs ground vehicles beside it.
    RepairVehicles,
    /// Heals foot units beside it.
    RepairFoot,
    /// Holds and repairs this many aircraft.
    HoldAircraft(u32),
    /// May land on a unit that holds aircraft.
    LandOnCarrier,
    /// Carries up to `foot` foot units or `vehicles` vehicles. Mixed loads share the slots.
    Carry {
        foot: u32,
        vehicles: u32,
        mixed: bool,
    },
    Sonar,
    /// Dives and surfaces.
    Dive,
    /// Detected at half sight while airborne.
    Stealth,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Fire {
    Direct,
    Indirect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Target {
    /// Ground units, buildings, parked aircraft and beached landers.
    Ground,
    /// Vessels on the surface, including surfaced submarines.
    Surface,
    /// Airborne aircraft.
    Air,
    /// Submerged submarines.
    Submerged,
    /// Submarines in either state, but no other vessel.
    Submarine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum Terrain {
    Plains,
    Road,
    Forest,
    Swamp,
    Desert,
    Beach,
    Hill,
    Mountain,
    Urban,
    Water,
}

impl Terrain {
    pub const ALL: [Self; 10] = [
        Self::Plains,
        Self::Road,
        Self::Forest,
        Self::Swamp,
        Self::Desert,
        Self::Beach,
        Self::Hill,
        Self::Mountain,
        Self::Urban,
        Self::Water,
    ];
}

/// Position in [`Data::units`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnitId(pub usize);

/// Position in [`Data::weapons`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WeaponId(pub usize);

/// Position in [`Data::damage_types`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DamageTypeId(pub usize);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Unit {
    pub id: String,
    pub class: MovementClass,
    pub armor: Armor,
    pub movement: Quarters,
    pub speed: u32,
    pub ap: u32,
    pub health: u32,
    pub sight: u32,
    pub weapons: Vec<WeaponId>,
    pub price: u32,
    pub supply: u32,
    pub build_ticks: u32,
    pub producers: Vec<Producer>,
    pub tier: Tier,
    pub abilities: Vec<Ability>,
}

/// Both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Range {
    pub min: u32,
    pub max: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Weapon {
    pub id: String,
    pub damage_type: DamageTypeId,
    pub base: u32,
    pub fire: Fire,
    pub range: Range,
    /// Replaces `range` while the shooter is submerged.
    pub submerged_range: Option<Range>,
    /// Radius of the diamond, 0 for one tile. `None` hits a single target.
    pub blast: Option<u32>,
    pub targets: Vec<Target>,
    /// Longest range on overwatch. `None` if the weapon cannot be used there.
    pub overwatch: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DamageType {
    pub id: String,
    pub foot: u32,
    pub light_vehicle: u32,
    pub heavy_armor: u32,
    pub aircraft: u32,
    pub vessel: u32,
    pub structure: u32,
}

impl Unit {
    pub fn can(&self, ability: Ability) -> bool {
        self.abilities.contains(&ability)
    }

    pub fn can_capture(&self) -> bool {
        self.can(Ability::Capture)
    }

    pub fn is_craft(&self) -> bool {
        let mut abilities = self.abilities.iter();
        abilities.any(|ability| matches!(ability, Ability::Carry { .. }))
    }

    /// How many aircraft it holds.
    pub fn hangar(&self) -> u32 {
        let mut abilities = self.abilities.iter();
        let held = abilities.find_map(|ability| match *ability {
            Ability::HoldAircraft(count) => Some(count),
            _ => None,
        });
        held.unwrap_or(0)
    }
}

impl DamageType {
    /// Percentage of base damage. 0 is immune.
    pub fn percent(&self, armor: Armor) -> u32 {
        match armor {
            Armor::Foot => self.foot,
            Armor::LightVehicle => self.light_vehicle,
            Armor::HeavyArmor => self.heavy_armor,
            Armor::Aircraft => self.aircraft,
            Armor::Vessel => self.vessel,
            Armor::Structure => self.structure,
        }
    }
}

/// Percentages taken off damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cover {
    pub direct: u32,
    pub indirect: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TerrainValues {
    pub terrain: Terrain,
    /// Cost to enter. `None` where the class cannot go.
    pub foot: Option<Quarters>,
    pub wheeled: Option<Quarters>,
    pub tracked: Option<Quarters>,
    pub foot_cover: Cover,
    /// Wheeled, tracked and parked aircraft.
    pub other_cover: Cover,
    /// Levels a line must pass above this ground to ignore it. 0 never obstructs.
    pub line_clearance: u32,
    /// Hides ground occupants from observers that are not close.
    pub conceals: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BuildingValues {
    pub building: Building,
    /// `None` if only a map can place it.
    pub price: Option<u32>,
    /// Paid to its owner at each of its activations.
    pub income: u32,
    /// Added to its owner's supply.
    pub supply: u32,
}

/// Values shared by the whole match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MatchValues {
    pub base_cooldown: u32,
    /// Discount on the delay for saving all AP.
    pub unit_discount: Fraction,
    pub building_speed: u32,
    pub building_ap: u32,
    pub building_sight: u32,
    pub building_discount: Fraction,
    pub building_health: u32,
    pub upgrade_price: u32,
    /// HQs take this many times as long to train a unit.
    pub hq_build_factor: u32,
    pub radar_radius: u32,
    pub starting_money: u32,
    /// For each activation of the unit that holds an Oil Well.
    pub oil_well_income: u32,
    pub base_supply: u32,
    pub largest_supply: u32,
    /// Health for the first AP of a repair and for each further one.
    pub repair: (u32, u32),
    /// Ticks without a playable group after which the next one ignores Rest.
    pub rest_limit: u32,
    /// Movement points for a step in the air, on the surface and submerged.
    pub fly_cost: Quarters,
    pub sail_cost: Quarters,
    pub submerged_cost: Quarters,
    /// For a lander from beach to beach. Between water and beach it pays `sail_cost`.
    pub beach_cost: Quarters,
    /// Levels above the lowest ground at which aircraft fly.
    pub flight_level: u32,
    pub sonar_radius: u32,
    pub sonar_ap: u32,
    pub dive_ap: u32,
    pub surface_ap: u32,
    /// AP for a missile of a submarine on the surface, and the least that a submerged one needs.
    pub missile_ap: (u32, u32),
}

/// Every balance value, checked and linked.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Data {
    pub units: Vec<Unit>,
    pub weapons: Vec<Weapon>,
    pub damage_types: Vec<DamageType>,
    pub terrain: Vec<TerrainValues>,
    pub buildings: Vec<BuildingValues>,
    pub match_values: MatchValues,
}

/// Names shown to players, in the order of the lists in [`Data`]. They never affect a match.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Names {
    pub units: Vec<String>,
    pub buildings: Vec<String>,
    pub damage_types: Vec<String>,
    pub terrain: Vec<String>,
}

/// The text of each data file.
#[derive(Clone, Copy, Debug)]
pub struct Files<'a> {
    pub units: &'a str,
    pub weapons: &'a str,
    pub damage: &'a str,
    pub terrain: &'a str,
    pub buildings: &'a str,
    pub match_values: &'a str,
    pub text_en: &'a str,
}

/// The files built into the game.
pub const BUILT_IN: Files<'static> = Files {
    units: include_str!("../data/units.ron"),
    weapons: include_str!("../data/weapons.ron"),
    damage: include_str!("../data/damage.ron"),
    terrain: include_str!("../data/terrain.ron"),
    buildings: include_str!("../data/buildings.ron"),
    match_values: include_str!("../data/match.ron"),
    text_en: include_str!("../data/text/en.ron"),
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataError {
    pub file: &'static str,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.message)
    }
}

impl core::error::Error for DataError {}

type Result<T> = core::result::Result<T, DataError>;

/// One value, still as written in its file.
type Raw<'a> = &'a RawValue;

#[derive(Deserialize)]
#[serde(rename = "Unit", deny_unknown_fields)]
struct RawUnit<'a> {
    #[serde(borrow)]
    id: Raw<'a>,
    class: Raw<'a>,
    armor: Raw<'a>,
    movement: Raw<'a>,
    speed: Raw<'a>,
    ap: Raw<'a>,
    health: Raw<'a>,
    sight: Raw<'a>,
    weapons: Vec<Raw<'a>>,
    price: Raw<'a>,
    supply: Raw<'a>,
    build_ticks: Raw<'a>,
    producers: Raw<'a>,
    tier: Raw<'a>,
    abilities: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Weapon", deny_unknown_fields)]
struct RawWeapon<'a> {
    #[serde(borrow)]
    id: Raw<'a>,
    damage_type: Raw<'a>,
    base: Raw<'a>,
    fire: Raw<'a>,
    range: Raw<'a>,
    submerged_range: Raw<'a>,
    blast: Raw<'a>,
    targets: Raw<'a>,
    overwatch: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "DamageType", deny_unknown_fields)]
struct RawDamageType<'a> {
    #[serde(borrow)]
    id: Raw<'a>,
    foot: Raw<'a>,
    light_vehicle: Raw<'a>,
    heavy_armor: Raw<'a>,
    aircraft: Raw<'a>,
    vessel: Raw<'a>,
    structure: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Cover", deny_unknown_fields)]
struct RawCover<'a> {
    #[serde(borrow)]
    direct: Raw<'a>,
    indirect: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Terrain", deny_unknown_fields)]
struct RawTerrain<'a> {
    #[serde(borrow)]
    terrain: Raw<'a>,
    foot: Option<Raw<'a>>,
    wheeled: Option<Raw<'a>>,
    tracked: Option<Raw<'a>>,
    foot_cover: RawCover<'a>,
    other_cover: RawCover<'a>,
    line_clearance: Raw<'a>,
    conceals: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Building", deny_unknown_fields)]
struct RawBuilding<'a> {
    #[serde(borrow)]
    building: Raw<'a>,
    price: Raw<'a>,
    income: Raw<'a>,
    supply: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Match", deny_unknown_fields)]
struct RawMatch<'a> {
    #[serde(borrow)]
    base_cooldown: Raw<'a>,
    unit_discount: Raw<'a>,
    building_speed: Raw<'a>,
    building_ap: Raw<'a>,
    building_sight: Raw<'a>,
    building_discount: Raw<'a>,
    building_health: Raw<'a>,
    upgrade_price: Raw<'a>,
    hq_build_factor: Raw<'a>,
    radar_radius: Raw<'a>,
    starting_money: Raw<'a>,
    oil_well_income: Raw<'a>,
    base_supply: Raw<'a>,
    largest_supply: Raw<'a>,
    repair: Raw<'a>,
    rest_limit: Raw<'a>,
    fly_cost: Raw<'a>,
    sail_cost: Raw<'a>,
    submerged_cost: Raw<'a>,
    beach_cost: Raw<'a>,
    flight_level: Raw<'a>,
    sonar_radius: Raw<'a>,
    sonar_ap: Raw<'a>,
    dive_ap: Raw<'a>,
    surface_ap: Raw<'a>,
    missile_ap: Raw<'a>,
}

#[derive(Deserialize)]
#[serde(rename = "Names", deny_unknown_fields)]
struct RawNames<'a> {
    #[serde(borrow)]
    units: Raw<'a>,
    buildings: Raw<'a>,
    damage_types: Raw<'a>,
    terrain: Raw<'a>,
}

/// A map kept as a list, so repeated keys can be refused.
struct Entries<'a>(Vec<(Raw<'a>, Raw<'a>)>);

impl<'de: 'a, 'a> Deserialize<'de> for Entries<'a> {
    fn deserialize<D: de::Deserializer<'de>>(from: D) -> core::result::Result<Self, D::Error> {
        struct Visitor;
        impl<'de> de::Visitor<'de> for Visitor {
            type Value = Vec<(Raw<'de>, Raw<'de>)>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map of names")
            }

            fn visit_map<A: de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> core::result::Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    entries.push(entry);
                }
                Ok(entries)
            }
        }
        from.deserialize_map(Visitor).map(Entries)
    }
}

/// Reads one file and knows where each value stands in it.
struct Reader<'a> {
    file: &'static str,
    text: &'a str,
}

impl<'a> Reader<'a> {
    fn new(file: &'static str, text: &'a str) -> Self {
        Self { file, text }
    }

    fn parse<T: Deserialize<'a>>(&self) -> Result<T> {
        ron::from_str(self.text).map_err(|error| DataError {
            file: self.file,
            line: error.span.end.line,
            message: error.code.to_string(),
        })
    }

    fn fail<T>(&self, raw: Raw<'_>, message: String) -> Result<T> {
        // Every raw value is a slice of `text`, so the distance between them is its position.
        let start = raw.trim().get_ron().as_ptr().addr() - self.text.as_ptr().addr();
        let line = self.text[..start].matches('\n').count() + 1;
        Err(DataError {
            file: self.file,
            line,
            message,
        })
    }

    fn value<T: Deserialize<'a>>(&self, field: &str, raw: Raw<'a>) -> Result<T> {
        raw.into_rust().or_else(|error| {
            self.fail(
                raw,
                format!("{field}: `{}` does not fit: {}", raw.trim(), error.code),
            )
        })
    }

    fn whole(&self, field: &str, raw: Raw<'a>, min: u32, max: u32) -> Result<u32> {
        let limits = match max {
            u32::MAX => format!("a whole number, {min} or more"),
            _ => format!("a whole number from {min} to {max}"),
        };
        match raw.into_rust() {
            Ok(value) if (min..=max).contains(&value) => Ok(value),
            _ => self.fail(raw, format!("{field}: `{}` must be {limits}", raw.trim())),
        }
    }

    fn quarters(&self, field: &str, raw: Raw<'a>) -> Result<Quarters> {
        match Quarters::parse(raw.trim().get_ron()) {
            Some(value) if value > Quarters::default() => Ok(value),
            _ => self.fail(
                raw,
                format!("{field}: `{}` must be above 0 in steps of 0.25", raw.trim()),
            ),
        }
    }

    fn cost(&self, field: &str, raw: Option<Raw<'a>>) -> Result<Option<Quarters>> {
        raw.map(|raw| self.quarters(field, raw)).transpose()
    }

    fn cover(&self, raw: &RawCover<'a>) -> Result<Cover> {
        Ok(Cover {
            direct: self.whole("direct", raw.direct, 0, 100)?,
            indirect: self.whole("indirect", raw.indirect, 0, 100)?,
        })
    }

    fn new_id<'b>(&self, raw: Raw<'a>, mut taken: impl Iterator<Item = &'b str>) -> Result<String> {
        let id: String = self.value("id", raw)?;
        if id.is_empty()
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return self.fail(raw, format!("id: {id:?} may use only a-z, 0-9 and _"));
        }
        if taken.any(|other| other == id) {
            return self.fail(raw, format!("id: {id:?} is already used"));
        }
        Ok(id)
    }

    fn link<'b>(
        &self,
        field: &str,
        raw: Raw<'a>,
        mut ids: impl Iterator<Item = &'b str>,
        target: &str,
    ) -> Result<usize> {
        let id: String = self.value(field, raw)?;
        match ids.position(|other| other == id) {
            Some(index) => Ok(index),
            None => self.fail(raw, format!("{field}: {id:?} is not in {target}")),
        }
    }

    fn range(&self, field: &str, raw: Raw<'a>, value: (u32, u32)) -> Result<Range> {
        let (min, max) = value;
        if min > max {
            return self.fail(
                raw,
                format!("{field}: ({min}, {max}) must start with the shorter range"),
            );
        }
        Ok(Range { min, max })
    }

    fn discount(&self, field: &str, raw: Raw<'a>) -> Result<Fraction> {
        let (top, bottom): (u32, u32) = self.value(field, raw)?;
        if bottom == 0 || top > bottom {
            return self.fail(
                raw,
                format!("{field}: ({top}, {bottom}) must be a fraction from 0 to 1"),
            );
        }
        Ok(Fraction::new(top.into(), bottom.into()))
    }

    /// One name for each of `ids`, in the same order.
    fn names(&self, section: &str, raw: Raw<'a>, ids: &[String]) -> Result<Vec<String>> {
        let entries: Entries<'a> = self.value(section, raw)?;
        let mut names: Vec<Option<String>> = ids.iter().map(|_| None).collect();
        for (key, value) in entries.0 {
            let index = self.link(
                section,
                key,
                ids.iter().map(String::as_str),
                "the data files",
            )?;
            let name: String = self.value(section, value)?;
            if name.trim().is_empty() {
                return self.fail(
                    value,
                    format!("{section}: {:?} has an empty name", ids[index]),
                );
            }
            if names[index].replace(name).is_some() {
                return self.fail(key, format!("{section}: {:?} is named twice", ids[index]));
            }
        }
        let mut found = Vec::new();
        for (name, id) in names.into_iter().zip(ids) {
            match name {
                Some(name) => found.push(name),
                None => return self.fail(raw, format!("{section}: no name for {id:?}")),
            }
        }
        Ok(found)
    }
}

impl Data {
    pub fn load(files: &Files<'_>) -> Result<Self> {
        let damage_types = load_damage(&Reader::new("damage.ron", files.damage))?;
        let weapons = load_weapons(&Reader::new("weapons.ron", files.weapons), &damage_types)?;
        let units = load_units(&Reader::new("units.ron", files.units), &weapons)?;
        let terrain = load_terrain(&Reader::new("terrain.ron", files.terrain))?;
        let buildings = load_buildings(&Reader::new("buildings.ron", files.buildings))?;
        let match_values = load_match(&Reader::new("match.ron", files.match_values))?;
        Ok(Self {
            units,
            weapons,
            damage_types,
            terrain,
            buildings,
            match_values,
        })
    }

    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.unit_id(id).map(|id| self.unit_values(id))
    }

    pub fn unit_id(&self, id: &str) -> Option<UnitId> {
        self.units.iter().position(|unit| unit.id == id).map(UnitId)
    }

    pub fn unit_values(&self, id: UnitId) -> &Unit {
        &self.units[id.0]
    }

    pub fn terrain(&self, terrain: Terrain) -> &TerrainValues {
        // `load_terrain` keeps the order of `Terrain::ALL`, which is the order of the names.
        &self.terrain[terrain as usize]
    }

    pub fn building(&self, building: Building) -> &BuildingValues {
        // `load_buildings` keeps the order of `Building::ALL`.
        &self.buildings[building as usize]
    }

    pub fn weapon(&self, id: WeaponId) -> &Weapon {
        &self.weapons[id.0]
    }

    /// Damage before other modifiers and rounding.
    pub fn typed_damage(&self, weapon: &Weapon, armor: Armor) -> Fraction {
        let percent = self.damage_types[weapon.damage_type.0].percent(armor);
        Fraction::new(weapon.base.into(), 1).times(Fraction::percent(percent))
    }
}

impl Names {
    pub fn load(files: &Files<'_>, data: &Data) -> Result<Self> {
        let reader = Reader::new("text/en.ron", files.text_en);
        let raw: RawNames<'_> = reader.parse()?;
        let units: Vec<String> = data.units.iter().map(|unit| unit.id.clone()).collect();
        let damage_types: Vec<String> = data
            .damage_types
            .iter()
            .map(|kind| kind.id.clone())
            .collect();
        let terrain: Vec<String> = Terrain::ALL
            .iter()
            .map(|terrain| format!("{terrain:?}").to_lowercase())
            .collect();
        let buildings: Vec<String> = Building::ALL
            .iter()
            .map(|building| building.id().to_owned())
            .collect();
        Ok(Self {
            units: reader.names("units", raw.units, &units)?,
            buildings: reader.names("buildings", raw.buildings, &buildings)?,
            damage_types: reader.names("damage_types", raw.damage_types, &damage_types)?,
            terrain: reader.names("terrain", raw.terrain, &terrain)?,
        })
    }
}

fn load_damage(reader: &Reader<'_>) -> Result<Vec<DamageType>> {
    let mut found: Vec<DamageType> = Vec::new();
    for raw in reader.parse::<Vec<RawDamageType<'_>>>()? {
        let percent = |field, raw| reader.whole(field, raw, 0, u32::MAX);
        found.push(DamageType {
            id: reader.new_id(raw.id, found.iter().map(|kind| kind.id.as_str()))?,
            foot: percent("foot", raw.foot)?,
            light_vehicle: percent("light_vehicle", raw.light_vehicle)?,
            heavy_armor: percent("heavy_armor", raw.heavy_armor)?,
            aircraft: percent("aircraft", raw.aircraft)?,
            vessel: percent("vessel", raw.vessel)?,
            structure: percent("structure", raw.structure)?,
        });
    }
    Ok(found)
}

fn load_weapons(reader: &Reader<'_>, damage_types: &[DamageType]) -> Result<Vec<Weapon>> {
    let mut found: Vec<Weapon> = Vec::new();
    for raw in reader.parse::<Vec<RawWeapon<'_>>>()? {
        let damage_type = reader.link(
            "damage_type",
            raw.damage_type,
            damage_types.iter().map(|kind| kind.id.as_str()),
            "damage.ron",
        )?;
        let range = reader.range("range", raw.range, reader.value("range", raw.range)?)?;
        let submerged_range = reader
            .value::<Option<(u32, u32)>>("submerged_range", raw.submerged_range)?
            .map(|value| reader.range("submerged_range", raw.submerged_range, value))
            .transpose()?;
        let overwatch: Option<u32> = reader.value("overwatch", raw.overwatch)?;
        if let Some(longest) = overwatch
            && !(range.min..=range.max).contains(&longest)
        {
            return reader.fail(
                raw.overwatch,
                format!("overwatch: {longest} is outside the weapon's range"),
            );
        }
        let targets: Vec<Target> = reader.value("targets", raw.targets)?;
        if targets.is_empty() {
            return reader.fail(
                raw.targets,
                "targets: a weapon needs at least one".to_owned(),
            );
        }
        found.push(Weapon {
            id: reader.new_id(raw.id, found.iter().map(|weapon| weapon.id.as_str()))?,
            damage_type: DamageTypeId(damage_type),
            base: reader.whole("base", raw.base, 1, u32::MAX)?,
            fire: reader.value("fire", raw.fire)?,
            range,
            submerged_range,
            blast: reader.value("blast", raw.blast)?,
            targets,
            overwatch,
        });
    }
    Ok(found)
}

fn load_units(reader: &Reader<'_>, weapons: &[Weapon]) -> Result<Vec<Unit>> {
    let mut found: Vec<Unit> = Vec::new();
    for raw in reader.parse::<Vec<RawUnit<'_>>>()? {
        let mut carried = Vec::new();
        for weapon in raw.weapons {
            let ids = weapons.iter().map(|weapon| weapon.id.as_str());
            carried.push(WeaponId(reader.link(
                "weapons",
                weapon,
                ids,
                "weapons.ron",
            )?));
        }
        let armor = reader.value("armor", raw.armor)?;
        if armor == Armor::Structure {
            return reader.fail(
                raw.armor,
                "armor: Structure is for buildings only".to_owned(),
            );
        }
        let producers: Vec<Producer> = reader.value("producers", raw.producers)?;
        if producers.is_empty() {
            return reader.fail(
                raw.producers,
                "producers: a unit needs at least one".to_owned(),
            );
        }
        found.push(Unit {
            id: reader.new_id(raw.id, found.iter().map(|unit| unit.id.as_str()))?,
            class: reader.value("class", raw.class)?,
            armor,
            movement: reader.quarters("movement", raw.movement)?,
            speed: reader.whole("speed", raw.speed, 1, u32::MAX)?,
            ap: reader.whole("ap", raw.ap, 1, 3)?,
            health: reader.whole("health", raw.health, 1, u32::MAX)?,
            sight: reader.whole("sight", raw.sight, 1, u32::MAX)?,
            weapons: carried,
            price: reader.whole("price", raw.price, 1, u32::MAX)?,
            supply: reader.whole("supply", raw.supply, 1, u32::MAX)?,
            build_ticks: reader.whole("build_ticks", raw.build_ticks, 1, u32::MAX)?,
            producers,
            tier: reader.value("tier", raw.tier)?,
            abilities: reader.value("abilities", raw.abilities)?,
        });
    }
    Ok(found)
}

/// Returned in the order of [`Terrain::ALL`], so a terrain's number is its position.
fn load_terrain(reader: &Reader<'_>) -> Result<Vec<TerrainValues>> {
    let list: Raw<'_> = reader.parse()?;
    let mut read: Vec<TerrainValues> = Vec::new();
    for raw in reader.parse::<Vec<RawTerrain<'_>>>()? {
        let terrain = reader.value("terrain", raw.terrain)?;
        if read.iter().any(|other| other.terrain == terrain) {
            return reader.fail(raw.terrain, format!("terrain: {terrain:?} is listed twice"));
        }
        read.push(TerrainValues {
            terrain,
            foot: reader.cost("foot", raw.foot)?,
            wheeled: reader.cost("wheeled", raw.wheeled)?,
            tracked: reader.cost("tracked", raw.tracked)?,
            foot_cover: reader.cover(&raw.foot_cover)?,
            other_cover: reader.cover(&raw.other_cover)?,
            line_clearance: reader.whole("line_clearance", raw.line_clearance, 0, u32::MAX)?,
            conceals: reader.value("conceals", raw.conceals)?,
        });
    }
    let mut found = Vec::new();
    for terrain in Terrain::ALL {
        match read.iter().position(|values| values.terrain == terrain) {
            Some(index) => found.push(read.swap_remove(index)),
            None => return reader.fail(list, format!("terrain: {terrain:?} is missing")),
        }
    }
    Ok(found)
}

/// Returned in the order of [`Building::ALL`], so a building's number is its position.
fn load_buildings(reader: &Reader<'_>) -> Result<Vec<BuildingValues>> {
    let list: Raw<'_> = reader.parse()?;
    let mut read: Vec<BuildingValues> = Vec::new();
    for raw in reader.parse::<Vec<RawBuilding<'_>>>()? {
        let building = reader.value("building", raw.building)?;
        if read.iter().any(|other| other.building == building) {
            let message = format!("building: {building:?} is listed twice");
            return reader.fail(raw.building, message);
        }
        let price: Option<u32> = reader.value("price", raw.price)?;
        // Half of it is paid back for abandoned work (7.12).
        if price.is_some_and(|price| price == 0 || price % 2 != 0) {
            return reader.fail(raw.price, "price: must be even and above 0".to_owned());
        }
        read.push(BuildingValues {
            building,
            price,
            income: reader.whole("income", raw.income, 0, u32::MAX)?,
            supply: reader.whole("supply", raw.supply, 0, u32::MAX)?,
        });
    }
    let mut found = Vec::new();
    for building in Building::ALL {
        match read.iter().position(|values| values.building == building) {
            Some(index) => found.push(read.swap_remove(index)),
            None => return reader.fail(list, format!("building: {building:?} is missing")),
        }
    }
    Ok(found)
}

fn load_match(reader: &Reader<'_>) -> Result<MatchValues> {
    let raw: RawMatch<'_> = reader.parse()?;
    let whole = |field, raw| reader.whole(field, raw, 1, u32::MAX);
    Ok(MatchValues {
        base_cooldown: whole("base_cooldown", raw.base_cooldown)?,
        unit_discount: reader.discount("unit_discount", raw.unit_discount)?,
        building_speed: whole("building_speed", raw.building_speed)?,
        building_ap: whole("building_ap", raw.building_ap)?,
        building_sight: whole("building_sight", raw.building_sight)?,
        building_discount: reader.discount("building_discount", raw.building_discount)?,
        building_health: whole("building_health", raw.building_health)?,
        upgrade_price: whole("upgrade_price", raw.upgrade_price)?,
        hq_build_factor: whole("hq_build_factor", raw.hq_build_factor)?,
        radar_radius: whole("radar_radius", raw.radar_radius)?,
        starting_money: reader.whole("starting_money", raw.starting_money, 0, u32::MAX)?,
        oil_well_income: whole("oil_well_income", raw.oil_well_income)?,
        base_supply: whole("base_supply", raw.base_supply)?,
        largest_supply: whole("largest_supply", raw.largest_supply)?,
        repair: reader.value("repair", raw.repair)?,
        rest_limit: whole("rest_limit", raw.rest_limit)?,
        fly_cost: reader.quarters("fly_cost", raw.fly_cost)?,
        sail_cost: reader.quarters("sail_cost", raw.sail_cost)?,
        submerged_cost: reader.quarters("submerged_cost", raw.submerged_cost)?,
        beach_cost: reader.quarters("beach_cost", raw.beach_cost)?,
        flight_level: whole("flight_level", raw.flight_level)?,
        sonar_radius: whole("sonar_radius", raw.sonar_radius)?,
        sonar_ap: whole("sonar_ap", raw.sonar_ap)?,
        dive_ap: whole("dive_ap", raw.dive_ap)?,
        surface_ap: whole("surface_ap", raw.surface_ap)?,
        missile_ap: reader.value("missile_ap", raw.missile_ap)?,
    })
}
