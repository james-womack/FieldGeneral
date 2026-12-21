use bevy::{
    app::AnimationSystems,
    gltf::GltfMaterialName,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
const MODEL: &str = "models/raptor.glb";
#[derive(Resource)]
struct FlightDemo(Handle<AnimationGraph>, Vec<AnimationNodeIndex>);

#[derive(Resource)]
struct Capture(bool);

#[derive(Default)]
struct Controls {
    maneuver: Option<(usize, f32)>,
    shots: [f32; 2],
    next: usize,
    yaw: f32,
}

#[derive(Component)]
struct Team(usize);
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
                        title: "Field General | Raptor".into(),
                        resolution: (1152, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .insert_resource(Capture(std::env::var_os("CAPTURE").is_some()))
        .add_systems(Update, prepare_effects)
        .add_systems(Update, show.run_if(|capture: Res<Capture>| capture.0))
        .add_systems(Update, fly.run_if(|capture: Res<Capture>| !capture.0))
        .add_systems(
            PostUpdate,
            face_camera
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        )
        .run();
}
fn setup(
    capture: Res<Capture>,
    mut commands: Commands,
    server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (graph, idx) = AnimationGraph::from_clips(
        (0..5).map(|i| server.load(GltfAssetLabel::Animation(i).from_asset(MODEL))),
    );
    commands.insert_resource(FlightDemo(graphs.add(graph), idx));
    commands.insert_resource(Paint(
        [
            [33, 133, 245],
            [224, 42, 50],
            [16, 179, 109],
            [152, 68, 236],
        ]
        .map(|[r, g, b]| {
            materials.add(StandardMaterial {
                base_color: Color::srgb_u8(r, g, b),
                perceptual_roughness: 0.54,
                ..default()
            })
        }),
    ));
    if !capture.0 {
        commands.spawn((
            Text::new("W/S Fly   A/D Turn   R Roll   L Loop   Space Fire   Q/E Left/Right   1-4 Team   P Demo   Esc Reset"),
            TextFont { font_size: FontSize::Px(16.), ..default() },
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16), left: px(16),
                padding: UiRect::axes(px(14), px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.055, 0.09, 0.92)),
        ));
    }
    for i in 0..if capture.0 { 2 } else { 1 } {
        commands.spawn((
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
            Team(i),
            Transform::from_xyz(0., 3., 0.),
        ));
    }
    commands.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scale: 0.014,
            ..OrthographicProjection::default_3d()
        }),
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
        Mesh3d(meshes.add(Plane3d::default().mesh().size(240., 240.))),
        MeshMaterial3d(materials.add(Color::srgb_u8(111, 134, 158))),
        Transform::from_xyz(0., -0.012, 0.),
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
fn show(
    mut cmds: Commands,
    mut tick: Local<i32>,
    demo: Res<FlightDemo>,
    mut players: Query<&mut AnimationPlayer>,
    mut jets: Query<(Entity, &mut Team, &mut Transform, &mut Visibility), Without<Camera>>,
    children: Query<&Children>,
    paint: Res<Paint>,
    mut parts: Query<(&GltfMaterialName, &mut MeshMaterial3d<StandardMaterial>)>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera>>,
    mut exit: MessageWriter<AppExit>,
) {
    if players.iter().count() != 2 {
        return;
    }
    *tick += 1;
    let f = *tick - 175;
    let a = std::f32::consts::TAU * ((f - 67) as f32 / 96.).clamp(0., 1.);
    let wide = (a / 2.).sin().powi(2);
    let shot = ((f - 162) as f32 / 26.).clamp(0., 1.);
    for (e, mut team, mut tr, mut vis) in &mut jets {
        let front = team.0 != 1;
        if front {
            team.0 = match f {
                -40..=-31 => 2,
                -30..=-21 => 3,
                _ => 0,
            };
        }
        *vis = if !front && f >= 0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        tr.translation = if f < 0 {
            Vec3::new(
                if front { -2.45 } else { 2.45 },
                2.,
                if front { 2.48 } else { -2.48 },
            )
        } else {
            Vec3::new(0., 3., 0.)
        };
        for child in children.iter_descendants(e) {
            if let Ok(mut p) = players.get_mut(child) {
                cmds.entity(child)
                    .insert(AnimationGraphHandle(demo.0.clone()));
                p.play(demo.1[4])
                    .pause()
                    .set_seek_time(f.max(0) as f32 / 24.);
            }
            if let Ok((name, mut m)) = parts.get_mut(child)
                && name.0 == "Team"
            {
                m.0 = paint.0[team.0].clone();
            }
        }
    }
    let target = if f < 0 {
        Vec3::new(0., 2., 0.)
    } else {
        Vec3::new(2.8 * a.sin() + shot * 3., 3.55 + 5.4 * wide, 0.)
    };
    let angle = if f < 0 {
        0.52
    } else {
        -0.84 + 0.01 * f.min(83) as f32 - 0.004 * (f - 83).max(0) as f32
    };
    let eye = Vec3::new(
        angle.sin(),
        if f < 0 {
            0.92
        } else {
            0.69 - 0.44 * wide - 0.49 * shot
        },
        angle.cos(),
    );
    *camera.0 = Transform::from_translation(target + eye * 24.).looking_at(target, Vec3::Y);
    if let Projection::Orthographic(p) = &mut *camera.1 {
        p.scale = (if f < 0 {
            10.8
        } else {
            7.25 + 5.65 * wide + 2. * shot
        }) / 720.;
    }
    if [-40, -30, -20, -10].contains(&f) || (0..216).contains(&f) {
        cmds.spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("art/frames/{f:03}.png")));
    }
    if f > 240 {
        exit.write(AppExit::Success);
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
            "Hot" | "Core" => {
                commands.entity(entity).insert(NotShadowCaster);
            }
            _ => (),
        }
    }
}

// Smoke was baked facing the Blender camera. Reorient the cards during flight.
fn face_camera(
    camera: Single<&Transform, (With<Camera3d>, Without<Smoke>)>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform, Without<Smoke>>,
    mut smoke: Query<(Entity, &mut Transform), With<Smoke>>,
) {
    for (entity, mut card) in &mut smoke {
        if card.scale.x <= 0.0001 {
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

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    clips: Res<FlightDemo>,
    mut state: Local<Controls>,
    mut frames: Local<u32>,
    mut players: Query<(Entity, &mut AnimationPlayer, Option<&AnimationGraphHandle>)>,
    mut jet: Single<(&mut Transform, &mut Team), Without<Camera>>,
    paint: Res<Paint>,
    mut parts: Query<(&GltfMaterialName, &mut MeshMaterial3d<StandardMaterial>)>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera>>,
) {
    use KeyCode::*;
    let Ok((entity, mut player, graph)) = players.single_mut() else {
        return;
    };
    *frames += 1;
    if keys.just_pressed(F12) || (*frames == 180 && std::env::var_os("RAPTOR_SCREENSHOT").is_some())
    {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk("art/controls.png"));
    }
    if graph.is_none() {
        commands
            .entity(entity)
            .insert(AnimationGraphHandle(clips.0.clone()));
    }
    let dt = time.delta_secs().min(0.1);
    let (body, team) = &mut *jet;
    for (i, k) in [Digit1, Digit2, Digit3, Digit4].into_iter().enumerate() {
        if keys.just_pressed(k) {
            team.0 = i;
        }
    }
    for (name, mut mat) in &mut parts {
        if name.0 == "Team" && mat.0 != paint.0[team.0] {
            mat.0 = paint.0[team.0].clone();
        }
    }

    if let Some((id, t)) = state.maneuver {
        let duration = match id {
            0 => 2.,
            1 => 4.,
            _ => 9.,
        };
        state.maneuver = (t + dt < duration).then_some((id, t + dt));
    }
    if keys.just_pressed(Escape) || keys.just_pressed(KeyP) {
        *state = Controls::default();
        **body = Transform::from_xyz(0., 3., 0.);
        if keys.just_pressed(KeyP) {
            state.maneuver = Some((4, 0.));
        }
    }
    let replay = matches!(state.maneuver, Some((4, _)));
    if !replay {
        let axis = |a, b| (i8::from(keys.pressed(a)) - i8::from(keys.pressed(b))) as f32;
        state.yaw += axis(KeyA, KeyD) * 1.65 * dt;
        body.rotation = Quat::from_rotation_y(state.yaw);
        let step = body.rotation * Vec3::X * axis(KeyW, KeyS) * 6. * dt;
        body.translation = (body.translation + step).clamp(Vec3::splat(-95.), Vec3::splat(95.));
        if state.maneuver.is_none() {
            if keys.just_pressed(KeyR) {
                state.maneuver = Some((0, 0.));
            } else if keys.just_pressed(KeyL) {
                state.maneuver = Some((1, 0.));
            }
        }
        for t in &mut state.shots {
            if *t > 0. {
                *t += dt;
                if *t >= 46. / 24. {
                    *t = 0.;
                }
            }
        }
        for (rack, key) in [KeyE, KeyQ].into_iter().enumerate() {
            if keys.just_pressed(key) && state.shots[rack] == 0. {
                state.shots[rack] = 0.001;
            }
        }
        if keys.just_pressed(Space) {
            let rack = if state.shots[state.next] == 0. {
                state.next
            } else {
                1 - state.next
            };
            if state.shots[rack] == 0. {
                state.shots[rack] = 0.001;
                state.next = 1 - rack;
            }
        }
    }

    // Sampling Loop at zero restores both position and rotation after interruption.
    let (id, t) = state.maneuver.unwrap_or((1, 0.));
    for (i, node) in clips.1.iter().copied().enumerate() {
        let sample = match i {
            _ if i == id => t,
            2 if !replay => state.shots[0],
            3 => state.shots[1],
            _ => {
                player.stop(node);
                continue;
            }
        };
        player.play(node).pause().set_seek_time(sample);
    }
    let phase = match id {
        1 => t,
        4 => t - 67. / 24.,
        _ => 0.,
    }
    .clamp(0., 4.)
        * std::f32::consts::FRAC_PI_2;
    let wide = (1. - phase.cos()) * 0.5;
    let target =
        body.translation + body.rotation * Vec3::new(3. * phase.sin(), 0.6 + 6. * wide, 0.);
    *camera.0 = Transform::from_translation(target + Vec3::new(8., 13. - 7. * wide, 20.))
        .looking_at(target, Vec3::Y);
    if let Projection::Orthographic(p) = &mut *camera.1 {
        p.scale = (9.4 + 4. * wide) / 720.;
    }
}
