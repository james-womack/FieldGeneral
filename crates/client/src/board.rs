//! Terrain, units, buildings and effects. All of it comes from the picture in `playback`.

use std::{collections::BTreeMap, f32::consts::PI};

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    math::Affine2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rules::{
    actor::Kind,
    board::Tile,
    command::{Handle as Name, PlayerId},
    data::Terrain,
};
use view::message::Color as Side;

use crate::{
    desk::Desk,
    playback::{Piece, Spot},
};

const PART: u8 = 16;
/// The Abrams is 5.5 long, so this fits it on a tile of 1.
const TANK_SCALE: f32 = 0.155;
/// Length of track in one repeat of its texture, from the model's notes.
const TRACK_LENGTH: f32 = 11.949_33;
const TANK: &str = "models/abrams-game.glb";

pub fn shade(side: Side) -> Color {
    match side {
        Side::Blue => Color::srgb_u8(0x21, 0x85, 0xf5),
        Side::Red => Color::srgb_u8(0xe0, 0x2a, 0x32),
        Side::Green => Color::srgb_u8(0x10, 0xb3, 0x6d),
        Side::Purple => Color::srgb_u8(0x98, 0x44, 0xec),
    }
}

#[derive(Resource)]
pub struct Look {
    teams: BTreeMap<usize, Handle<StandardMaterial>>,
    nobody: Handle<StandardMaterial>,
    olive: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
    concrete: Handle<StandardMaterial>,
    remembered: Handle<StandardMaterial>,
    ground: Handle<StandardMaterial>,
    fire: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    body: Handle<Mesh>,
    disc: Handle<Mesh>,
    tank: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    clip: AnimationNodeIndex,
}

/// The drawn form of one unit or building.
#[derive(Component)]
pub struct Model {
    actor: Name,
    /// What it was built from. A change builds it again.
    form: Form,
    shots: u32,
    facing: f32,
    aim: f32,
    turret: Option<Entity>,
    tracks: Vec<Handle<StandardMaterial>>,
    player: Option<Entity>,
}

#[derive(Clone, Copy, PartialEq)]
struct Form {
    kind: Kind,
    owner: Option<PlayerId>,
    marker: bool,
}

#[derive(Component)]
pub struct Ground(usize);

/// Grows and goes out.
#[derive(Component)]
pub struct Flash {
    age: f32,
    length: f32,
    size: f32,
}

pub fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut plain = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.85,
            ..default()
        })
    };
    let (nobody, olive, dark) = (plain(165, 168, 170), plain(104, 118, 66), plain(42, 45, 42));
    let (skin, concrete) = (plain(196, 154, 120), plain(150, 152, 146));
    let remembered = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(128, 134, 144),
        perceptual_roughness: 1.,
        ..default()
    });
    let ground = materials.add(StandardMaterial {
        perceptual_roughness: 0.95,
        ..default()
    });
    let fire = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.72, 0.25),
        unlit: true,
        ..default()
    });
    let clip = server.load(GltfAssetLabel::Animation(0).from_asset(TANK));
    let (graph, clip) = AnimationGraph::from_clip(clip);
    commands.insert_resource(Look {
        teams: BTreeMap::new(),
        nobody,
        olive,
        dark,
        skin,
        concrete,
        remembered,
        ground,
        fire,
        cube: meshes.add(Cuboid::from_length(1.)),
        ball: meshes.add(Sphere::new(0.5).mesh().ico(2).expect("a small sphere")),
        body: meshes.add(Capsule3d::new(0.5, 1.)),
        disc: meshes.add(Cylinder::new(0.5, 1.)),
        tank: server.load(GltfAssetLabel::Scene(0).from_asset(TANK)),
        graph: graphs.add(graph),
        clip,
    });
}

fn world(at: Spot) -> Vec3 {
    Vec3::new(at.0, 0., at.1)
}

/// Builds the ground when a board appears. The map is no secret, so it stays under the cover.
pub fn terrain(
    desk: Res<Desk>,
    look: Res<Look>,
    parts: Query<(Entity, &Ground)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let Some(screen) = &desk.screen else {
        return;
    };
    let board = &screen.known.board;
    let size = usize::from(board.width()) << 8 | usize::from(board.height());
    if parts.iter().next().is_some_and(|(_, part)| part.0 == size) {
        return;
    }
    for (part, _) in &parts {
        commands.entity(part).despawn();
    }
    for x in (0..board.width()).step_by(PART.into()) {
        for y in (0..board.height()).step_by(PART.into()) {
            commands.spawn((
                Ground(size),
                Mesh3d(meshes.add(part_mesh(board, x, y))),
                MeshMaterial3d(look.ground.clone()),
            ));
        }
    }
    // A thick base, so the board reads as a table model.
    let (width, height) = (f32::from(board.width()), f32::from(board.height()));
    commands.spawn((
        Ground(size),
        Mesh3d(look.cube.clone()),
        MeshMaterial3d(look.dark.clone()),
        Transform::from_xyz((width - 1.) / 2., -0.26, (height - 1.) / 2.).with_scale(Vec3::new(
            width + 0.3,
            0.5,
            height + 0.3,
        )),
    ));
}

fn part_mesh(board: &rules::board::Board, x0: u8, y0: u8) -> Mesh {
    let (mut places, mut normals, mut colors, mut order) = (vec![], vec![], vec![], vec![]);
    let mut square = |x: f32, y: f32, half: (f32, f32), height: f32, color: [f32; 3]| {
        let start = places.len() as u32;
        for (dx, dy) in [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)] {
            places.push([x + dx * half.0, height, y + dy * half.1]);
            normals.push([0., 1., 0.]);
            colors.push([color[0], color[1], color[2], 1.]);
        }
        order.extend([0, 1, 2, 0, 2, 3].map(|corner| start + corner));
    };
    for x in x0..board.width().min(x0 + PART) {
        for y in y0..board.height().min(y0 + PART) {
            let tile = Tile::new(x, y);
            let terrain = board.terrain(tile).expect("inside the board");
            // Slightly uneven shades, the same on every computer.
            let uneven = (u32::from(x) * 7 + u32::from(y) * 13) % 5;
            let light = 0.93 + 0.035 * uneven as f32;
            let color = match terrain {
                Terrain::Desert => [0.62, 0.47, 0.26],
                Terrain::Beach => [0.70, 0.62, 0.40],
                _ => [0.20, 0.30, 0.10],
            };
            let (x, y) = (f32::from(x), f32::from(y));
            square(x, y, (0.5, 0.5), 0., color.map(|part| part * light));
            if terrain == Terrain::Road {
                let gray = [0.17, 0.17, 0.18];
                square(x, y, (0.27, 0.27), 0.004, gray);
                for direction in rules::board::Direction::ALL {
                    let Some(next) = tile.step(direction) else {
                        continue;
                    };
                    if board.terrain(next) == Some(Terrain::Road) {
                        let way = (f32::from(next.x) - x, f32::from(next.y) - y);
                        let half = if way.0 == 0. {
                            (0.27, 0.12)
                        } else {
                            (0.12, 0.27)
                        };
                        square(x + way.0 * 0.38, y + way.1 * 0.38, half, 0.004, gray);
                        let line = if way.0 == 0. {
                            (0.015, 0.1)
                        } else {
                            (0.1, 0.015)
                        };
                        let paint = [0.6, 0.55, 0.35];
                        square(x + way.0 * 0.25, y + way.1 * 0.25, line, 0.006, paint);
                    }
                }
            }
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

/// Makes the drawn units match the picture. Nothing else is ever drawn.
pub fn models(
    desk: Res<Desk>,
    time: Res<Time>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut models: Query<(Entity, &mut Model, &mut Transform)>,
    mut turrets: Query<&mut Transform, Without<Model>>,
    mut players: Query<&mut AnimationPlayer>,
    mut commands: Commands,
) {
    let (Some(screen), Some(info)) = (&desk.screen, &desk.info) else {
        for (entity, ..) in &models {
            commands.entity(entity).despawn();
        }
        return;
    };
    let pieces = &screen.play.pieces;
    let mut missing: Vec<Name> = pieces.keys().copied().collect();
    let turn = 1. - (-14. * time.delta_secs()).exp();
    let hq_at = |at: Spot| pieces.values().any(|it| it.kind == Kind::Hq && it.at == at);
    for (entity, mut model, mut place) in &mut models {
        let same = pieces
            .get(&model.actor)
            .filter(|piece| form(piece) == model.form);
        let Some(piece) = same else {
            commands.entity(entity).despawn();
            continue;
        };
        missing.retain(|actor| *actor != model.actor);
        model.facing = toward(model.facing, piece.facing, turn);
        *place = stand(piece, model.facing, hq_at(piece.at));
        if let Some(turret) = model.turret
            && let Ok(mut turret) = turrets.get_mut(turret)
        {
            let aim = piece.aim.unwrap_or(piece.facing) - model.facing;
            model.aim = toward(model.aim, aim, turn);
            turret.rotation = Quat::from_rotation_y(-model.aim);
        }
        for track in &model.tracks {
            let along = (piece.driven / TANK_SCALE / TRACK_LENGTH).fract();
            let wanted = Affine2::from_translation(Vec2::Y * along);
            if materials
                .get(track)
                .is_some_and(|it| it.uv_transform != wanted)
                && let Some(mut track) = materials.get_mut(track)
            {
                track.uv_transform = wanted;
            }
        }
        if model.shots != piece.shots {
            model.shots = piece.shots;
            if let Some(mut player) = model.player.and_then(|it| players.get_mut(it).ok()) {
                player.start(look.clip);
            }
            let way = piece.aim.unwrap_or(piece.facing);
            let front = world(piece.at) + Vec3::new(way.cos() * 0.55, 0.34, way.sin() * 0.55);
            flash(&mut commands, &look, front, 0.28, 0.14);
        }
    }
    for actor in missing {
        let piece = &pieces[&actor];
        let side = piece.owner.map(|owner| info.players[owner.index()].color);
        let team = match side {
            Some(side) => look
                .teams
                .entry(side as usize)
                .or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color: shade(side),
                        perceptual_roughness: 0.54,
                        ..default()
                    })
                })
                .clone(),
            None => look.nobody.clone(),
        };
        let model = Model {
            actor,
            form: form(piece),
            shots: piece.shots,
            facing: piece.facing,
            aim: 0.,
            turret: None,
            tracks: Vec::new(),
            player: None,
        };
        let place = stand(piece, piece.facing, hq_at(piece.at));
        let mut root = commands.spawn((model, place, Visibility::default(), Team(team.clone())));
        build(
            &mut root,
            piece,
            &look,
            team,
            info.data.units.get(tank_id(piece)),
        );
    }
}

fn tank_id(piece: &Piece) -> usize {
    match piece.kind {
        Kind::Unit(unit) => unit.0,
        Kind::Hq => usize::MAX,
    }
}

fn form(piece: &Piece) -> Form {
    Form {
        kind: piece.kind,
        owner: piece.owner,
        marker: piece.marker,
    }
}

fn toward(from: f32, to: f32, share: f32) -> f32 {
    let way = (to - from + PI).rem_euclid(2. * PI) - PI;
    from + way * share
}

fn stand(piece: &Piece, facing: f32, shares: bool) -> Transform {
    if piece.kind == Kind::Hq {
        return Transform::from_translation(world(piece.at));
    }
    // Beside the HQ's bunker, so both can be seen.
    let (aside, scale) = if shares {
        (Vec3::new(0.1, 0.05, 0.12), 0.72)
    } else {
        (Vec3::ZERO, 1.)
    };
    let sunk = Vec3::new(1., 0.25 + 0.75 * piece.left, 1.);
    Transform::from_translation(world(piece.at) + aside)
        .with_rotation(Quat::from_rotation_y(-facing))
        .with_scale(sunk * scale)
}

#[derive(Component)]
pub struct Team(Handle<StandardMaterial>);

fn build(
    root: &mut EntityCommands,
    piece: &Piece,
    look: &Look,
    team: Handle<StandardMaterial>,
    unit: Option<&rules::data::Unit>,
) {
    let part = |mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>, at: Vec3, size: Vec3| {
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(at).with_scale(size),
        )
    };
    let v = Vec3::new;
    if piece.kind == Kind::Hq {
        let wall = if piece.marker {
            &look.remembered
        } else {
            &look.concrete
        };
        root.with_children(|parts| {
            parts.spawn(part(&look.cube, wall, v(0., 0.02, 0.), v(0.96, 0.04, 0.96)));
            parts.spawn(part(
                &look.cube,
                wall,
                v(-0.27, 0.19, -0.27),
                v(0.4, 0.32, 0.4),
            ));
            parts.spawn(part(
                &look.cube,
                &look.dark,
                v(-0.27, 0.25, -0.062),
                v(0.28, 0.06, 0.02),
            ));
            parts.spawn(part(
                &look.cube,
                &look.dark,
                v(-0.062, 0.25, -0.27),
                v(0.02, 0.06, 0.28),
            ));
            parts.spawn(part(
                &look.cube,
                &team,
                v(-0.27, 0.37, -0.27),
                v(0.44, 0.05, 0.44),
            ));
            parts.spawn(part(
                &look.disc,
                &look.dark,
                v(-0.4, 0.62, -0.4),
                v(0.025, 0.7, 0.025),
            ));
            parts.spawn(part(
                &look.cube,
                &team,
                v(-0.25, 0.87, -0.4),
                v(0.3, 0.18, 0.015),
            ));
        });
        return;
    }
    if piece.marker {
        // Flat and gray, so nobody takes a memory for a unit (12.22).
        let flat = part(
            &look.disc,
            &look.remembered,
            v(0., 0.03, 0.),
            v(0.62, 0.02, 0.62),
        );
        root.with_children(|parts| {
            parts.spawn((flat, NotShadowCaster));
        });
        return;
    }
    if unit.is_some_and(|unit| unit.id == "tank") {
        root.with_child((
            WorldAssetRoot(look.tank.clone()),
            Transform::from_scale(Vec3::splat(TANK_SCALE)),
        ));
        return;
    }
    // No model yet, so a simple team of three. Its name stands above it.
    root.with_children(|parts| {
        for (x, z) in [(0.16, 0.), (-0.12, 0.19), (-0.12, -0.19)] {
            parts.spawn(part(
                &look.body,
                &look.olive,
                v(x, 0.16, z),
                v(0.13, 0.12, 0.13),
            ));
            parts.spawn(part(
                &look.ball,
                &look.skin,
                v(x, 0.31, z),
                v(0.1, 0.1, 0.1),
            ));
            parts.spawn(part(
                &look.ball,
                &team,
                v(x - 0.01, 0.335, z),
                v(0.13, 0.09, 0.13),
            ));
            parts.spawn(part(
                &look.cube,
                &team,
                v(x - 0.08, 0.2, z),
                v(0.05, 0.13, 0.1),
            ));
            parts.spawn(part(
                &look.cube,
                &look.dark,
                v(x + 0.09, 0.2, z + 0.05),
                v(0.2, 0.025, 0.02),
            ));
        }
    });
}

/// Once a model has loaded, paints it and finds its moving parts.
pub fn prepare(
    look: Res<Look>,
    mut models: Query<(Entity, &mut Model, &Team)>,
    children: Query<&Children>,
    names: Query<&Name3>,
    paints: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    players: Query<(), With<AnimationPlayer>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for (root, mut model, team) in &mut models {
        if model.turret.is_some() {
            continue;
        }
        for part in children.iter_descendants(root) {
            if names.get(part).is_ok_and(|name| name.as_str() == "Turret") {
                model.turret = Some(part);
            }
            if players.contains(part) {
                model.player = Some(part);
                commands
                    .entity(part)
                    .insert(AnimationGraphHandle(look.graph.clone()));
            }
        }
        if model.turret.is_none() {
            continue;
        }
        for part in children.iter_descendants(root) {
            // The clip moves the barrel past the bounds Bevy worked out.
            commands.entity(part).insert(NoFrustumCulling);
            let Ok((name, paint)) = paints.get(part) else {
                continue;
            };
            if name.0 == "Team" {
                commands.entity(part).insert(MeshMaterial3d(team.0.clone()));
            } else if name.0.starts_with("Track") {
                let own = materials.get(&paint.0).cloned().unwrap_or_default();
                let own = materials.add(own);
                commands.entity(part).insert(MeshMaterial3d(own.clone()));
                model.tracks.push(own);
            }
        }
    }
}

type Name3 = bevy::prelude::Name;

fn flash(commands: &mut Commands, look: &Look, at: Vec3, size: f32, length: f32) {
    commands.spawn((
        Flash {
            age: 0.,
            length,
            size,
        },
        Mesh3d(look.ball.clone()),
        MeshMaterial3d(look.fire.clone()),
        NotShadowCaster,
        Transform::from_translation(at).with_scale(Vec3::ZERO),
    ));
}

pub fn effects(
    time: Res<Time>,
    mut desk: ResMut<Desk>,
    look: Res<Look>,
    mut flashes: Query<(Entity, &mut Flash, &mut Transform)>,
    mut commands: Commands,
) {
    let covered = desk.screen.is_none();
    if let Some(screen) = desk.screen.as_mut().filter(|it| !it.bursts.is_empty()) {
        for burst in std::mem::take(&mut screen.bursts) {
            let at = world(burst.at) + Vec3::Y * 0.2;
            let (size, length) = if burst.big { (0.95, 0.7) } else { (0.42, 0.25) };
            flash(&mut commands, &look, at, size, length);
        }
    }
    for (entity, mut flash, mut place) in &mut flashes {
        flash.age += time.delta_secs();
        let part = flash.age / flash.length;
        place.scale = Vec3::splat(flash.size * (part * PI).sin().max(0.));
        if part >= 1. || covered {
            commands.entity(entity).despawn();
        }
    }
}
