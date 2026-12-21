use bevy::{
    app::AnimationSystems,
    gltf::GltfMaterialName,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};

#[derive(Component, Clone, Copy)]
enum Team {
    Blue,
    Red,
    Green,
    Purple,
}

#[derive(Component)]
struct Player;

#[derive(Resource)]
struct Paint([Handle<StandardMaterial>; 4]);

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Field General  |  Howitzer test range".into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .add_systems(Update, prepare_effects)
        .add_systems(
            PostUpdate,
            face_camera
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        )
        .add_systems(
            Update,
            (connect_rig, change_team, paint_tanks, control, follow).chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let colors = [
        [33, 133, 245],
        [224, 42, 50],
        [16, 179, 109],
        [152, 68, 236],
    ];
    commands.insert_resource(Paint(colors.map(|[r, g, b]| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.54,
            ..default()
        })
    })));
    let tank = server.load(GltfAssetLabel::Scene(0).from_asset(MODEL));
    let (graph, nodes) = AnimationGraph::from_clips(
        (0..4).map(|i| server.load(GltfAssetLabel::Animation(i).from_asset(MODEL))),
    );
    commands.insert_resource(Clips {
        graph: graphs.add(graph),
        left: nodes[0],
        right: nodes[1],
        fire: nodes[2],
        demo: nodes[3],
    });
    commands.spawn((
        Text::new("WASD   Drive      Arrows   Aim      Space   Fire      1–4   Team      P   Replay      R   Reset"),
        TextFont { font_size: FontSize::Px(17.), ..default() },
        Node {
            position_type: PositionType::Absolute,
            bottom: px(18), left: px(18),
            padding: UiRect::axes(px(16), px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.055, 0.09, 0.92)),
    ));
    let marker = meshes.add(Cuboid::new(0.85, 0.008, 0.09));
    let stripe = materials.add(Color::srgb_u8(157, 178, 198));
    for x in -38..=38 {
        for z in [-15., -5., 5., 15.] {
            commands.spawn((
                Mesh3d(marker.clone()),
                MeshMaterial3d(stripe.clone()),
                Transform::from_xyz(x as f32 * 3., -0.006, z),
            ));
        }
    }
    commands.spawn((
        WorldAssetRoot(tank.clone()),
        Transform::from_translation(START),
        Team::Blue,
        Player,
    ));
    commands.spawn((
        WorldAssetRoot(tank),
        Transform::from_xyz(1.3, 0., -2.4),
        Team::Red,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(240., 240.))),
        MeshMaterial3d(materials.add(Color::srgb_u8(111, 134, 158))),
        Transform::from_xyz(0., -0.012, 0.),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(CAMERA).looking_at(Vec3::new(0.65, 1.85, 1.25), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 3100.,
            ..default()
        },
        Transform::from_xyz(-5., 3., 2.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 14500.,
            ..default()
        },
        Transform::from_xyz(4., 9., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

const MODEL: &str = "models/howitzer.glb";
const START: Vec3 = Vec3::new(-1.3, 0., 2.4);
const CAMERA: Vec3 = Vec3::new(7.4, 9.8, 13.7);
const TRACK_LENGTH: f32 = 11.94933;

#[derive(Resource)]
struct Clips {
    graph: Handle<AnimationGraph>,
    left: AnimationNodeIndex,
    right: AnimationNodeIndex,
    fire: AnimationNodeIndex,
    demo: AnimationNodeIndex,
}

#[derive(Component)]
struct Rig {
    animator: Entity,
    turret: Entity,
    gun: Entity,
    kick: Entity,
    body: Entity,
}

#[derive(Component)]
struct Controls {
    left: f32,
    right: f32,
    yaw: f32,
    elevation: f32,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            left: 0.,
            right: 0.,
            yaw: 0.,
            elevation: 24f32.to_radians(),
        }
    }
}

fn connect_rig(
    mut commands: Commands,
    clips: Res<Clips>,
    tanks: Query<Entity, (With<Player>, Without<Rig>)>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    names: Query<&Name>,
) {
    for tank in &tanks {
        let Some(animator) = children
            .iter_descendants(tank)
            .find(|e| players.contains(*e))
        else {
            continue;
        };
        let named = |label: &str| {
            children
                .iter_descendants(tank)
                .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == label))
        };
        if let (Some(turret), Some(gun), Some(kick), Some(body)) = (
            named("Turret"),
            named("Gun"),
            named("Kick"),
            named("Howitzer"),
        ) {
            commands
                .entity(animator)
                .insert(AnimationGraphHandle(clips.graph.clone()));
            commands.entity(tank).insert((
                Rig {
                    animator,
                    turret,
                    gun,
                    kick,
                    body,
                },
                Controls::default(),
            ));
        }
    }
}

#[derive(Component)]
struct Smoke;

fn prepare_effects(
    mut commands: Commands,
    parts: Query<(Entity, &GltfMaterialName, &ChildOf), Added<GltfMaterialName>>,
) {
    for (entity, material, parent) in &parts {
        match material.0.as_str() {
            "Smoke • soft ash" => {
                commands.entity(parent.parent()).insert(Smoke);
                commands
                    .entity(entity)
                    .insert((NotShadowCaster, NotShadowReceiver));
            }
            "Flame" | "White heat" => {
                commands.entity(entity).insert(NotShadowCaster);
            }
            _ => (),
        }
    }
}

// Smoke was baked facing the Blender camera. Reorient the cards when aiming.
fn face_camera(
    camera: Single<&Transform, (With<Camera3d>, Without<Smoke>)>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform, Without<Smoke>>,
    mut smoke: Query<(Entity, &mut Transform), With<Smoke>>,
) {
    for (entity, mut card) in &mut smoke {
        if card.scale.x <= 0. {
            continue;
        }
        let mut world = Quat::IDENTITY;
        for ancestor in parents.iter_ancestors(entity) {
            if let Ok(parent) = transforms.get(ancestor) {
                world = parent.rotation * world;
            }
        }
        card.rotation =
            world.inverse() * camera.rotation * Quat::from_rotation_x(90f32.to_radians());
    }
}

fn axis(keys: &ButtonInput<KeyCode>, positive: KeyCode, negative: KeyCode) -> f32 {
    (i8::from(keys.pressed(positive)) - i8::from(keys.pressed(negative))) as f32
}

impl Controls {
    fn drive(&mut self, hull: &mut Transform, distance: f32, turn: f32) {
        // Each belt travels a different arc around the center of the hull.
        self.left = (self.left + distance - turn * 1.27).rem_euclid(TRACK_LENGTH);
        self.right = (self.right + distance + turn * 1.27).rem_euclid(TRACK_LENGTH);
        hull.rotate_y(turn / 2.);
        hull.translation += hull.rotation * Vec3::X * distance;
        hull.rotate_y(turn / 2.);
    }
}

fn control(
    mut commands: Commands,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    clips: Res<Clips>,
    mut tanks: Query<(&Rig, &mut Controls, &mut Transform), With<Player>>,
    mut parts: Query<&mut Transform, Without<Player>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    use KeyCode::*;
    for (rig, mut state, mut hull) in &mut tanks {
        let Ok(mut player) = players.get_mut(rig.animator) else {
            continue;
        };
        if std::env::var_os("CAPTURE").is_some() {
            use bevy::render::view::screenshot::{Screenshot, save_to_disk};
            *frame += 1;
            let f = frame.saturating_sub(60);
            player
                .play(clips.demo)
                .pause()
                .set_seek_time(f.min(168) as f32 / 24.);
            if (60..229).contains(&*frame) {
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(format!("frames/{f:03}.png")));
            }
            if *frame == 255 {
                exit.write(AppExit::Success);
            }
            continue;
        }
        let preview = keys.just_pressed(KeyP);
        let replay = player.animation(clips.demo);
        if preview || keys.just_pressed(KeyR) || replay.is_some_and(|a| a.is_finished()) {
            *state = Controls::default();
            *hull = Transform::from_translation(START);
            player.stop_all();
            *parts.get_mut(rig.body).unwrap() = Transform::IDENTITY;
            if let Ok(mut kick) = parts.get_mut(rig.kick) {
                kick.rotation = Quat::IDENTITY;
            }
            if preview {
                player.start(clips.demo);
                continue;
            }
            // Restore the muzzle effects if reset happened halfway through a shot.
            player.start(clips.fire).pause().set_seek_time(0.);
        } else if replay.is_some() {
            continue;
        }
        let dt = time.delta_secs().min(0.1);
        state.drive(
            &mut hull,
            axis(&keys, KeyW, KeyS) * 3.8 * dt,
            axis(&keys, KeyA, KeyD) * 1.35 * dt,
        );
        state.yaw += axis(&keys, ArrowLeft, ArrowRight) * 1.7 * dt;
        state.elevation =
            (state.elevation + axis(&keys, ArrowUp, ArrowDown) * 0.85 * dt).clamp(0., 1.13446);
        if let Ok(mut t) = parts.get_mut(rig.turret) {
            t.rotation = Quat::from_rotation_y(state.yaw);
        }
        if let Ok(mut g) = parts.get_mut(rig.gun) {
            g.rotation = Quat::from_rotation_z(state.elevation);
        }
        for (node, travel) in [(clips.left, state.left), (clips.right, state.right)] {
            player
                .play(node)
                .pause()
                .set_seek_time(travel / TRACK_LENGTH * 4.);
        }
        if keys.just_pressed(Space) {
            // Show the flash even when a slow frame would skip the first few samples.
            player.start(clips.fire).pause().set_seek_time(1. / 24.);
        } else if let Some(shot) = player.animation_mut(clips.fire)
            && shot.is_paused()
            && shot.seek_time() > 0.
        {
            shot.resume();
        }
    }
}

fn follow(
    tank: Single<&Transform, With<Player>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    camera.translation = CAMERA + tank.translation - START;
}

#[test]
fn reversing_and_pivoting() {
    let mut state = Controls::default();
    let mut hull = Transform::default();
    state.drive(&mut hull, 2., 0.);
    state.drive(&mut hull, -2., 0.);
    assert_eq!(hull.translation, Vec3::ZERO);
    state.drive(&mut hull, 0., 1.);
    assert_eq!(hull.translation, Vec3::ZERO);
    assert!((state.left + state.right - TRACK_LENGTH).abs() < 0.0001);
}

fn change_team(keys: Res<ButtonInput<KeyCode>>, mut players: Query<&mut Team, With<Player>>) {
    use KeyCode::*;
    for (key, team) in [
        (Digit1, Team::Blue),
        (Digit2, Team::Red),
        (Digit3, Team::Green),
        (Digit4, Team::Purple),
    ] {
        if keys.just_pressed(key) {
            for mut current in &mut players {
                *current = team;
            }
        }
    }
}

// Recheck as the GLB loads asynchronously. Swap handles only on marked primitives.
fn paint_tanks(
    tanks: Query<(Entity, &Team)>,
    children: Query<&Children>,
    paint: Res<Paint>,
    mut parts: Query<(&GltfMaterialName, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (tank, team) in &tanks {
        let color = &paint.0[*team as usize];
        for child in children.iter_descendants(tank) {
            if let Ok((name, mut material)) = parts.get_mut(child)
                && name.0 == "Team"
                && material.0 != *color
            {
                material.0 = color.clone();
            }
        }
    }
}

#[test]
fn separate_instances_and_late_loading() {
    let mut app = App::new();
    let mut materials = Assets::<StandardMaterial>::default();
    let palette = std::array::from_fn(|_| materials.add(StandardMaterial::default()));
    app.insert_resource(Paint(palette.clone()))
        .add_systems(Update, paint_tanks);
    let a = app.world_mut().spawn(Team::Blue).id();
    let b = app.world_mut().spawn(Team::Red).id();
    app.update();
    let mut part = |tank, name: &str| {
        app.world_mut()
            .spawn((
                ChildOf(tank),
                GltfMaterialName(name.into()),
                MeshMaterial3d::<StandardMaterial>::default(),
            ))
            .id()
    };
    let first = part(a, "Team");
    let second = part(b, "Team");
    let armor = part(a, "Honey sand");
    app.update();
    let handle = |app: &App, id| {
        app.world()
            .get::<MeshMaterial3d<StandardMaterial>>(id)
            .unwrap()
            .0
            .clone()
    };
    assert_eq!(handle(&app, first), palette[0]);
    assert_eq!(handle(&app, second), palette[1]);
    app.world_mut().entity_mut(a).insert(Team::Green);
    app.update();
    assert_eq!(handle(&app, first), palette[2]);
    assert_eq!(handle(&app, second), palette[1]);
    assert_eq!(handle(&app, armor), Handle::default());
}
