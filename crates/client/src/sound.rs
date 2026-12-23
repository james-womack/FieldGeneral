//! Everything the game lets the player hear (13.45). `table` alone maps shown events to sounds, and
//! what a sound on the board belongs to is on the board already, so an event that is not shown has
//! no path to a sound. Every sound with a meaning has a visible form (12.2).

use std::collections::BTreeMap;

use bevy::{
    audio::{AudioSinkPlayback, PlaybackMode, SpatialListener, Volume},
    prelude::*,
    window::PrimaryWindow,
};
use rules::{
    actor::{Kind, Outcome},
    command::{GroupOrder, Handle as Actor, PlayerId},
    data::{Data, MovementClass, UnitId, WeaponId},
};
use serde::{Deserialize, Serialize};
use session::new_seed;
use view::{ShownEvent, Woken};

use crate::{
    blast::Boom,
    camera::{Gliding, Rig},
    desk::Desk,
    land::{name, wet},
    menu::Menu,
    playback::Puff,
    settings::Settings,
};

/// What has a volume of its own (12.55). Music and menus also play on a shared device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Channel {
    All,
    Music,
    Environment,
    Effects,
    Voices,
    Alerts,
    Menus,
}

impl Channel {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Music,
        Self::Environment,
        Self::Effects,
        Self::Voices,
        Self::Alerts,
        Self::Menus,
    ];

    /// Something to hear while changing its volume. Music is heard anyway.
    fn sample(self) -> Option<&'static str> {
        match self {
            Self::All | Self::Music => None,
            Self::Environment => Some("environment/water"),
            Self::Effects => Some("effect/cannon"),
            Self::Voices => Some("voice/general-turn"),
            Self::Alerts => Some("alert/sighting"),
            Self::Menus => Some("menu/choose"),
        }
    }
}

/// How many recordings there are of the same thing. Whatever is missing here has one.
const MANY: &[(&str, u32)] = &[
    ("effect/rifle", 4),
    ("effect/machine-gun", 3),
    ("effect/sniper", 2),
    ("effect/cannon", 3),
    ("effect/heavy-gun", 3),
    ("effect/mortar", 2),
    ("effect/rocket", 3),
    ("effect/missile", 2),
    ("effect/torpedo", 2),
    ("effect/splash", 3),
    ("effect/dirt", 4),
    ("effect/shell", 4),
    ("effect/mushroom", 3),
    ("effect/wreck", 3),
    ("effect/kit", 3),
    ("effect/build", 3),
    ("effect/repair", 2),
    ("effect/collapse", 2),
    ("move/foot", 2),
    ("move/tracked", 2),
    ("move/wheeled", 2),
    ("move/jet", 2),
    ("move/rotor", 2),
    ("move/sea", 2),
    ("voice/general-turn", 4),
    ("voice/general-loss", 3),
    ("voice/general-warning", 2),
    ("voice/general-win", 2),
    ("voice/general-defeat", 2),
];
/// Lines that only one kind of unit has.
const OWN_LINES: u32 = 3;
/// Everyone who speaks for units, with the units. A unit keeps one voice for all of its lines. The
/// cast is written down in asset-src/audio/scripts/speakers.py.
const SPEAKERS: [(&str, &[&str]); 14] = [
    ("recruit", &["infantry", "mortar"]),
    ("tinker", &["engineer", "rocket_man"]),
    ("gunner", &["machine_gunner"]),
    ("marksman", &["sniper"]),
    ("tanker", &["tank", "battle_tank", "howitzer"]),
    (
        "driver",
        &["humvee", "armored_personnel_carrier", "l2l_rockets"],
    ),
    (
        "battery",
        &[
            "artillery",
            "sam",
            "anti_air_machine_gunner",
            "long_range_l2l_rockets",
        ],
    ),
    ("ace", &["fighter", "close_air_support", "bomber"]),
    (
        "wing",
        &["stealth_fighter", "helicopter", "transport_copter"],
    ),
    (
        "hauler",
        &["strategic_bomber", "heavy_transport_copter", "awacs"],
    ),
    ("captain", &["battleship", "carrier", "heavy_lander"]),
    ("officer", &["destroyer", "cruiser", "battle_cruiser"]),
    ("diver", &["submarine", "missile_submarine"]),
    ("sailor", &["gun_boat", "lander"]),
];
/// How many lines a speaker has for each occasion.
const ON_FOOT: [(&str, u32); 5] = [
    ("select", 11),
    ("move", 10),
    ("attack", 10),
    ("kill", 5),
    ("capture", 4),
];
const IN_VEHICLES: [(&str, u32); 4] = [("select", 11), ("move", 10), ("attack", 10), ("kill", 5)];
const IN_CRAFT: [(&str, u32); 4] = [("select", 10), ("move", 10), ("attack", 10), ("kill", 5)];
const MENU_MARCH: &str = "music/boots-and-brass";
const MARCHES: [&str; 9] = [
    "music/long-road-home",
    "music/supply-line-stroll",
    "music/yankee-rolls-out",
    "music/kalinka-express",
    "music/jasmine-parade",
    "music/miyasan-steps-up",
    "music/tipperary-tramp",
    "music/glory-on-parade",
    "music/marseillaise-marches-on",
];
/// Seconds for one track to make room for the next.
const FADE: f32 = 1.2;
/// Seconds before a unit answers again, so quick presses do not make everyone talk.
const BREATH: f32 = 0.5;
const MOST_EFFECTS: usize = 14;
/// Music steps back while somebody speaks.
const BEHIND_VOICE: f32 = 0.55;

/// Something the player should hear, apart from what happens on the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    YourTurn,
    Sighting,
    /// An enemy captures a building of this player.
    Threatened,
    Loss,
    Good,
    Error,
    LowTime,
    // Units answer.
    Selected(UnitId),
    Moves(UnitId),
    Attacks(UnitId),
    Killed(UnitId),
    Captures(UnitId),
}

impl Cue {
    /// The alert, and what the general says to it. The first of several alerts that come together
    /// wins, so nothing is stacked after a skip.
    fn alert(self) -> Option<(u32, &'static str, Option<&'static str>)> {
        Some(match self {
            Self::YourTurn => (0, "alert/your-turn", Some("voice/general-turn")),
            Self::Threatened => (1, "alert/capture", Some("voice/general-warning")),
            Self::Loss => (2, "alert/loss", Some("voice/general-loss")),
            Self::Sighting => (3, "alert/sighting", None),
            Self::LowTime => (4, "alert/low-time", None),
            Self::Error => (5, "alert/error", None),
            Self::Good => (6, "alert/good", None),
            _ => return None,
        })
    }

    fn answer(self) -> Option<(UnitId, &'static str)> {
        Some(match self {
            Self::Selected(unit) => (unit, "select"),
            Self::Moves(unit) => (unit, "move"),
            Self::Attacks(unit) => (unit, "attack"),
            Self::Killed(unit) => (unit, "kill"),
            Self::Captures(unit) => (unit, "capture"),
            _ => return None,
        })
    }

    /// The answer to an order that was just given.
    pub fn order(order: &GroupOrder<Actor>, unit: UnitId) -> Option<Self> {
        match order {
            GroupOrder::Move { .. }
            | GroupOrder::Land { .. }
            | GroupOrder::Dive { .. }
            | GroupOrder::Surface { .. } => Some(Self::Moves(unit)),
            GroupOrder::Attack { .. } | GroupOrder::Bombard { .. } => Some(Self::Attacks(unit)),
            GroupOrder::Work {
                job: rules::command::Job::Capture(_),
                ..
            } => Some(Self::Captures(unit)),
            GroupOrder::Board { .. } | GroupOrder::Unload { .. } => Some(Self::Moves(unit)),
            _ => None,
        }
    }
}

/// The one table from shown events to sounds. `mine` tells whether a building is the player's.
pub fn table(event: &ShownEvent, me: PlayerId, mine: impl Fn(Actor) -> bool) -> Option<Cue> {
    match event {
        ShownEvent::Shot(shot) => {
            let (target, _, left) = shot.target?;
            let shooter = shot.shooter.filter(|it| it.owner == Some(me));
            match (left, target.owner == Some(me), shooter.map(|it| it.kind)) {
                (0, true, _) => Some(Cue::Loss),
                (0, false, Some(Kind::Unit(unit))) => Some(Cue::Killed(unit)),
                _ => None,
            }
        }
        ShownEvent::Blast(blast) => {
            let mut dead = blast.hits.iter().filter(|(.., left)| *left == 0);
            if dead.clone().any(|(seen, ..)| seen.owner == Some(me)) {
                return Some(Cue::Loss);
            }
            dead.next()?;
            let shooter = blast.shooter.filter(|it| it.owner == Some(me))?;
            match shooter.kind {
                Kind::Unit(unit) => Some(Cue::Killed(unit)),
                Kind::Building(_) => None,
            }
        }
        ShownEvent::Moved { contact, .. } | ShownEvent::Unloaded { contact, .. } => {
            contact.map(|_| Cue::Sighting)
        }
        ShownEvent::CargoLost { .. } => Some(Cue::Loss),
        ShownEvent::SeenScan { .. } => Some(Cue::Sighting),
        ShownEvent::Spotted { seen, .. } if seen.kind.is_unit() && seen.owner != Some(me) => {
            Some(Cue::Sighting)
        }
        ShownEvent::Woke {
            cause: Woken::Detected(_),
            ..
        } => Some(Cue::Sighting),
        ShownEvent::CaptureWarning { .. } => Some(Cue::Threatened),
        ShownEvent::Suspended { building } if mine(*building) => Some(Cue::Threatened),
        ShownEvent::BuildingLost { .. } => Some(Cue::Loss),
        ShownEvent::CaptureStarted { .. } | ShownEvent::Captured { .. } => Some(Cue::Good),
        _ => None,
    }
}

/// How a weapon sounds where its shooter is in sight.
fn report(weapon: &str) -> &'static str {
    let has = |part: &str| weapon.contains(part);
    if has("sniper") {
        "effect/sniper"
    } else if has("torpedo") {
        "effect/torpedo"
    } else if has("missile_explosive") || weapon.ends_with("_missile") || has("submarine") {
        "effect/missile"
    } else if has("rocket") || has("bomber") {
        "effect/rocket"
    } else if has("mortar") {
        "effect/mortar"
    } else if weapon.ends_with("_explosive") || has("battleship") || has("cruiser") {
        "effect/heavy-gun"
    } else if has("rotary") || has("anti_air") {
        "effect/machine-gun"
    } else if weapon.ends_with("_cannon") {
        "effect/cannon"
    } else if weapon == "infantry_bullets" || weapon == "engineer_bullets" {
        "effect/rifle"
    } else {
        "effect/machine-gun"
    }
}

/// How something of the economy sounds, and how loud.
pub fn small(puff: Puff) -> Option<(&'static str, f32)> {
    Some(match puff {
        Puff::Work => ("effect/build", 0.7),
        Puff::Built => ("effect/built", 0.8),
        Puff::Cleared => ("effect/clear", 0.8),
        Puff::Torn => ("effect/collapse", 0.9),
        Puff::Fixed => ("effect/repair", 0.8),
        Puff::Money(true) => ("effect/income", 0.7),
        Puff::Money(false) => return None,
        Puff::Paid => ("effect/order", 0.7),
        Puff::Door => ("effect/door", 0.8),
        Puff::Out => ("effect/deploy", 0.8),
        Puff::Upgraded => ("effect/upgrade", 0.8),
        Puff::Claimed => ("effect/claim", 0.8),
        Puff::Taken => ("effect/capture", 0.8),
        Puff::Scan => ("effect/radar", 0.8),
        Puff::Found => ("effect/found", 0.6),
        Puff::Ping => ("effect/sonar", 0.9),
        Puff::TakeOff => ("effect/takeoff", 0.8),
        Puff::TouchDown => ("effect/touchdown", 0.8),
        Puff::Dive => ("effect/dive", 0.8),
        Puff::Rise => ("effect/rise", 0.8),
        Puff::Beach => ("effect/beach", 0.8),
    })
}

/// The same for every weapon with the same visible effect (12.54).
pub fn impact(boom: Boom) -> &'static str {
    match boom {
        Boom::Dirt => "effect/dirt",
        Boom::Shell => "effect/shell",
        Boom::Mushroom => "effect/mushroom",
    }
}

fn motion(unit: UnitId, data: &Data) -> &'static str {
    let values = data.unit_values(unit);
    match values.class {
        MovementClass::Foot => "move/foot",
        MovementClass::Tracked => "move/tracked",
        MovementClass::Wheeled => "move/wheeled",
        MovementClass::Sea => "move/sea",
        MovementClass::Air if values.id.contains("copter") => "move/rotor",
        MovementClass::Air => "move/jet",
    }
}

/// Who speaks for a unit.
fn speaker(unit: UnitId, data: &Data) -> &'static str {
    let id = data.unit_values(unit).id.as_str();
    let found = SPEAKERS.iter().find(|(_, units)| units.contains(&id));
    found.expect("every unit has a speaker").0
}

/// The lines a speaker shares with others of the same branch.
fn occasions(speaker: &str) -> &'static [(&'static str, u32)] {
    match SPEAKERS.iter().position(|(name, _)| *name == speaker) {
        Some(0..=3) => &ON_FOOT,
        Some(4..=6) => &IN_VEHICLES,
        Some(_) => &IN_CRAFT,
        None => &[],
    }
}

fn count(key: &str) -> u32 {
    if key.starts_with("voice/unit-") {
        return OWN_LINES;
    }
    let shared = key.strip_prefix("voice/").and_then(|it| it.split_once('-'));
    if let Some((speaker, what)) = shared {
        let mut all = occasions(speaker).iter();
        if let Some((_, count)) = all.find(|(name, _)| *name == what) {
            return *count;
        }
    }
    let found = MANY.iter().find(|(name, _)| *name == key);
    found.map_or(1, |(_, count)| *count)
}

/// Every recording of these.
fn files(key: &str) -> Vec<String> {
    match count(key) {
        1 => vec![key.to_owned()],
        count => (1..=count).map(|index| format!("{key}-{index}")).collect(),
    }
}

/// Plays all of its recordings once before one comes again, and never the same twice in a row.
#[derive(Default)]
struct Bag {
    left: Vec<String>,
    last: String,
}

impl Bag {
    fn take(&mut self, all: impl FnOnce() -> Vec<String>, chance: u32) -> String {
        if self.left.is_empty() {
            self.left = all();
        }
        let mut index = chance as usize % self.left.len();
        if self.left[index] == self.last {
            index = (index + 1) % self.left.len();
        }
        self.last = self.left.swap_remove(index);
        self.last.clone()
    }
}

struct Play {
    name: String,
    channel: Channel,
    gain: f32,
    /// Where on the board, or in the middle.
    at: Option<Vec3>,
    wait: f32,
}

/// What to play next, and which recordings had their turn.
#[derive(Resource)]
pub struct Sounds {
    queue: Vec<Play>,
    cues: Vec<Cue>,
    bags: BTreeMap<String, Bag>,
    seed: u32,
    /// Seconds until a unit may answer again.
    quiet: f32,
}

impl Default for Sounds {
    fn default() -> Self {
        let seed = new_seed();
        let seed = seed
            .first_chunk()
            .map_or(1, |bytes| u32::from_le_bytes(*bytes));
        Self {
            queue: Vec::new(),
            cues: Vec::new(),
            bags: BTreeMap::new(),
            seed: seed | 1,
            quiet: 0.,
        }
    }
}

impl Sounds {
    fn chance(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed >> 8
    }

    /// The next recording of any of these.
    fn pick(&mut self, keys: &[&str]) -> String {
        let chance = self.chance();
        let bag = self.bags.entry(keys.join(" ")).or_default();
        bag.take(|| keys.iter().flat_map(|key| files(key)).collect(), chance)
    }

    fn add(&mut self, key: &str, channel: Channel, gain: f32, at: Option<Vec3>, wait: f32) {
        let name = self.pick(&[key]);
        self.queue.push(Play {
            name,
            channel,
            gain,
            at,
            wait,
        });
    }

    pub fn menu(&mut self, key: &'static str) {
        self.add(key, Channel::Menus, 1., None, 0.);
    }

    pub fn effect(&mut self, key: &'static str, at: Vec3, gain: f32) {
        self.add(key, Channel::Effects, gain, Some(at), 0.);
    }

    /// Bits that come down after an explosion.
    pub fn later(&mut self, key: &'static str, at: Vec3, gain: f32, wait: f32) {
        self.add(key, Channel::Effects, gain, Some(at), wait);
    }

    pub fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }

    pub fn sample(&mut self, channel: Channel) {
        if let Some(key) = channel.sample() {
            self.add(key, channel, 1., None, 0.);
        }
    }

    /// Turns the cues of this frame into at most one alert and one voice.
    fn speak(&mut self, cues: Vec<Cue>, data: &Data, talking: bool) {
        let alerts = cues.iter().filter_map(|cue| cue.alert());
        let alert = alerts.min_by_key(|(rank, ..)| *rank);
        if let Some((_, key, said)) = alert {
            self.add(key, Channel::Alerts, 1., None, 0.);
            if let Some(said) = said {
                let wait = if key == "alert/your-turn" { 1.5 } else { 0.7 };
                self.add(said, Channel::Voices, 1., None, wait);
                self.quiet = wait + 1.;
                return;
            }
        }
        let Some((unit, what)) = cues.iter().rev().find_map(|cue| cue.answer()) else {
            return;
        };
        if self.quiet > 0. || talking && what == "select" {
            return;
        }
        let speaker = speaker(unit, data);
        // Only soldiers on foot capture.
        let what = if what == "capture" && data.unit_values(unit).class != MovementClass::Foot {
            "move"
        } else {
            what
        };
        let common = format!("voice/{speaker}-{what}");
        let own = format!("voice/unit-{}", data.unit_values(unit).id);
        let keys: &[&str] = match what {
            "select" => &[&common, &own],
            _ => &[&common],
        };
        let name = self.pick(keys);
        self.queue.push(Play {
            name,
            channel: Channel::Voices,
            gain: 1.,
            at: None,
            wait: if what == "kill" { 0.5 } else { 0. },
        });
        self.quiet = BREATH;
    }
}

/// A sound that is playing.
#[derive(Component)]
pub struct Heard {
    channel: Channel,
    gain: f32,
    /// From 0 to 1, and whether it goes up or down.
    level: f32,
    fades: Option<f32>,
}

#[derive(Component)]
pub struct Waiting(Play);

/// A track, or a sound that goes on for as long as its cause.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct Steady(&'static str);

/// Keeps the short files in memory, so the first shot is not late.
#[derive(Resource)]
pub struct Loaded(#[allow(dead_code)] Vec<Handle<AudioSource>>);

fn path(name: &str) -> String {
    format!("audio/{name}.ogg")
}

pub fn setup(server: Res<AssetServer>, mut commands: Commands) {
    let data = Data::load(&rules::data::BUILT_IN).expect("the built-in files are correct");
    let short = everything(&data).into_iter();
    let short = short.filter(|name| !name.starts_with("music/"));
    let loaded = short.map(|name| server.load(path(&name))).collect();
    commands.insert_resource(Loaded(loaded));
    // Ears of its own, since only left and right on the screen count.
    commands.spawn((SpatialListener::new(0.4), Transform::default()));
}

/// Every file there has to be.
fn everything(data: &Data) -> Vec<String> {
    let alerts = [
        "alert/your-turn",
        "alert/sighting",
        "alert/capture",
        "alert/loss",
        "alert/good",
        "alert/error",
        "alert/low-time",
    ];
    let small = [
        "effect/built",
        "effect/clear",
        "effect/income",
        "effect/order",
        "effect/deploy",
        "effect/door",
        "effect/upgrade",
        "effect/claim",
        "effect/capture",
        "effect/radar",
        "effect/found",
        "effect/sonar",
        "effect/takeoff",
        "effect/touchdown",
        "effect/dive",
        "effect/rise",
        "effect/beach",
        "effect/sink",
    ];
    let menus = ["menu/move", "menu/choose", "menu/back", "menu/ready"];
    let steady = ["environment/field", "environment/water"];
    let music = [MENU_MARCH, "music/victory", "music/defeat"];
    let units = data.units.iter();
    let units = units.map(|unit| format!("voice/unit-{}", unit.id));
    let many = MANY.iter().map(|(name, _)| (*name).to_owned());
    let single = [&alerts[..], &small, &menus, &steady, &music, &MARCHES].concat();
    let keys = single.into_iter().map(str::to_owned).chain(many);
    let shared = SPEAKERS.iter().flat_map(|(speaker, _)| {
        let all = occasions(speaker).iter();
        all.map(move |(what, _)| format!("voice/{speaker}-{what}"))
    });
    keys.chain(units)
        .chain(shared)
        .flat_map(|key| files(&key))
        .collect()
}

/// Whether anything but music and menus may be heard: not when opponents share this device, unless
/// they wear headphones (12.56).
fn free(menu: &Menu, settings: &Settings) -> bool {
    settings.headphones || !menu.shared()
}

/// Whether this may be heard now. A page of the menu gives nothing away, so there every volume can
/// be tried.
fn allowed(channel: Channel, menu: &Menu, settings: &Settings) -> bool {
    let always = matches!(channel, Channel::Music | Channel::Menus);
    always || menu.page.is_some() || free(menu, settings)
}

/// Quieter steps at the lower end, as the ear expects.
fn loudness(settings: &Settings, channel: Channel) -> f32 {
    let part = |channel: Channel| (settings.volume(channel) as f32 / 100.).powi(2);
    part(Channel::All) * part(channel)
}

/// Shots and engines of units on the board. `pieces` holds nothing the player does not see.
pub fn battle(
    desk: Res<Desk>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    server: Res<AssetServer>,
    mut sounds: ResMut<Sounds>,
    mut playing: Query<(&Steady, &mut Heard, &mut Transform)>,
    mut last: Local<BTreeMap<Actor, (u32, f32)>>,
    mut commands: Commands,
) {
    let screen = desk.screen.as_ref().filter(|_| free(&menu, &settings));
    // What moves now, by its sound, with where it is.
    let mut moving: BTreeMap<&'static str, Vec3> = BTreeMap::new();
    if let (Some(screen), Some(info)) = (screen, &desk.info) {
        let first = last.is_empty();
        for (actor, piece) in &screen.play.pieces {
            let now = (piece.shots, piece.driven);
            let before = last.insert(*actor, now);
            let before = before.unwrap_or(if first { now } else { (0, now.1) });
            let at = Vec3::new(piece.at.0, 0., piece.at.1);
            if let Some(weapon) = piece.weapon.filter(|_| now.0 > before.0) {
                let WeaponId(weapon) = weapon;
                sounds.effect(report(&info.data.weapons[weapon].id), at, 0.8);
            }
            if let Kind::Unit(unit) = piece.kind
                && now.1 > before.1
                && !piece.marker
            {
                moving.insert(motion(unit, &info.data), at);
            }
        }
    } else if desk.info.is_none() || desk.cover.is_some() && !menu.covers() {
        // Another player's pieces have other names.
        last.clear();
    }
    for (steady, mut heard, mut place) in &mut playing {
        if !steady.0.starts_with("move/") {
            continue;
        }
        match moving.remove(steady.0) {
            Some(at) => {
                heard.fades = Some(0.12);
                place.translation = at;
            }
            None => heard.fades = Some(-0.35),
        }
    }
    for (key, at) in moving {
        let name = sounds.pick(&[key]);
        let gain = match key {
            "move/foot" => 0.5,
            "move/sea" | "move/wheeled" | "move/tracked" => 0.22,
            _ => 0.35,
        };
        let heard = Heard {
            channel: Channel::Effects,
            gain,
            level: 0.05,
            fades: Some(0.12),
        };
        commands.spawn((
            Steady(key),
            heard,
            Transform::from_translation(at),
            AudioPlayer::<AudioSource>(server.load(path(&name))),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT),
        ));
    }
}

/// Wind over the land and waves near water, from the board as the player last saw it.
pub fn surroundings(
    desk: Res<Desk>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    rig: Res<Rig>,
    server: Res<AssetServer>,
    mut playing: Query<(&Steady, &mut Heard)>,
    mut commands: Commands,
) {
    let mut wanted = [("environment/field", 0.), ("environment/water", 0.)];
    if let Some(screen) = desk.screen.as_ref().filter(|_| free(&menu, &settings)) {
        let board = &screen.known.board;
        let far = (rig.across / 3.).max(3.) as i32;
        let (mut all, mut waves) = (0., 0.);
        for x in -far..=far {
            for y in -far..=far {
                let at = (rig.center.round().as_ivec2() + IVec2::new(x, y)).to_array();
                let [Ok(x), Ok(y)] = at.map(u8::try_from) else {
                    continue;
                };
                if let Some(terrain) = board.terrain(rules::board::Tile::new(x, y)) {
                    all += 1.;
                    waves += f32::from(wet(Some(name(terrain))));
                }
            }
        }
        // Farther up there is less to hear.
        let near = (16. / rig.across).clamp(0.35, 1.);
        let share: f32 = if all > 0. { waves / all } else { 0. };
        wanted[0].1 = near * (1. - share * 0.6) * 0.6;
        wanted[1].1 = near * (share * 3.).min(1.) * 0.6;
    }
    for (key, gain) in wanted {
        let now = playing.iter_mut().find(|(steady, _)| steady.0 == key);
        match now {
            Some((_, mut heard)) if gain > 0.01 => {
                heard.gain += (gain - heard.gain) * 0.05;
                heard.fades = Some(FADE);
            }
            Some((_, mut heard)) => heard.fades = Some(-FADE),
            None if gain > 0.01 => {
                let heard = Heard {
                    channel: Channel::Environment,
                    gain,
                    level: 0.,
                    fades: Some(FADE),
                };
                commands.spawn((
                    Steady(key),
                    heard,
                    AudioPlayer::<AudioSource>(server.load(path(key))),
                    PlaybackSettings::LOOP.with_volume(Volume::SILENT),
                ));
            }
            None => {}
        }
    }
}

/// What the music is for. Nothing that happens during a match changes it (12.53).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Occasion {
    Menus,
    Match,
    Over { won: bool },
}

fn occasion(desk: &Desk, menu: &Menu) -> Occasion {
    if desk.info.is_none() {
        return Occasion::Menus;
    }
    match desk.result() {
        None => Occasion::Match,
        // On a shared device somebody at it has won.
        Some(Outcome::Won { winner, .. }) if !menu.shared() => Occasion::Over {
            won: desk.you.is_none_or(|me| me == winner),
        },
        Some(Outcome::Won { .. }) => Occasion::Over { won: true },
        Some(_) => Occasion::Over { won: false },
    }
}

pub fn music(
    desk: Res<Desk>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    server: Res<AssetServer>,
    mut sounds: ResMut<Sounds>,
    mut playing: Query<(&Steady, &mut Heard)>,
    mut last: Local<Option<Occasion>>,
    mut commands: Commands,
) {
    let now = occasion(&desk, &menu);
    let new = last.replace(now) != Some(now);
    let mut here = false;
    for (steady, mut heard) in &mut playing {
        if steady.0.starts_with("music/") {
            if new {
                heard.fades = Some(-FADE);
            }
            here |= !new && heard.fades.is_none_or(|way| way > 0.);
        }
    }
    let track = match now {
        Occasion::Menus => MENU_MARCH,
        Occasion::Match => {
            if !new && here {
                return;
            }
            let next = sounds.pick(&MARCHES);
            MARCHES
                .into_iter()
                .find(|it| *it == next)
                .expect("one of them")
        }
        Occasion::Over { won: true } => "music/victory",
        Occasion::Over { won: false } => "music/defeat",
    };
    let over = matches!(now, Occasion::Over { .. });
    // The piece for the result plays once.
    if here || over && !new {
        return;
    }
    if over && free(&menu, &settings) {
        let won = matches!(now, Occasion::Over { won: true });
        let said = if won {
            "voice/general-win"
        } else {
            "voice/general-defeat"
        };
        sounds.add(said, Channel::Voices, 1., None, 2.);
    }
    let mode = match now {
        Occasion::Menus => PlaybackMode::Loop,
        _ => PlaybackMode::Despawn,
    };
    let heard = Heard {
        channel: Channel::Music,
        gain: 1.,
        level: if over { 1. } else { 0. },
        fades: Some(FADE),
    };
    let settings = PlaybackSettings {
        mode,
        volume: Volume::SILENT,
        ..default()
    };
    commands.spawn((
        Steady(track),
        heard,
        AudioPlayer::<AudioSource>(server.load(path(track))),
        settings,
    ));
}

/// Starts everything that was asked for, at its place on the screen.
pub fn start(
    time: Res<Time>,
    server: Res<AssetServer>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    mut desk: ResMut<Desk>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Gliding>>,
    mut sounds: ResMut<Sounds>,
    mut waiting: Query<(Entity, &mut Waiting)>,
    playing: Query<(&Heard, Has<Steady>)>,
    mut low: Local<bool>,
    mut commands: Commands,
) {
    let seconds = time.delta_secs();
    sounds.quiet -= seconds;
    let is_free = free(&menu, &settings);
    let mut cues = std::mem::take(&mut sounds.cues);
    if desk.screen.is_some() {
        // Only for the player whose timer it is (12.55).
        let left = desk.seconds();
        let screen = desk.bypass_change_detection().screen.as_mut();
        let screen = screen.expect("just seen");
        cues.append(&mut screen.cues);
        let mine = screen.known.turn.is_some() && !screen.watching();
        let is_low = mine && left.is_some_and(|left| left < 10);
        if is_low && !std::mem::replace(&mut *low, is_low) {
            cues.push(Cue::LowTime);
        }
        *low = is_low;
    }
    let talking = playing
        .iter()
        .any(|(heard, _)| heard.channel == Channel::Voices)
        || waiting
            .iter()
            .any(|(_, wait)| wait.0.channel == Channel::Voices);
    if is_free && let Some(info) = &desk.info {
        sounds.speak(cues, &info.data, talking);
    }
    let effects = playing.iter();
    let effects = effects.filter(|(heard, steady)| heard.channel == Channel::Effects && !steady);
    let mut effects = effects.count();
    let mut begin = |play: &Play, commands: &mut Commands| {
        if !allowed(play.channel, &menu, &settings) {
            return;
        }
        if play.channel == Channel::Effects {
            effects += 1;
            if effects > MOST_EFFECTS {
                return;
            }
        }
        let (camera, eye) = *camera;
        let place = play.at.map(|at| {
            let size = window.size();
            let there = camera.world_to_viewport(eye, at).unwrap_or(size / 2.);
            (there / size.max(Vec2::ONE) - 0.5) * 2.
        });
        // What happens beside the screen is far away.
        let near = place.map_or(1., |at| {
            1. / (1. + (at.abs().max_element() - 1.).max(0.) * 1.5)
        });
        let gain = play.gain * near;
        let volume = Volume::Linear(loudness(&settings, play.channel) * gain);
        let heard = Heard {
            channel: play.channel,
            gain,
            level: 1.,
            fades: None,
        };
        // Near enough to the ears that only the side changes.
        let side = place.map_or(0., |at| at.x.clamp(-1., 1.) * 0.5);
        commands.spawn((
            heard,
            Transform::from_xyz(side, 0., -0.3),
            AudioPlayer::<AudioSource>(server.load(path(&play.name))),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume,
                spatial: place.is_some(),
                ..default()
            },
        ));
    };
    for play in std::mem::take(&mut sounds.queue) {
        if play.wait > 0. {
            commands.spawn(Waiting(play));
        } else {
            begin(&play, &mut commands);
        }
    }
    for (entity, mut wait) in &mut waiting {
        wait.0.wait -= seconds;
        // The board may have been covered meanwhile.
        let stale = desk.screen.is_none() && wait.0.at.is_some() && !menu.scenic(&desk);
        if stale || wait.0.wait <= 0. {
            if !stale {
                begin(&wait.0, &mut commands);
            }
            commands.entity(entity).despawn();
        }
    }
}

/// Follows the settings at once and lets sounds come and go softly.
pub fn mix(
    time: Res<Time>,
    menu: Res<Menu>,
    desk: Res<Desk>,
    settings: Res<Settings>,
    mut playing: Query<(
        Entity,
        &mut Heard,
        Option<&mut AudioSink>,
        Option<&mut SpatialAudioSink>,
    )>,
    mut behind: Local<f32>,
    mut commands: Commands,
) {
    let talking = playing
        .iter()
        .any(|(_, heard, ..)| heard.channel == Channel::Voices);
    let wanted = if talking { BEHIND_VOICE } else { 1. };
    if *behind == 0. {
        *behind = 1.;
    }
    *behind += (wanted - *behind) * (1. - (-6. * time.delta_secs()).exp());
    // Whatever belongs to a player's screen ends when it is covered.
    let covered = desk.info.is_some() && desk.cover.is_some();
    for (entity, mut heard, plain, spatial) in &mut playing {
        let kept = matches!(heard.channel, Channel::Music | Channel::Menus);
        let ends = covered && !kept && menu.page.is_none();
        if (ends || !allowed(heard.channel, &menu, &settings))
            && heard.fades.is_none_or(|way| way > 0.)
        {
            heard.fades = Some(-0.3);
        }
        if let Some(way) = heard.fades {
            heard.level = (heard.level + time.delta_secs() / way).clamp(0., 1.);
            if heard.level <= 0. && way < 0. {
                commands.entity(entity).despawn();
                continue;
            }
        }
        let mut volume = loudness(&settings, heard.channel) * heard.gain * heard.level;
        if heard.channel == Channel::Music {
            volume *= *behind;
        }
        let volume = Volume::Linear(volume);
        if let Some(mut sink) = plain {
            sink.set_volume(volume);
        }
        if let Some(mut sink) = spatial {
            sink.set_volume(volume);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, fs, path::Path};

    use rules::{board::Tile, data::BUILT_IN};
    use view::{Seen, SeenShot};

    use super::*;

    fn data() -> Data {
        Data::load(&BUILT_IN).unwrap()
    }

    #[test]
    fn units_speak_with_the_voice_that_was_made_for_them() {
        let cast = include_str!("../../../asset-src/audio/scripts/speakers.py");
        for (speaker, units) in SPEAKERS {
            let start = cast.find(&format!("'{speaker}'")).expect(speaker);
            let entry = cast[start..].lines().next().unwrap_or_default();
            assert!(
                entry.contains(&format!("'{}'", units.join(" "))),
                "{speaker}"
            );
        }
    }

    #[test]
    fn every_sound_has_its_file_and_every_file_its_use() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio");
        let mut there = BTreeSet::new();
        for folder in fs::read_dir(&root).unwrap() {
            let folder = folder.unwrap();
            for file in fs::read_dir(folder.path()).unwrap() {
                let file = file.unwrap().path();
                let stem = file.file_stem().unwrap().to_str().unwrap();
                let folder = folder.file_name();
                there.insert(format!("{}/{stem}", folder.to_str().unwrap()));
            }
        }
        let all: BTreeSet<String> = everything(&data()).into_iter().collect();
        assert_eq!(all, there);
    }

    #[test]
    fn every_unit_has_ten_lines_or_more_and_two_sounds_for_each_weapon() {
        let data = data();
        for (index, unit) in data.units.iter().enumerate() {
            let speaker = speaker(UnitId(index), &data);
            for what in ["select", "move", "attack"] {
                assert!(count(&format!("voice/{speaker}-{what}")) >= 10);
            }
            assert!(count(motion(UnitId(index), &data)) >= 2, "{}", unit.id);
        }
        for weapon in &data.weapons {
            assert!(count(report(&weapon.id)) >= 2, "{}", weapon.id);
        }
        assert_eq!(report("missile_submarine_torpedo"), "effect/torpedo");
        assert_eq!(report("battle_tank_cannon"), "effect/cannon");
        assert_eq!(report("howitzer_explosive"), "effect/heavy-gun");
        assert_eq!(report("bomber_explosive"), "effect/rocket");
    }

    #[test]
    fn all_lines_come_before_one_comes_again() {
        let mut sounds = Sounds::default();
        let keys = ["voice/tanker-select", "voice/unit-tank"];
        let mut last = String::new();
        for _ in 0..20 {
            let round: Vec<String> = (0..14).map(|_| sounds.pick(&keys)).collect();
            assert_ne!(round[0], last);
            last.clone_from(&round[13]);
            assert_eq!(round.into_iter().collect::<BTreeSet<_>>().len(), 14);
        }
    }

    #[test]
    fn only_what_is_seen_and_matters_is_heard() {
        let (me, other) = (PlayerId(0), PlayerId(1));
        let seen = |number, owner| Seen {
            actor: Actor(number),
            owner: Some(owner),
            kind: Kind::Unit(UnitId(0)),
            tile: Tile::new(1, 1),
            layer: rules::board::Layer::Ground,
        };
        let shot = |shooter, target| {
            ShownEvent::Shot(SeenShot {
                shooter,
                weapon: WeaponId(0),
                target,
            })
        };
        let cue = |event: &ShownEvent| table(event, me, |_| false);
        let kill = shot(Some(seen(1, me)), Some((seen(2, other), 40, 0)));
        assert_eq!(cue(&kill), Some(Cue::Killed(UnitId(0))));
        // A loss sounds the same whether or not the shooter was seen.
        for shooter in [None, Some(seen(2, other))] {
            let loss = shot(shooter, Some((seen(1, me), 40, 0)));
            assert_eq!(cue(&loss), Some(Cue::Loss));
        }
        assert_eq!(cue(&shot(Some(seen(2, other)), None)), None);
        let actor = Actor(2);
        assert_eq!(cue(&ShownEvent::MarkerCleared { actor }), None);
        assert_eq!(
            cue(&ShownEvent::LostSight {
                actor,
                marker: None
            }),
            None
        );
    }

    #[test]
    fn a_skip_gives_one_alert_and_one_voice() {
        let mut sounds = Sounds::default();
        let cues = vec![Cue::Sighting, Cue::Loss, Cue::Loss, Cue::Killed(UnitId(0))];
        sounds.speak(cues, &data(), false);
        let names: Vec<&str> = sounds.queue.iter().map(|it| it.name.as_str()).collect();
        assert_eq!(names.len(), 2);
        assert_eq!(names[0], "alert/loss");
        assert!(names[1].starts_with("voice/general-loss"));
    }

    #[test]
    fn opponents_on_one_device_hear_nothing_that_tells() {
        let mut settings = Settings::default();
        let folder = std::path::PathBuf::from("/nowhere");
        let mut menu = Menu::new(folder, None);
        assert!(free(&menu, &settings));
        menu.share();
        assert!(!free(&menu, &settings));
        menu.page = None;
        for channel in Channel::ALL {
            let heard = matches!(channel, Channel::Music | Channel::Menus);
            assert_eq!(allowed(channel, &menu, &settings), heard);
        }
        settings.headphones = true;
        assert!(free(&menu, &settings) && allowed(Channel::Effects, &menu, &settings));
    }
}
