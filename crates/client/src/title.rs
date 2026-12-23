//! The show behind the menus: a map that scrolls past with a column on the move, and on the first
//! page the title with the game's own models in front of it. Nothing here knows about a match, so
//! it can give nothing away.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    camera::visibility::{NoFrustumCulling, RenderLayers},
    light::NotShadowCaster,
    prelude::*,
    ui::UiGlobalTransform,
    window::PrimaryWindow,
};

use crate::{
    board::shade,
    camera::{Gliding, view},
    cast::{Cast, Puppet, cloud},
    land::Land,
    menu::{Menu, Page},
    scenery::{LAKE, ROAD, ROUND, cartridge, chance, look, muzzle_flash, river, stretch, width},
    settings::Settings,
    water::{self, Water},
};

/// The menu's map lies so far from the board that neither camera view can hold both.
const PLACE: Vec3 = Vec3::new(0., 0., -4000.);
/// What stands in front of the title. Only its own camera sees it.
const FRONT: usize = 1;
/// Tiles a second.
const SCROLL: f32 = 0.55;
const MARCH: f32 = 0.89;
const ACROSS: f32 = 19.;
/// Seconds in which everyone at the title fires once, one after the other, so that no more than
/// three flashes ever fall into one second (12.42).
const ROUND_OF_FIRE: f32 = 8.4;
/// The same for the battle at the river.
const BATTLE: f32 = 16.8;
const SHELLS: f32 = 6.;
const CARTRIDGES: usize = 70;

/// The node with the title's letters, which everything in front is placed around.
#[derive(Component)]
pub struct Logo;

#[derive(Resource)]
pub struct Reel {
    camera: Entity,
    time: f32,
}

#[derive(Component)]
pub struct Stage;

/// Where a part is at every moment.
#[derive(Component, Clone, Copy)]
pub enum Part {
    /// Tiles behind the front of the column, and beside the road.
    Column(f32, f32),
    /// Low over the map, with its place in the formation.
    Flight(Vec2),
    /// A helicopter that circles over the battle.
    Circle,
    /// Holds a place on the map, looking north or south.
    Post(Vec2, f32),
    /// Runs back and forth between two places on the map, with a rest at each.
    Runner(Vec2, Vec2, f32),
    Burst(usize),
    Smoke(usize),
    /// Beside the title: -1 left, 1 right.
    Tank(f32),
    /// On top of the letters, from -1 to 1 along them, looking left or right.
    Soldier(f32, f32),
    Round(usize),
    Belt,
    Wing(Vec2),
    Trail(Vec2),
}

/// When this one fires in the round of fire, and which shots it has.
#[derive(Component)]
pub struct Gunner {
    turn: f32,
    every: f32,
    shots: Vec<f32>,
    front: bool,
    last: f32,
    flash: Entity,
    tracer: Entity,
    strong: f32,
}

/// The map behind the menus.
#[derive(Component)]
pub struct Field {
    water: Handle<Mesh>,
}

/// Builds the map once the land is loaded.
pub fn spread(land: Res<Land>, fields: Query<(&Mesh3d, &Field)>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some((map, field)) = fields.iter().next().filter(|_| land.ready()) else {
        return;
    };
    if !meshes.contains(&map.0) {
        let (ground, surface) = stretch(&land);
        let _ = meshes.insert(&map.0, ground);
        let _ = meshes.insert(&field.water, surface);
    }
}

pub fn setup(
    mut commands: Commands,
    cast: Res<Cast>,
    water: Res<Water>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let front = RenderLayers::layer(FRONT);
    let camera = commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            is_active: false,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            near: 0.,
            far: 4000.,
            ..OrthographicProjection::default_3d()
        }),
        AmbientLight {
            brightness: 240.,
            color: Color::srgb(0.75, 0.85, 1.),
            ..default()
        },
        Transform::from_xyz(0., 0., 2000.),
        front.clone(),
    ));
    let camera = camera.id();
    // A warm light from the front and a cold one from behind, as on a poster.
    for (color, strength, from) in [
        (Color::srgb(1., 0.88, 0.68), 11_000., Vec3::new(-3., 5., 6.)),
        (Color::srgb(0.5, 0.7, 1.), 9_000., Vec3::new(4., 5., -4.)),
    ] {
        commands.spawn((
            DirectionalLight {
                color,
                illuminance: strength,
                ..default()
            },
            Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y),
            front.clone(),
        ));
    }

    let mut plain = |color: Color, unlit: bool| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit,
            perceptual_roughness: 0.6,
            alpha_mode: if color.alpha() < 1. {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            ..default()
        })
    };
    let own = plain(shade(view::message::Color::Blue), false);
    let gold = plain(Color::srgb(1., 0.5, 0.06), false);
    let vertex = plain(Color::WHITE, false);
    let fire = plain(Color::srgb(1., 0.72, 0.25), true);
    let glow = plain(Color::WHITE, true);
    let trail = plain(Color::srgba(0.9, 0.92, 0.95, 0.16), true);
    let steel = plain(Color::srgb(0.09, 0.09, 0.08), false);
    let cube = meshes.add(Cuboid::from_length(1.));

    let stage = commands.spawn((
        Stage,
        Transform::from_translation(PLACE),
        Visibility::Hidden,
    ));
    let stage = stage.id();
    let (map, surface) = (meshes.reserve_handle(), meshes.reserve_handle());
    for copy in -1..=1 {
        commands.spawn((
            ChildOf(stage),
            Field {
                water: surface.clone(),
            },
            Mesh3d(map.clone()),
            MeshMaterial3d(vertex.clone()),
            Transform::from_xyz((copy * ROUND) as f32, 0., 0.),
        ));
        commands.spawn((
            ChildOf(stage),
            Mesh3d(surface.clone()),
            MeshMaterial3d(water.0.clone()),
            Transform::from_xyz((copy * ROUND) as f32, 0., 0.),
            NotShadowCaster,
        ));
    }
    let enemy = plain(shade(view::message::Color::Red), false);
    let burst_mesh = meshes.add(muzzle_flash());
    let gunner = |commands: &mut Commands, id: &str, turn: f32, front_row: bool, strong: f32| {
        let mut spark = |mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>| {
            let spark = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                Transform::from_scale(Vec3::ZERO),
                NoFrustumCulling,
                NotShadowCaster,
                RenderLayers::layer(if front_row { FRONT } else { 0 }),
            ));
            spark.id()
        };
        Gunner {
            turn,
            every: if front_row { ROUND_OF_FIRE } else { BATTLE },
            shots: cast.shots(id).to_vec(),
            front: front_row,
            last: f32::INFINITY,
            flash: spark(&burst_mesh, &glow),
            tracer: spark(&cube, &fire),
            strong,
        }
    };
    let column = [
        ("tank", 0., 0.),
        ("tank", 2.2, 0.),
        ("infantry", 3.6, -0.75),
        ("machine_gunner", 4.1, 0.8),
        ("infantry", 4.8, -0.8),
        ("engineer", 5.3, 0.75),
        ("tank", 6.9, 0.),
        ("infantry", 8.3, -0.8),
        ("rocket_man", 8.8, 0.75),
        ("infantry", 9.5, -0.72),
        ("sniper", 10.1, 0.8),
        ("tank", 11.8, 0.),
    ];
    for (id, behind, aside) in column {
        commands.spawn((
            ChildOf(stage),
            Puppet::new(id, own.clone()).doing("Move"),
            Part::Column(behind, aside),
        ));
    }
    // Two lines face each other across the river.
    let line = [
        "infantry",
        "tank",
        "machine_gunner",
        "rocket_man",
        "tank",
        "mortar",
        "sniper",
    ];
    for (index, id) in line.into_iter().enumerate() {
        for (row, side) in [(0, -1.), (1, 1.)] {
            let x = 3. + index as f32 * 6.7 + row as f32 * 2.;
            // The far bank faces south.
            let away = if id == "tank" { 2.6 } else { 2. } + width(x as i32) as f32;
            let at = Vec2::new(x, river(x as i32) as f32 - side * away);
            let turn = (index * 2 + row) as f32 * BATTLE / 14.;
            let gunner = gunner(&mut commands, id, turn, false, 0.5);
            let paint = if side < 0. { &own } else { &enemy };
            commands.spawn((
                ChildOf(stage),
                Puppet::new(id, paint.clone()),
                Part::Post(at, side),
                gunner,
            ));
        }
        let x = 6. + index as f32 * 6.7;
        for (side, paint) in [(1., &own), (-1., &enemy)] {
            let (bank, wide) = (river(x as i32) as f32, width(x as i32) as f32);
            let from = Vec2::new(x, bank + side * (wide + 4.6));
            let to = Vec2::new(x + 1.6, bank + side * (wide + 2.4));
            commands.spawn((
                ChildOf(stage),
                Puppet::new("infantry", paint.clone()),
                Part::Runner(from, to, index as f32 * 2.3 + side),
            ));
        }
    }
    // Lookouts on the mountains, and more men in the woods than anyone sees at first.
    for (ground, ids) in [
        ("Mountain", ["sniper", "infantry"]),
        ("Forest", ["rocket_man", "tank"]),
    ] {
        let tiles = (-9..9).flat_map(|z| (0..ROUND).map(move |x| (x, z)));
        let tiles = tiles.filter(|&(x, z)| look(x, z) == Some(ground));
        for (index, (x, z)) in tiles.step_by(7).enumerate() {
            commands.spawn((
                ChildOf(stage),
                Puppet::new(ids[index % 2], own.clone()),
                Part::Post(Vec2::new(x as f32, z as f32), -1.),
            ));
        }
    }
    // Two ships patrol the lake.
    let lake = Vec2::new(LAKE as f32, river(LAKE) as f32);
    for (id, from, to, late) in [
        ("gun_boat", Vec2::new(-4.5, 1.6), Vec2::new(4., 2.8), 0.),
        ("destroyer", Vec2::new(4.6, -1.6), Vec2::new(-4., -2.6), 5.),
    ] {
        commands.spawn((
            ChildOf(stage),
            Puppet::new(id, own.clone()),
            Part::Runner(lake + from, lake + to, late),
        ));
    }
    commands.spawn((
        ChildOf(stage),
        Puppet::new("helicopter", own.clone()).doing("Move"),
        Part::Circle,
    ));
    for place in [Vec2::ZERO, Vec2::new(-1.5, -1.3), Vec2::new(-1.5, 1.3)] {
        commands.spawn((
            ChildOf(stage),
            Part::Flight(place),
            Puppet::new("stealth_fighter", own.clone()).doing("Move"),
        ));
        commands.spawn((
            Part::Wing(place),
            Puppet::new("stealth_fighter", gold.clone())
                .doing("Move")
                .on_layer(FRONT),
        ));
        commands.spawn((
            Part::Trail(place),
            Mesh3d(cube.clone()),
            MeshMaterial3d(trail.clone()),
            NoFrustumCulling,
            front.clone(),
        ));
    }
    let puff = meshes.add(Rectangle::new(1., 1.));
    let soft = images.add(cloud());
    let mut haze = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            base_color_texture: Some(soft.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    };
    let blast = haze(Color::srgb(1., 0.62, 0.18));
    for index in 0..3 {
        commands.spawn((
            ChildOf(stage),
            Part::Burst(index),
            Mesh3d(puff.clone()),
            MeshMaterial3d(blast.clone()),
            NotShadowCaster,
        ));
        let smoke = haze(Color::srgba(0.2, 0.19, 0.17, 0.5));
        commands.spawn((
            ChildOf(stage),
            Part::Smoke(index),
            Mesh3d(puff.clone()),
            MeshMaterial3d(smoke),
            NotShadowCaster,
        ));
    }

    let heroes = [
        ("tank", Part::Tank(-1.), 1.),
        ("infantry", Part::Soldier(0.44, 1.), 0.3),
        ("machine_gunner", Part::Soldier(-0.72, -1.), 0.3),
        ("tank", Part::Tank(1.), 1.),
        ("sniper", Part::Soldier(-0.28, -1.), 0.4),
        ("rocket_man", Part::Soldier(0.78, 1.), 0.6),
    ];
    for (index, (id, part, strong)) in heroes.into_iter().enumerate() {
        let turn = index as f32 * ROUND_OF_FIRE / 6.;
        let gunner = gunner(&mut commands, id, turn, true, strong);
        let puppet = Puppet::new(id, gold.clone()).on_layer(FRONT);
        commands.spawn((puppet, part, gunner));
    }
    let round = meshes.add(cartridge());
    for index in 0..CARTRIDGES {
        commands.spawn((
            Part::Round(index),
            Mesh3d(round.clone()),
            MeshMaterial3d(vertex.clone()),
            front.clone(),
        ));
    }
    commands.spawn((
        Part::Belt,
        Mesh3d(cube),
        MeshMaterial3d(steel),
        front.clone(),
    ));
    commands.insert_resource(Reel {
        camera,
        // Begins in the middle of things.
        // Opens near the lake.
        time: 40.,
    });
}

/// From 0 to 1 while something lasts, and nothing before and after.
fn during(time: f32, length: f32) -> Option<f32> {
    (0. ..length).contains(&time).then(|| time / length)
}

/// The title's place in the window, with the middle of the window as 0 and up as positive.
#[derive(Clone, Copy, Default)]
struct Sign {
    middle: Vec2,
    size: Vec2,
    window: Vec2,
}

/// A place on the map, on whichever of its copies is in sight.
fn nearby(at: Vec2, center: f32) -> Vec3 {
    let round = ROUND as f32;
    let x = (at.x - center + round / 2.).rem_euclid(round) - round / 2. + center;
    Vec3::new(x, 0., at.y)
}

/// How far along a runner is, whether they run back, and whether they rest.
fn run(from: Vec2, to: Vec2, time: f32) -> (f32, bool, bool) {
    let (way, rest) = (from.distance(to) / MARCH, 3.5);
    let now = time.rem_euclid(2. * (way + rest));
    let (now, back) = (now % (way + rest), now >= way + rest);
    let part = (now / way).min(1.);
    (if back { 1. - part } else { part }, back, now >= way)
}

fn stand(part_of: Part, time: f32, center: f32, sign: Sign) -> Transform {
    let hidden = Transform::from_scale(Vec3::ZERO);
    let v = Vec3::new;
    let tall = sign.size.y;
    let edge = sign.size / 2.;
    match part_of {
        Part::Column(behind, aside) => {
            let ahead = 7. - behind + (MARCH - SCROLL) * time;
            let ahead = (ahead + 20.).rem_euclid(40.) - 20.;
            Transform::from_xyz(center + ahead, 0.01, ROAD as f32 + aside)
        }
        Part::Flight(place) => {
            let Some(part) = during((time + 3.).rem_euclid(13.), 5.) else {
                return hidden;
            };
            let along = (part - 0.5) * 60. + place.x;
            let way = Vec2::from_angle(-0.35);
            let at = way * along + way.perp() * place.y;
            Transform::from_xyz(center + at.x, 3.4, 1. + at.y)
                .with_rotation(Quat::from_rotation_y(0.35))
                .with_scale(Vec3::splat(1.3))
        }
        Part::Circle => {
            let turn = time * 0.3;
            let at = Vec2::from_angle(turn) * Vec2::new(8., 4.5);
            let way = Vec2::from_angle(turn).perp() * Vec2::new(8., 4.5);
            Transform::from_xyz(center + 1. + at.x, 1.6, -5. + at.y)
                .with_rotation(Quat::from_rotation_y(-way.to_angle()))
        }
        Part::Post(at, side) => {
            let turn = side * -FRAC_PI_2;
            Transform::from_translation(nearby(at, center))
                .with_rotation(Quat::from_rotation_y(turn))
        }
        Part::Runner(from, to, late) => {
            let (part, back, _) = run(from, to, time + late);
            let way = if back { from - to } else { to - from };
            Transform::from_translation(nearby(from.lerp(to, part), center))
                .with_rotation(Quat::from_rotation_y(-way.to_angle()))
        }
        Part::Burst(index) | Part::Smoke(index) => {
            let length = SHELLS;
            let since = time + index as f32 * length / 3.;
            let (count, age) = ((since / length).floor() as i32, since.rem_euclid(length));
            let spread = |salt| chance(count, index as i32, salt) * 2. - 1.;
            // It stays on the ground while the map goes on, and away from the road.
            let begun = center - age * SCROLL;
            let z = -13. + spread(61) * 3.;
            let at = v(begun + spread(60) * 9. + z * 0.5, 0.15, z);
            let (rise, size) = if matches!(part_of, Part::Burst(_)) {
                let size = during(age, 0.45).map_or(0., |part| (part * PI).sin() * 2.2);
                (0., size)
            } else {
                let part = age / length;
                (0.2 + part * 1.6, 1. + part * 2.2)
            };
            Transform::from_translation(at + Vec3::Y * rise).with_scale(Vec3::splat(size))
        }
        Part::Tank(side) => {
            let size = tall * 0.36;
            let turn = if side < 0. { PI + 0.5 } else { -0.5 };
            let at = sign.middle + Vec2::new(side * (edge.x + size * 2.75), -edge.y * 0.75);
            // Chunkier than on the board.
            Transform::from_translation(at.extend(500.))
                .with_rotation(Quat::from_rotation_x(0.36) * Quat::from_rotation_y(turn))
                .with_scale(v(0.88, 1.2, 1.05) * size)
        }
        Part::Soldier(along, side) => {
            let size = tall * 0.21;
            let turn = if side < 0. { PI + 0.55 } else { -0.55 };
            let at = sign.middle + Vec2::new(along * edge.x, edge.y * 0.62);
            Transform::from_translation(at.extend(300.))
                .with_rotation(Quat::from_rotation_x(0.22) * Quat::from_rotation_y(turn))
                .with_scale(v(1.08, 1., 1.08) * size)
        }
        Part::Round(index) => {
            let wide = tall * 0.13;
            let count = ((sign.size.x / wide) as usize).min(CARTRIDGES);
            if index >= count {
                return hidden;
            }
            let along = (index as f32 + 0.5 - count as f32 / 2.) * wide;
            let at = sign.middle + Vec2::new(along, -edge.y - tall * 0.3);
            Transform::from_translation(at.extend(200.))
                .with_rotation(Quat::from_rotation_x(0.3))
                .with_scale(Vec3::splat(tall * 0.36))
        }
        Part::Belt => {
            let at = sign.middle - Vec2::Y * (edge.y + tall * 0.17);
            Transform::from_translation(at.extend(200.)).with_scale(v(
                sign.size.x + tall * 0.05,
                tall * 0.06,
                tall * 0.06,
            ))
        }
        Part::Wing(place) | Part::Trail(place) => {
            let Some(part) = during(time.rem_euclid(11.), 2.4) else {
                return hidden;
            };
            let slope = Vec2::from_angle(0.12);
            let far = sign.window.x + tall * 6.;
            let along = (part - 0.5) * far * 1.3 + place.x * tall * 0.75;
            let at = sign.middle + slope * along + Vec2::Y * tall * (0.25 + place.y * 0.42);
            let nose = Quat::from_rotation_z(0.12);
            // The fighter is about 6 long.
            let size = tall * 0.2;
            let turn = nose * Quat::from_rotation_x(0.75);
            if let Part::Trail(_) = part_of {
                let long = tall * 7.;
                let behind = nose * Vec3::X * (size * 3. + long / 2.);
                return Transform::from_translation(at.extend(880.) - behind)
                    .with_rotation(nose)
                    .with_scale(v(long, tall * 0.035, 1.));
            }
            Transform::from_translation(at.extend(900.))
                .with_rotation(turn)
                .with_scale(Vec3::splat(size))
        }
    }
}

/// Moves everything to where it is at this moment.
pub fn play(
    menu: Res<Menu>,
    settings: Res<Settings>,
    clock: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    logo: Query<(&ComputedNode, &UiGlobalTransform), With<Logo>>,
    cast: Res<Cast>,
    land: Res<Land>,
    mut reel: ResMut<Reel>,
    mut cameras: Query<&mut Camera>,
    mut eye: Single<&mut Transform, (With<Gliding>, Without<Part>)>,
    mut stage: Single<&mut Visibility, With<Stage>>,
    mut parts: Query<(&Part, &mut Transform, Option<&mut Puppet>)>,
    smokes: Query<(&Part, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let wanted = if menu.covers() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    stage.set_if_neq(wanted);
    // The letters are laid out one frame after the page opens.
    let sign = logo.iter().next().filter(|_| menu.page == Some(Page::Main));
    let sign = sign.filter(|(node, _)| node.size.x > 1.);
    if let Ok(mut camera) = cameras.get_mut(reel.camera)
        && camera.is_active != sign.is_some()
    {
        camera.is_active = sign.is_some();
    }
    if !menu.covers() {
        return;
    }
    if settings.moving_menu {
        reel.time += clock.delta_secs().min(0.1);
    }
    let time = reel.time;
    let center = (time * SCROLL).rem_euclid(ROUND as f32);
    let size = window.size();
    let aspect = (size.x / size.y.max(1.)).max(1.);
    **eye = view(Vec2::new(center, -2.4), ACROSS, aspect);
    eye.translation += PLACE;
    let scale = window.scale_factor();
    let sign = sign.map(|(node, place)| {
        let middle = place.translation / scale - size / 2.;
        Sign {
            middle: Vec2::new(middle.x, -middle.y),
            size: node.size / scale,
            window: size,
        }
    });
    for (part, mut place, puppet) in &mut parts {
        *place = stand(*part, time, center, sign.unwrap_or_default());
        if let Part::Burst(_) | Part::Smoke(_) = part {
            // Flat, so it faces the camera.
            place.rotation = eye.rotation;
        }
        let Some(mut puppet) = puppet else {
            continue;
        };
        let front = matches!(part, Part::Tank(_) | Part::Soldier(..) | Part::Wing(_));
        if let Some(sheet) = cast.sheet(&puppet.id).filter(|_| !front) {
            place.scale *= sheet.scale;
            if sheet.domain == "sea" {
                place.translation.y = water::LEVEL;
            } else if let Part::Post(..) | Part::Runner(..) = part {
                let at = place.translation;
                place.translation.y = land.height(&look, at.x, at.z);
            }
        }
        match *part {
            Part::Column(..) => puppet.driven = time * MARCH,
            Part::Runner(from, to, late) => {
                let rests = run(from, to, time + late).2;
                puppet.steady = if rests { "Idle" } else { "Move" };
            }
            _ => {}
        }
    }
    for (part, paint) in &smokes {
        if let Part::Smoke(index) = part
            && let Some(mut paint) = materials.get_mut(&paint.0)
        {
            let age = (time + *index as f32 * SHELLS / 3.).rem_euclid(SHELLS) / SHELLS;
            paint.base_color.set_alpha(0.8 * (1. - age));
        }
    }
}

/// Everyone fires in turn.
pub fn fire(
    reel: Res<Reel>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    mut gunners: Query<(&mut Gunner, &mut Puppet, &GlobalTransform)>,
    muzzles: Query<&GlobalTransform>,
    mut sparks: Query<&mut Transform, (Without<Part>, Without<Gliding>)>,
) {
    if !menu.covers() || !settings.moving_menu {
        return;
    }
    for (mut gunner, mut puppet, body) in &mut gunners {
        if gunner.front && menu.page != Some(Page::Main) {
            continue;
        }
        // Turns are counted from the first flash, since weapons take differently long to fire.
        let first = gunner.shots.first().copied().unwrap_or_default();
        let since = (reel.time - gunner.turn + first).rem_euclid(gunner.every);
        if since < gunner.last {
            puppet.once = Some("Fire");
        }
        gunner.last = since;
        let Some(muzzle) = puppet.muzzle else {
            continue;
        };
        let Ok(muzzle) = muzzles.get(muzzle) else {
            continue;
        };
        let (size, turn, _) = body.to_scale_rotation_translation();
        let (at, way) = (muzzle.translation(), turn * Vec3::X);
        let size = size.y;
        // One flash for a whole burst (12.42).
        let flash = during(since - first, 0.2);
        if let Ok(mut flash_at) = sparks.get_mut(gunner.flash) {
            let wide =
                flash.map_or(0., |part| (part * PI).sin()) * size * 2.6 * gunner.strong.sqrt();
            *flash_at = Transform::from_translation(at)
                .with_rotation(turn)
                .with_scale(Vec3::splat(wide));
        }
        let shot = gunner.shots.iter().rev().find(|&&shot| since >= shot);
        let gone = shot.and_then(|shot| during(since - shot, 0.5));
        if let Ok(mut tracer) = sparks.get_mut(gunner.tracer) {
            let long = size * 2.2 * gunner.strong.sqrt();
            let thick = size * 0.24 * gunner.strong.sqrt();
            let shown = if gone.is_some() { 1. } else { 0. };
            let along = long + gone.unwrap_or(0.) * size * 45.;
            *tracer = Transform::from_translation(at + way * along)
                .with_rotation(turn)
                .with_scale(Vec3::new(long, thick, thick) * shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No more than three flashes may fall into one second (12.42).
    #[test]
    fn the_show_never_flickers() {
        let mut flashes = Vec::new();
        for (count, every) in [(3, SHELLS), (6, ROUND_OF_FIRE), (14, BATTLE)] {
            // All of them take turns at even distances.
            let events = (0..).map(|event| event as f32 * every / count as f32);
            flashes.extend(events.take_while(|&time| time < 300.));
        }
        flashes.sort_by(f32::total_cmp);
        assert!(flashes.windows(4).all(|four| four[3] - four[0] > 1.));
    }
}
