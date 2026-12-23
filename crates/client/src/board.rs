//! Terrain, units, buildings and effects. All of it comes from the picture in `playback`.

use std::{collections::BTreeMap, f32::consts::PI};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rules::{
    actor::Kind,
    board::Tile,
    command::{Handle as Name, PlayerId},
    data::{Data, Terrain},
};
use view::message::Color as Side;

use crate::{
    cast::{Cast, Puppet, Sheet},
    desk::Desk,
    playback::{Piece, Spot},
    scenery,
};

const PART: u8 = 16;
/// Seconds after the last bit of way until a unit counts as standing.
const HALT: f32 = 0.12;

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
    dark: Handle<StandardMaterial>,
    remembered: Handle<StandardMaterial>,
    ground: Handle<StandardMaterial>,
    fire: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    disc: Handle<Mesh>,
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
    /// The model itself, if this is more than a marker.
    puppet: Option<Entity>,
    driven: f32,
    halted: f32,
    falling: bool,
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut plain = |r, g, b| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.85,
            ..default()
        })
    };
    let (nobody, dark) = (plain(165, 168, 170), plain(42, 45, 42));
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
    commands.insert_resource(Look {
        teams: BTreeMap::new(),
        nobody,
        dark,
        remembered,
        ground,
        fire,
        cube: meshes.add(Cuboid::from_length(1.)),
        ball: meshes.add(Sphere::new(0.5).mesh().ico(2).expect("a small sphere")),
        disc: meshes.add(Cylinder::new(0.5, 1.)),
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
    commands.spawn((
        Ground(size),
        Mesh3d(meshes.add(scenery::outskirts(board))),
        MeshMaterial3d(look.ground.clone()),
    ));
    // A dark rim marks where the board ends and the land around it begins.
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
            let color = scenery::ground(terrain);
            let (x, y) = (f32::from(x), f32::from(y));
            square(x, y, (0.5, 0.5), 0., color.map(|part| part * light));
            if terrain == Terrain::Road {
                let gray = scenery::ASPHALT;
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

/// The name of a unit's or building's model in the lists.
fn model_id(kind: Kind, data: &Data) -> &str {
    match kind {
        Kind::Hq => "hq",
        Kind::Unit(unit) => &data.unit_values(unit).id,
    }
}

/// Makes the drawn units match the picture. Nothing else is ever drawn.
pub fn models(
    desk: Res<Desk>,
    time: Res<Time>,
    cast: Res<Cast>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut models: Query<(Entity, &mut Model, &mut Transform)>,
    mut puppets: Query<&mut Puppet>,
    mut turrets: Query<&mut Transform, Without<Model>>,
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
    let hq = cast.sheet("hq").expect("the HQ has a model");
    for (entity, mut model, mut place) in &mut models {
        let same = pieces
            .get(&model.actor)
            .filter(|piece| form(piece) == model.form);
        let Some(piece) = same else {
            commands.entity(entity).despawn();
            continue;
        };
        missing.retain(|actor| *actor != model.actor);
        let mut puppet = model.puppet.and_then(|it| puppets.get_mut(it).ok());
        let turret = puppet.as_ref().and_then(|it| it.turret);
        // Whoever has no turret turns as a whole.
        let ahead = match turret {
            Some(_) => piece.facing,
            None => piece.aim.unwrap_or(piece.facing),
        };
        model.facing = toward(model.facing, ahead, turn);
        *place = stand(piece, model.facing, hq_at(piece.at).then_some(hq));
        if let Some(mut turret) = turret.and_then(|it| turrets.get_mut(it).ok()) {
            let aim = piece.aim.unwrap_or(piece.facing) - model.facing;
            model.aim = toward(model.aim, aim, turn);
            turret.rotation = Quat::from_rotation_y(-model.aim);
        }
        let Some(puppet) = &mut puppet else {
            continue;
        };
        if model.driven != piece.driven {
            (model.driven, model.halted) = (piece.driven, 0.);
        } else {
            model.halted += time.delta_secs();
        }
        puppet.driven = piece.driven;
        puppet.steady = match piece.kind {
            Kind::Hq if piece.suspended => "Suspended",
            Kind::Hq if piece.owner.is_none() => "Neutral",
            Kind::Unit(_) if model.halted < HALT && piece.driven > 0. => "Move",
            _ => "Idle",
        };
        if piece.left < 1. && !model.falling {
            model.falling = true;
            puppet.once = Some("Destroyed");
        }
        if model.shots != piece.shots {
            model.shots = piece.shots;
            puppet.once = Some("Fire");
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
        let place = stand(piece, piece.facing, hq_at(piece.at).then_some(hq));
        let root = commands.spawn((place, Visibility::default())).id();
        // Flat and gray, so nobody takes a memory for a unit (12.22). Buildings stay in place, so
        // theirs is a gray model.
        let puppet = if piece.marker && piece.kind != Kind::Hq {
            commands.spawn((
                ChildOf(root),
                Mesh3d(look.disc.clone()),
                MeshMaterial3d(look.remembered.clone()),
                Transform::from_xyz(0., 0.03, 0.).with_scale(Vec3::new(0.62, 0.02, 0.62)),
                NotShadowCaster,
            ));
            None
        } else {
            let id = model_id(piece.kind, &info.data);
            let scale = cast.sheet(id).map_or(1., |sheet| sheet.scale);
            let mut puppet = Puppet::new(id, team);
            if piece.marker {
                puppet = puppet.faded(look.remembered.clone());
            }
            let model = commands.spawn((
                ChildOf(root),
                puppet,
                Transform::from_scale(Vec3::splat(scale)),
            ));
            Some(model.id())
        };
        commands.entity(root).insert(Model {
            actor,
            form: form(piece),
            shots: piece.shots,
            facing: piece.facing,
            aim: 0.,
            puppet,
            driven: piece.driven,
            halted: HALT,
            falling: false,
        });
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

/// With `on`, the unit shares its tile with that building and stands on its free place.
fn stand(piece: &Piece, facing: f32, on: Option<&Sheet>) -> Transform {
    if piece.kind == Kind::Hq {
        return Transform::from_translation(world(piece.at));
    }
    let (aside, scale) = on.map_or((Vec3::ZERO, 1.), |sheet| {
        (Vec3::from(sheet.stand) * sheet.scale, sheet.stand_scale)
    });
    Transform::from_translation(world(piece.at) + aside)
        .with_rotation(Quat::from_rotation_y(-facing))
        .with_scale(Vec3::splat(scale))
}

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
