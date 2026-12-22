//! The stage 2 drawing test (13.43, 13.46). Draws many units at once on a 64 × 64 board with
//! everything in sight and moving, then prints frame times.
//!
//!     cargo run --release --locked -- <simple|abrams|detailed> <count> [picture.png [zoom]]
//!
//! `WGPU_ADAPTER_NAME` picks a graphics card by part of its name.

use std::{env, f32::consts::TAU, process, time::Instant};

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    gltf::GltfMaterialName,
    math::Affine2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{
        renderer::RenderAdapterInfo,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{PresentMode, WindowResolution},
};

const BOARD: usize = 64;
const PIECE: usize = 16;
/// Frames left out while everything loads and settles.
const WARM_UP: f32 = 3.;
const MEASURED: f32 = 8.;
/// The Abrams is 5.5 long, so this fits it on a tile of 1.
const SCALE: f32 = 0.155;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Simple,
    Abrams,
    Detailed,
}

#[derive(Resource)]
struct Test {
    kind: Kind,
    count: usize,
    picture: Option<String>,
    /// Above 1 looks closer, to judge the model instead of the speed.
    zoom: f32,
}

#[derive(Resource)]
struct Look {
    team: [Handle<StandardMaterial>; 4],
    graph: Handle<AnimationGraph>,
    clips: Vec<AnimationNodeIndex>,
}

/// A unit that drives back and forth on its tile.
#[derive(Component)]
struct Unit {
    index: usize,
    home: Vec3,
}

#[derive(Component)]
struct Turret;

#[derive(Component)]
struct Track(f32);

#[derive(Component)]
struct Ready;

#[derive(Resource, Default)]
struct Frames {
    all_ready: Option<Instant>,
    last: Option<Instant>,
    times: Vec<f32>,
}

fn main() {
    let words: Vec<String> = env::args().skip(1).collect();
    let kind = match words.first().map(String::as_str) {
        Some("simple") => Kind::Simple,
        Some("abrams") => Kind::Abrams,
        Some("detailed") => Kind::Detailed,
        _ => {
            eprintln!("drawing <simple|abrams|detailed> <count> [picture.png [zoom]]");
            process::exit(1);
        }
    };
    let count = words.get(1).and_then(|word| word.parse().ok());
    let test = Test {
        kind,
        count: count.unwrap_or(480),
        picture: words.get(2).cloned(),
        zoom: words
            .get(3)
            .and_then(|word| word.parse().ok())
            .unwrap_or(1.),
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Field General  |  Drawing test".into(),
                        resolution: WindowResolution::new(1920, 1080)
                            .with_scale_factor_override(1.),
                        // Measure the work, not the screen's refresh rate.
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(test)
        .init_resource::<Frames>()
        .add_systems(Startup, setup)
        .add_systems(Update, (prepare, drive, measure))
        .run();
}

fn setup(
    mut commands: Commands,
    test: Res<Test>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let shades = [
        [33, 133, 245],
        [224, 42, 50],
        [16, 179, 109],
        [152, 68, 236],
    ];
    let team = shades.map(|[r, g, b]| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.54,
            ..default()
        })
    });

    let ground = materials.add(StandardMaterial {
        perceptual_roughness: 0.95,
        ..default()
    });
    for x in (0..BOARD).step_by(PIECE) {
        for z in (0..BOARD).step_by(PIECE) {
            commands.spawn((
                Mesh3d(meshes.add(terrain(x, z))),
                MeshMaterial3d(ground.clone()),
            ));
        }
    }

    let model = match test.kind {
        Kind::Detailed => "models/abrams-rigged.glb",
        _ => "models/abrams-game.glb",
    };
    // `Fire` is the only clip of the game version. The detailed one also needs both tracks.
    let clips = if test.kind == Kind::Detailed {
        0..3
    } else {
        0..1
    };
    let (graph, clips) = AnimationGraph::from_clips(
        clips.map(|i| server.load(GltfAssetLabel::Animation(i).from_asset(model))),
    );
    commands.insert_resource(Look {
        team: team.clone(),
        graph: graphs.add(graph),
        clips,
    });
    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(model));
    let hull = meshes.add(Cuboid::new(0.8, 0.22, 0.5));
    let top = meshes.add(Cuboid::new(0.4, 0.16, 0.36));
    let barrel = meshes.add(Cuboid::new(0.4, 0.06, 0.06));
    let armor = materials.add(Color::srgb_u8(130, 148, 84));

    // As close to the shape of the screen as whole rows allow.
    let columns = ((test.count as f32 * 1.5).sqrt().ceil() as usize).max(1);
    let gap = (BOARD as f32 / columns as f32).floor().clamp(1., 2.);
    let rows = test.count.div_ceil(columns);
    let middle = BOARD as f32 / 2.;
    for index in 0..test.count {
        let x = (index % columns) as f32 - (columns as f32 - 1.) / 2.;
        let z = (index / columns) as f32 - (rows as f32 - 1.) / 2.;
        let home = Vec3::new(middle + x * gap, 0., middle + z * gap);
        let unit = Unit { index, home };
        if test.kind == Kind::Simple {
            commands
                .spawn((
                    unit,
                    Ready,
                    Transform::from_translation(home),
                    Visibility::default(),
                ))
                .with_children(|parts| {
                    parts.spawn((
                        Mesh3d(hull.clone()),
                        MeshMaterial3d(armor.clone()),
                        Transform::from_xyz(0., 0.15, 0.),
                    ));
                    parts
                        .spawn((
                            Turret,
                            Mesh3d(top.clone()),
                            MeshMaterial3d(team[index % 4].clone()),
                            Transform::from_xyz(0., 0.34, 0.),
                        ))
                        .with_child((
                            Mesh3d(barrel.clone()),
                            MeshMaterial3d(armor.clone()),
                            Transform::from_xyz(0.38, 0., 0.),
                        ));
                });
        } else {
            let place = Transform::from_translation(home).with_scale(Vec3::splat(SCALE));
            commands.spawn((unit, WorldAssetRoot(scene.clone()), place));
        }
    }

    let half = (columns as f32 / 16. * 9.).max(rows as f32) * gap / 2. + 1.;
    let angle = 25f32.to_radians();
    let distance = half / (angle / 2.).tan() / test.zoom;
    let center = Vec3::new(middle, 0., middle);
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: angle,
            ..default()
        }),
        Transform::from_translation(center + Vec3::new(0., 0.85, 0.53).normalize() * distance)
            .looking_at(center, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 12000.,
            ..default()
        },
        Transform::from_xyz(4., 9., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// One 16 × 16 piece of the board with a color for each tile.
fn terrain(x0: usize, z0: usize) -> Mesh {
    let (mut places, mut normals, mut colors, mut order) = (vec![], vec![], vec![], vec![]);
    for x in x0..x0 + PIECE {
        for z in z0..z0 + PIECE {
            let shade = 0.9 + 0.1 * ((x + z) % 2) as f32;
            let start = places.len() as u32;
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                places.push([(x + dx) as f32 - 0.5, 0., (z + dz) as f32 - 0.5]);
                normals.push([0., 1., 0.]);
                colors.push([0.32 * shade, 0.42 * shade, 0.2 * shade, 1.]);
            }
            order.extend([0, 1, 2, 0, 2, 3].map(|corner| start + corner));
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(order))
}

/// Once a model has loaded, paints it, gives it its own tracks and starts its clips.
fn prepare(
    mut commands: Commands,
    look: Res<Look>,
    units: Query<(Entity, &Unit), Without<Ready>>,
    children: Query<&Children>,
    names: Query<&Name>,
    paints: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut players: Query<&mut AnimationPlayer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (root, unit) in &units {
        if children.get(root).is_err() {
            continue;
        }
        for part in children.iter_descendants(root) {
            if names.get(part).is_ok_and(|name| name.as_str() == "Turret") {
                commands.entity(part).insert(Turret);
                commands.entity(root).insert(Ready);
            }
            if let Ok((name, paint)) = paints.get(part) {
                if name.0 == "Team" {
                    let paint = look.team[unit.index % 4].clone();
                    commands.entity(part).insert(MeshMaterial3d(paint));
                } else if name.0.starts_with("Track") {
                    // The worst case: every tank moves, so none can share its tracks.
                    let own = materials
                        .get(&paint.0)
                        .expect("loaded with the model")
                        .clone();
                    let own = MeshMaterial3d(materials.add(own));
                    commands.entity(part).insert((own, Track(1.)));
                }
            }
            if let Ok(mut player) = players.get_mut(part) {
                commands
                    .entity(part)
                    .insert(AnimationGraphHandle(look.graph.clone()));
                for &clip in &look.clips {
                    player
                        .play(clip)
                        .repeat()
                        .seek_to(unit.index as f32 * 0.37 % 1.7);
                }
            }
            // Baked clips can move parts past the bounds Bevy worked out for them.
            commands.entity(part).insert(NoFrustumCulling);
        }
    }
}

fn drive(
    time: Res<Time>,
    mut units: Query<(&Unit, &mut Transform), Without<Turret>>,
    mut turrets: Query<&mut Transform, With<Turret>>,
    tracks: Query<(&Track, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs();
    for (unit, mut place) in &mut units {
        let phase = now + unit.index as f32 * 0.7;
        place.translation = unit.home + Vec3::X * 0.3 * phase.sin();
        place.rotation = Quat::from_rotation_y(0.4 * (phase * 0.5).cos());
    }
    for (index, mut place) in turrets.iter_mut().enumerate() {
        place.rotation = Quat::from_rotation_y((now * 0.2 + index as f32 * 0.13) % TAU);
    }
    for (track, paint) in &tracks {
        if let Some(mut paint) = materials.get_mut(&paint.0) {
            paint.uv_transform = Affine2::from_translation(Vec2::Y * (now * 3. * track.0).fract());
        }
    }
}

fn measure(
    mut commands: Commands,
    test: Res<Test>,
    adapter: Res<RenderAdapterInfo>,
    units: Query<(), With<Ready>>,
    drawn: Query<(), With<Mesh3d>>,
    window: Query<&Window>,
    mut frames: ResMut<Frames>,
    mut exit: MessageWriter<AppExit>,
    mut finished: Local<Option<Instant>>,
) {
    let now = Instant::now();
    if let Some(finished) = *finished {
        // Leave time to write the picture.
        if finished.elapsed().as_secs_f32() > 1.5 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if units.iter().count() < test.count {
        return;
    }
    let ready = *frames.all_ready.get_or_insert(now);
    let since = now.duration_since(ready).as_secs_f32();
    if let Some(last) = frames.last.replace(now)
        && since > WARM_UP
    {
        frames
            .times
            .push(now.duration_since(last).as_secs_f32() * 1000.);
    }
    if since < WARM_UP + MEASURED {
        return;
    }
    let mut times = frames.times.clone();
    times.sort_by(f32::total_cmp);
    let average = times.iter().sum::<f32>() / times.len() as f32;
    let slow = times[times.len() * 99 / 100];
    let worst = times[times.len() - 1];
    let size = window.iter().next().map(|window| window.physical_size());
    println!(
        "{:?} x{} on {} at {}: {:.0} fps average ({average:.2} ms), 1 in 100 frames {slow:.2} ms, \
         worst {worst:.2} ms, {} drawn parts",
        test.kind,
        test.count,
        adapter.name,
        size.map_or("?".into(), |size| format!("{}x{}", size.x, size.y)),
        1000. / average,
        drawn.iter().count(),
    );
    if let Some(path) = &test.picture {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
    }
    *finished = Some(now);
}
