//! Shows every model named in `assets/models/units.ron` and `buildings.ron`.
//!
//!     cargo run --locked -- [id]                             look at one model, starting with `id`
//!     cargo run --locked -- --try <folder> <id> <clip>…    press keys and buttons by itself, save the window
//!     cargo run --locked -- --save <kind> <folder> <id>…     save pictures and quit
//!
//! Kinds of picture: `teams` (two teams), `clips` (frames of every clip), `zoom` (match size, all
//! four diagonals, beside the Abrams), `family` (all given models on one sheet).

mod board;
mod rehearse;
mod save;

use std::{
    env, fs,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use bevy::{
    gltf::{Gltf, GltfMaterialName},
    light::CascadeShadowConfigBuilder,
    math::Affine2,
    platform::collections::HashMap,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    ui_widgets::{Activate, ActivateOnPress, Button},
    window::WindowResolution,
};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Clip {
    pub name: String,
    pub seconds: f32,
    pub loops: bool,
    pub distance: f32,
    pub then: String,
}

#[derive(Deserialize, Clone)]
pub struct Weapon {
    pub clip: String,
    pub shots: Vec<f32>,
    pub muzzles: Vec<String>,
    pub turrets: Vec<String>,
    pub guns: Vec<String>,
    pub elevation: (f32, f32),
}

#[derive(Deserialize, Clone)]
pub struct Entry {
    pub id: String,
    pub file: String,
    pub scale: f32,
    pub domain: String,
    pub clips: Vec<Clip>,
    pub weapons: Vec<Weapon>,
    pub track_length: f32,
    /// Nodes where smoke leaves, along their +X.
    #[serde(default)]
    pub exhausts: Vec<String>,
    /// Where a unit stands on a building, in model units, and how much smaller it is drawn.
    #[serde(default)]
    pub stand: (f32, f32, f32),
    #[serde(default)]
    pub stand_scale: f32,
    #[serde(default)]
    pub tiers: bool,
}

impl Entry {
    pub fn clip(&self, name: &str) -> Option<&Clip> {
        self.clips.iter().find(|clip| clip.name == name)
    }
}

type Graph = (Handle<AnimationGraph>, HashMap<String, AnimationNodeIndex>);

#[derive(Resource)]
pub struct Catalog {
    pub entries: Vec<Entry>,
    files: Vec<Handle<Gltf>>,
    graphs: HashMap<usize, Graph>,
}

impl Catalog {
    pub fn index(&self, id: &str) -> Option<usize> {
        self.entries.iter().position(|it| it.id == id)
    }
}

/// The set shades from the model guide, then the look of a neutral owner.
const TEAMS: [(&str, [u8; 3]); 5] = [
    ("Blue", [0x21, 0x85, 0xf5]),
    ("Red", [0xe0, 0x2a, 0x32]),
    ("Green", [0x10, 0xb3, 0x6d]),
    ("Purple", [0x98, 0x44, 0xec]),
    ("Neutral", [0xa5, 0xa8, 0xaa]),
];

#[derive(Resource)]
struct Paint(Vec<Handle<StandardMaterial>>);

/// One model on the board.
#[derive(Component, Clone)]
pub struct Actor {
    pub entry: usize,
    pub team: usize,
    /// The clip to show, and a fixed time in it when posing for a picture.
    pub clip: String,
    pub at: Option<f32>,
    /// Model units driven so far, for `Move` and the tracks.
    pub driven: f32,
    /// Yaw and elevation in radians.
    pub aim: (f32, f32),
    pub advanced: bool,
}

impl Actor {
    pub fn new(entry: usize, team: usize) -> Self {
        Self {
            entry,
            team,
            clip: "Idle".into(),
            at: None,
            driven: 0.,
            aim: (0., 0.),
            advanced: true,
        }
    }
}

/// Found parts of a loaded model.
#[derive(Component)]
pub struct Rig {
    player: Entity,
    names: HashMap<String, Entity>,
    rest: HashMap<String, Quat>,
    tracks: Vec<Handle<StandardMaterial>>,
    shown: String,
}

#[derive(Component)]
struct Player;

/// How the player's model is being shown.
#[derive(Resource, Default)]
struct Show {
    current: usize,
    restart: bool,
    /// The loop to return to after a one-shot, such as `Submerged`.
    state: String,
    last: String,
    heading: f32,
    place: Vec3,
    flashed: usize,
}

#[derive(Component)]
struct Flash(f32);

#[derive(Component)]
struct Panel;

#[derive(Component)]
enum Press {
    Clip(String),
    Step(isize),
    Team(usize),
    Tier,
    Reset,
}

fn root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))
}

fn read() -> Vec<Entry> {
    let mut all = Vec::new();
    for name in ["units.ron", "buildings.ron"] {
        let path = root().join("models").join(name);
        let shown = path.display();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{shown}: {e}"));
        let some: Vec<Entry> = ron::from_str(&text).unwrap_or_else(|e| panic!("{shown}: {e}"));
        all.extend(some);
    }
    all
}

fn main() {
    let words: Vec<String> = env::args().skip(1).collect();
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: root().to_string_lossy().into(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Field General  |  Models".into(),
                    resolution: WindowResolution::new(1280, 800),
                    ..default()
                }),
                ..default()
            }),
    )
    .insert_resource(GlobalAmbientLight {
        brightness: 230.,
        ..default()
    })
    .insert_resource(ClearColor(Color::srgb_u8(140, 162, 186)))
    .insert_resource(bevy::light::DirectionalLightShadowMap { size: 4096 })
    .insert_resource(Catalog {
        entries: read(),
        files: vec![],
        graphs: default(),
    })
    .add_systems(Startup, (prepare, board::prepare))
    .add_systems(Update, board::lay)
    .add_systems(Last, pace)
    .add_systems(Update, (connect, dress, animate).chain());
    if words.first().is_some_and(|word| word == "--save") {
        app.insert_resource(save::Job::new(&words[1..]))
            .add_systems(Update, save::step.before(connect));
    } else {
        let mut words = &words[..];
        if let [first, folder, id, clips @ ..] = words
            && first == "--try"
        {
            app.insert_resource(rehearse::Plan {
                folder: folder.clone(),
                clips: clips.to_vec(),
            })
            .add_systems(Update, rehearse::act.before(control));
            words = std::slice::from_ref(id);
        }
        let current = words.first().map_or(0, |id| {
            let catalog = app.world().resource::<Catalog>();
            catalog.index(id).unwrap_or_else(|| panic!("no model {id}"))
        });
        app.insert_resource(Show {
            current,
            restart: true,
            ..default()
        })
        .add_systems(Startup, stage)
        .add_systems(
            Update,
            (control, change, flash, follow).chain().before(connect),
        )
        .add_observer(press);
    }
    app.run();
}

/// At most 60 frames per second, so that the viewer leaves the graphics card to others.
fn pace(mut last: Local<Option<Instant>>) {
    let frame = Duration::from_millis(16);
    if let Some(last) = *last {
        thread::sleep(frame.saturating_sub(last.elapsed()));
    }
    *last = Some(Instant::now());
}

fn prepare(
    mut catalog: ResMut<Catalog>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let files = catalog.entries.iter().map(|it| server.load(&it.file));
    catalog.files = files.collect();
    let paint = TEAMS.map(|(_, [r, g, b])| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.54,
            ..default()
        })
    });
    commands.insert_resource(Paint(paint.into()));
    for (light, from, shadows) in [
        (3100., Vec3::new(-5., 3., 2.), false),
        (10500., Vec3::new(4., 9., 5.), true),
    ] {
        commands.spawn((
            DirectionalLight {
                shadow_maps_enabled: shadows,
                illuminance: light,
                ..default()
            },
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                maximum_distance: 60.,
                ..default()
            }
            .build(),
            Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
}

/// Spawns the scene of new actors and finds their parts once it has loaded.
#[allow(clippy::too_many_arguments)]
fn connect(
    mut commands: Commands,
    mut catalog: ResMut<Catalog>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    actors: Query<(Entity, &Actor, Has<Children>), Without<Rig>>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    names: Query<(&Name, &Transform)>,
    paints: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
) {
    for (root, actor, spawned) in &actors {
        let Some(file) = files.get(&catalog.files[actor.entry]) else {
            continue;
        };
        if !spawned {
            let scene = WorldAssetRoot(file.scenes[0].clone());
            commands.entity(root).with_child(scene);
            continue;
        }
        let mut parts = children.iter_descendants(root);
        let Some(player) = parts.find(|it| players.contains(*it)) else {
            continue;
        };
        let (graph, _) = catalog.graphs.entry(actor.entry).or_insert_with(|| {
            let (mut graph, mut nodes) = (AnimationGraph::new(), HashMap::default());
            for (name, clip) in &file.named_animations {
                let node = graph.add_clip(clip.clone(), 1., graph.root);
                nodes.insert(name.to_string(), node);
            }
            (graphs.add(graph), nodes)
        });
        let graph = AnimationGraphHandle(graph.clone());
        commands.entity(player).insert(graph);
        let mut rig = Rig {
            player,
            names: default(),
            rest: default(),
            tracks: vec![],
            shown: String::new(),
        };
        for part in children.iter_descendants(root) {
            if let Ok((name, place)) = names.get(part) {
                rig.names.entry(name.to_string()).or_insert(part);
                rig.rest.entry(name.to_string()).or_insert(place.rotation);
            }
            if let Ok((name, paint)) = paints.get(part)
                && name.0.starts_with("Track")
            {
                // Each model moves its own tracks.
                let own = materials.get(&paint.0).cloned().unwrap_or_default();
                let own = materials.add(own);
                commands.entity(part).insert(MeshMaterial3d(own.clone()));
                rig.tracks.push(own);
            }
        }
        commands.entity(root).insert(rig);
    }
}

/// Team paint, tracks, aim and tier.
fn dress(
    catalog: Res<Catalog>,
    paint: Res<Paint>,
    actors: Query<(Entity, &Actor, &Rig)>,
    children: Query<&Children>,
    mut paints: Query<(&GltfMaterialName, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&mut Transform, &mut Visibility), Without<Actor>>,
) {
    for (root, actor, rig) in &actors {
        let entry = &catalog.entries[actor.entry];
        for part in children.iter_descendants(root) {
            if let Ok((name, mut own)) = paints.get_mut(part)
                && name.0 == "Team"
                && own.0 != paint.0[actor.team]
            {
                own.0 = paint.0[actor.team].clone();
            }
        }
        for track in &rig.tracks {
            if let Some(mut track) = materials.get_mut(track) {
                let along = (actor.driven / entry.track_length).rem_euclid(1.);
                track.uv_transform = Affine2::from_translation(Vec2::Y * along);
            }
        }
        for weapon in &entry.weapons {
            for (names, turn) in [
                (&weapon.turrets, Quat::from_rotation_y(actor.aim.0)),
                (&weapon.guns, Quat::from_rotation_z(actor.aim.1)),
            ] {
                for name in names {
                    let part = rig.names.get(name).copied();
                    if let Some(Ok((mut place, _))) = part.map(|it| parts.get_mut(it)) {
                        place.rotation = rig.rest[name] * turn;
                    }
                }
            }
        }
        if entry.tiers {
            let part = rig.names.get("Advanced").copied();
            if let Some(Ok((_, mut seen))) = part.map(|it| parts.get_mut(it)) {
                *seen = if actor.advanced {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

fn animate(
    catalog: Res<Catalog>,
    mut actors: Query<(&Actor, &mut Rig)>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (actor, mut rig) in &mut actors {
        let entry = &catalog.entries[actor.entry];
        let graph = catalog.graphs.get(&actor.entry);
        let node = graph.and_then(|(_, nodes)| nodes.get(&actor.clip));
        let (Ok(mut player), Some(&node), Some(clip)) =
            (players.get_mut(rig.player), node, entry.clip(&actor.clip))
        else {
            continue;
        };
        if rig.shown != actor.clip {
            player.stop_all();
            rig.shown.clone_from(&actor.clip);
            let playing = player.start(node);
            if clip.loops {
                playing.repeat();
            }
        }
        if let Some(at) = actor.at {
            player.play(node).pause().set_seek_time(at);
        } else if clip.distance > 0. {
            let along = (actor.driven / clip.distance).rem_euclid(1.) * clip.seconds;
            player.play(node).pause().set_seek_time(along);
        }
    }
}

fn stage(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((Camera3d::default(), Transform::default()));
    let tile = meshes.add(Plane3d::default().mesh().size(1., 1.));
    let shades =
        [[190, 201, 158], [180, 192, 148]].map(|[r, g, b]| materials.add(Color::srgb_u8(r, g, b)));
    for x in -12..=12_i32 {
        for z in -12..=12_i32 {
            commands.spawn((
                Mesh3d(tile.clone()),
                MeshMaterial3d(shades[(x + z).rem_euclid(2) as usize].clone()),
                Transform::from_xyz(x as f32, -0.001, z as f32),
            ));
        }
    }
}

const PAPER: Color = Color::srgba(0.035, 0.055, 0.09, 0.92);
const HINTS: &str = "WASD  Drive     Arrows  Aim     Space / F  Fire, second weapon     P  Replay     1-5  Team     T  Tier     [ ]  Model     R  Reset     F12  Picture";

fn label(text: &str) -> impl Bundle {
    let font = TextFont {
        font_size: FontSize::Px(15.),
        ..default()
    };
    (Text::new(text), font)
}

fn button(press: Press, text: &str) -> impl Bundle {
    let node = Node {
        padding: UiRect::axes(px(10), px(4)),
        ..default()
    };
    let back = BackgroundColor(Color::srgb_u8(52, 72, 98));
    (
        Button,
        ActivateOnPress,
        press,
        node,
        back,
        children![label(text)],
    )
}

/// Rebuilds the models and the panel when another model is chosen.
#[allow(clippy::type_complexity)]
fn change(
    mut commands: Commands,
    mut show: ResMut<Show>,
    catalog: Res<Catalog>,
    old: Query<Entity, Or<(With<Actor>, With<Panel>)>>,
) {
    if !show.restart {
        return;
    }
    for it in &old {
        commands.entity(it).despawn();
    }
    let current = show.current;
    *show = Show {
        current,
        state: "Idle".into(),
        last: "Fire".into(),
        ..default()
    };
    let entry = &catalog.entries[current];
    let size = Transform::from_scale(Vec3::splat(entry.scale));
    commands.spawn((Actor::new(current, 0), Player, size, Visibility::default()));
    commands.spawn((
        Actor::new(current, 1),
        size.with_translation(Vec3::new(1., 0., -1.)),
        Visibility::default(),
    ));
    if let Some(tank) = catalog.index("tank")
        && let Some(place) = guest(entry, &catalog.entries[tank], Vec3::ZERO)
    {
        commands.spawn((Actor::new(tank, 0), place, Visibility::default()));
    }
    let row = || Node {
        column_gap: px(4),
        ..default()
    };
    let panel = Node {
        position_type: PositionType::Absolute,
        left: px(12),
        top: px(12),
        padding: UiRect::all(px(10)),
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    };
    commands
        .spawn((Panel, BackgroundColor(PAPER), panel))
        .with_children(|list| {
            list.spawn(label(&entry.id));
            list.spawn(row()).with_children(|row| {
                row.spawn(button(Press::Step(-1), "Previous"));
                row.spawn(button(Press::Step(1), "Next"));
                row.spawn(button(Press::Reset, "Reset"));
            });
            list.spawn(row()).with_children(|row| {
                for (i, (name, _)) in TEAMS.iter().enumerate() {
                    row.spawn(button(Press::Team(i), &name[..1]));
                }
                if entry.tiers {
                    row.spawn(button(Press::Tier, "Tier"));
                }
            });
            for clip in &entry.clips {
                list.spawn(button(Press::Clip(clip.name.clone()), &clip.name));
            }
        });
    let hints = Node {
        position_type: PositionType::Absolute,
        left: px(12),
        bottom: px(12),
        padding: UiRect::axes(px(14), px(8)),
        ..default()
    };
    commands.spawn((
        Panel,
        BackgroundColor(PAPER),
        hints,
        children![label(HINTS)],
    ));
}

/// The place of a unit on a building's tile.
pub fn guest(site: &Entry, unit: &Entry, tile: Vec3) -> Option<Transform> {
    let (x, y, z) = site.stand;
    let at = tile + Vec3::new(x, y, z) * site.scale;
    (site.stand_scale > 0.).then(|| {
        Transform::from_translation(at).with_scale(Vec3::splat(unit.scale * site.stand_scale))
    })
}

impl Show {
    fn play(&mut self, actor: &mut Actor, rig: &mut Rig, entry: &Entry, name: &str) {
        let Some(clip) = entry.clip(name) else {
            return;
        };
        actor.clip = name.into();
        // Start again even if the same clip is still playing.
        rig.shown.clear();
        self.last = name.into();
        self.flashed = 0;
        if clip.loops {
            self.state = name.into();
        } else if !clip.then.is_empty() {
            self.state.clone_from(&clip.then);
        }
    }

    fn step(&mut self, by: isize, count: usize) {
        self.current = (self.current + count).wrapping_add_signed(by) % count;
        self.restart = true;
    }
}

fn press(
    on: On<Activate>,
    presses: Query<&Press>,
    mut show: ResMut<Show>,
    catalog: Res<Catalog>,
    mut actor: Query<(&mut Actor, &mut Rig), With<Player>>,
) {
    let (Ok(press), Ok((mut actor, mut rig))) = (presses.get(on.entity), actor.single_mut()) else {
        return;
    };
    match press {
        Press::Clip(name) => {
            let entry = &catalog.entries[actor.entry];
            show.play(&mut actor, &mut rig, entry, name);
        }
        Press::Step(by) => show.step(*by, catalog.entries.len()),
        Press::Team(team) => actor.team = *team,
        Press::Tier => actor.advanced ^= true,
        Press::Reset => show.restart = true,
    }
}

fn axis(keys: &ButtonInput<KeyCode>, positive: KeyCode, negative: KeyCode) -> f32 {
    f32::from(i8::from(keys.pressed(positive)) - i8::from(keys.pressed(negative)))
}

fn control(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut show: ResMut<Show>,
    catalog: Res<Catalog>,
    mut actor: Query<(&mut Actor, &mut Rig, &mut Transform), With<Player>>,
    players: Query<&AnimationPlayer>,
) {
    use KeyCode::*;
    let Ok((mut actor, mut rig, mut place)) = actor.single_mut() else {
        return;
    };
    let entry = &catalog.entries[actor.entry];
    let dt = time.delta_secs().min(0.1);
    let again = show.last.clone();
    for (key, name) in [(Space, "Fire"), (KeyF, "Fire2"), (KeyP, &again)] {
        if keys.just_pressed(key) {
            show.play(&mut actor, &mut rig, entry, name);
        }
    }
    let digits = [Digit1, Digit2, Digit3, Digit4, Digit5];
    if let Some(team) = digits.iter().position(|key| keys.just_pressed(*key)) {
        actor.team = team;
    }
    if keys.just_pressed(KeyT) {
        actor.advanced ^= true;
    }
    if keys.just_pressed(KeyR) {
        show.restart = true;
    }
    if keys.just_pressed(BracketLeft) {
        show.step(-1, catalog.entries.len());
    }
    if keys.just_pressed(BracketRight) {
        show.step(1, catalog.entries.len());
    }
    if keys.just_pressed(F12) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("{}.png", entry.id)));
    }

    let (go, turn) = (axis(&keys, KeyW, KeyS), axis(&keys, KeyA, KeyD));
    // Submerged and beached vessels have their own way to move.
    let state = show.state.trim_start_matches("Move").to_string();
    let moving = if ["Submerged", "Beached"].contains(&state.as_str()) {
        format!("Move{state}")
    } else {
        "Move".into()
    };
    let idle = if state.is_empty() { "Idle" } else { &state };
    if entry.clip(&moving).is_some() && (go != 0. || turn != 0.) {
        show.heading += turn * 1.6 * dt;
        place.rotation = Quat::from_rotation_y(show.heading);
        // About a tile per second, slower than in a match, to judge the steps.
        let step = go * dt * 0.9;
        show.place += place.rotation * Vec3::X * step;
        actor.driven += step / entry.scale;
        if go == 0. {
            actor.driven += dt * 1.2;
        }
        actor.clip = moving;
        show.state = idle.into();
        show.last.clone_from(&actor.clip);
    } else if let Some(clip) = entry.clip(&actor.clip) {
        if clip.distance > 0. && show.state == actor.clip {
            // The button shows the cycle in place at an even speed.
            actor.driven += clip.distance / clip.seconds * dt;
        } else if clip.distance > 0.
            || !clip.loops
                && rig.shown == actor.clip
                && players.get(rig.player).is_ok_and(|it| it.all_finished())
        {
            actor.clip.clone_from(&show.state);
        }
    }
    // The game sets the altitude of aircraft, so the viewer does too.
    let grounded = show.state == "Parked";
    let up = if entry.domain == "air" && !grounded {
        0.45
    } else {
        0.
    };
    show.place.y += (up - show.place.y) * (dt * 4.).min(1.);
    place.translation = show.place;
    actor.aim.0 += axis(&keys, ArrowLeft, ArrowRight) * 1.6 * dt;
    let (low, high) = entry.weapons.first().map_or((0., 0.), |it| it.elevation);
    let higher = actor.aim.1 + axis(&keys, ArrowUp, ArrowDown) * 0.7 * dt;
    actor.aim.1 = higher.clamp(low.to_radians(), high.to_radians());
}

/// A short flash when a shot leaves. The game makes its own effects, this only marks the moment.
#[allow(clippy::too_many_arguments)]
fn flash(
    mut commands: Commands,
    time: Res<Time>,
    catalog: Res<Catalog>,
    mut show: ResMut<Show>,
    actor: Query<(&Actor, &Rig), With<Player>>,
    players: Query<&AnimationPlayer>,
    places: Query<&GlobalTransform>,
    mut old: Query<(Entity, &mut Flash)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (it, mut left) in &mut old {
        left.0 -= time.delta_secs();
        if left.0 <= 0. {
            commands.entity(it).despawn();
        }
    }
    let Ok((actor, rig)) = actor.single() else {
        return;
    };
    let mut weapons = catalog.entries[actor.entry].weapons.iter();
    let Some(weapon) = weapons.find(|it| it.clip == actor.clip) else {
        return;
    };
    let clock = players.get(rig.player).ok().and_then(|it| {
        let (_, playing) = it.playing_animations().next()?;
        Some(playing.seek_time())
    });
    let count = show.flashed;
    let due = weapon
        .shots
        .get(count)
        .is_some_and(|shot| clock >= Some(*shot));
    if rig.shown == actor.clip && due {
        let muzzle = &weapon.muzzles[count % weapon.muzzles.len()];
        if let Some(Ok(at)) = rig.names.get(muzzle).map(|it| places.get(*it)) {
            commands.spawn((
                Flash(0.09),
                Mesh3d(meshes.add(Sphere::new(0.05))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(1., 0.75, 0.3),
                    unlit: true,
                    ..default()
                })),
                Transform::from_translation(at.translation()),
            ));
        }
        show.flashed += 1;
    }
}

fn follow(show: Res<Show>, mut camera: Single<&mut Transform, (With<Camera3d>, Without<Actor>)>) {
    let target = show.place.with_y(0.25);
    let eye = Transform::from_translation(target + Vec3::new(1.5, 1.75, 1.9));
    **camera = eye.looking_at(target + Vec3::new(-0.25, 0., 0.), Vec3::Y);
}
