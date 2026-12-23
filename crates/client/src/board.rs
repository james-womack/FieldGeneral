//! Terrain, units, buildings and effects. All of it comes from the picture in `playback`.

use std::{
    collections::BTreeMap,
    f32::consts::PI,
    hash::{DefaultHasher, Hash, Hasher},
};

use bevy::{light::NotShadowCaster, prelude::*};
use rules::{
    actor::Kind,
    board::{Board, Direction, Layer, Tile},
    combat::blast_tiles,
    command::{Handle as Name, PlayerId},
    data::{Building, Data, Fire, MovementClass, Terrain},
};
use view::message::Color as Side;

use crate::{
    blast::{Blaster, Boom, Kit, Shake},
    cast::{Cast, Puppet, Sheet},
    desk::{Desk, scene},
    land::{self, Land},
    menu::Menu,
    playback::{Piece, Puff, Spot},
    scenery::{self, Shape},
    smoke::Smoke,
    sound::{self, Sounds},
    water::{self, Water},
};

const PART: u8 = 16;
/// Seconds after the last bit of way until a unit counts as standing.
const HALT: f32 = 0.12;
/// Seconds between two strokes of someone at work.
const STROKE: f32 = 2.4;
/// How high aircraft fly over the ground.
pub const ALTITUDE: f32 = 0.95;
/// How fast a unit rises and falls.
const CLIMB: f32 = 4.5;
/// Places on a flight deck, along the ship and to its right, and how small aircraft are there.
const DECK: [(f32, f32); 2] = [(0.16, 0.05), (-0.24, 0.05)];
const DECK_HEIGHT: f32 = 0.135;
const DECK_SCALE: f32 = 0.45;

pub fn shade(side: Side) -> Color {
    match side {
        Side::Blue => Color::srgb_u8(0x21, 0x85, 0xf5),
        Side::Red => Color::srgb_u8(0xe0, 0x2a, 0x32),
        Side::Green => Color::srgb_u8(0x10, 0xb3, 0x6d),
        Side::Purple => Color::srgb_u8(0x98, 0x44, 0xec),
        Side::Orange => Color::srgb_u8(0xf5, 0x7c, 0x12),
        Side::Yellow => Color::srgb_u8(0xf2, 0xcf, 0x1d),
        Side::Pink => Color::srgb_u8(0xf4, 0x6f, 0xb5),
        Side::Black => Color::srgb_u8(0x26, 0x2a, 0x33),
    }
}

#[derive(Resource)]
pub struct Look {
    teams: BTreeMap<usize, Handle<StandardMaterial>>,
    nobody: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    remembered: Handle<StandardMaterial>,
    /// Marks the tile below an aircraft.
    below: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    disc: Handle<Mesh>,
}

impl Look {
    fn team(
        &mut self,
        side: Option<Side>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let Some(side) = side else {
            return self.nobody.clone();
        };
        let team = self.teams.entry(side as usize).or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: shade(side),
                perceptual_roughness: 0.54,
                ..default()
            })
        });
        team.clone()
    }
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
    acts: u32,
    /// Seconds since its last stroke of work.
    idle: f32,
    layer: Layer,
    /// How far above or below the ground of its layer it is now.
    up: f32,
    /// A line down to the tile it flies over, and a mark there.
    stem: Option<[Entity; 2]>,
}

#[derive(Clone, Copy, PartialEq)]
struct Form {
    kind: Kind,
    owner: Option<PlayerId>,
    marker: bool,
    site: bool,
}

/// A part of the ground, by its corner, with a number that changes with what it shows.
#[derive(Component)]
pub struct Ground(Option<(u8, u8)>, u64);

/// Land this far around a part has a say in how the part looks.
const SAY: i32 = 3;

fn number(what: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    what.hash(&mut hasher);
    hasher.finish()
}

/// Changes with everything that a part is made of.
fn part_number(board: &Board, x: u8, y: u8) -> u64 {
    let near = |from: u8| i32::from(from) - SAY..i32::from(from) + i32::from(PART) + SAY;
    let at = around(board);
    let land = near(x).flat_map(|x| near(y).map(move |y| (x, y)));
    number(land.map(|(x, y)| at(x, y)).collect::<Vec<_>>())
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
    let below = materials.add(StandardMaterial {
        base_color: Color::srgba(1., 1., 1., 0.55),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(Look {
        teams: BTreeMap::new(),
        nobody,
        dark,
        remembered,
        below,
        cube: meshes.add(Cuboid::from_length(1.)),
        disc: meshes.add(Cylinder::new(0.5, 1.)),
    });
}

/// A place on the ground. Whoever stands on a mountain is on top of it.
pub fn spot(land: &Land, board: &Board, at: Spot) -> Vec3 {
    world(at) + Vec3::Y * land.height(&around(board), at.0, at.1)
}

/// Where a layer lies, compared with the ground.
fn level(layer: Layer) -> f32 {
    match layer {
        Layer::Ground => 0.,
        Layer::Surface | Layer::Aboard => water::LEVEL,
        // Its clip takes it down. This keeps the sail out of the water, or its owner would lose it.
        Layer::Submerged => water::LEVEL + 0.1,
        Layer::Air => ALTITUDE,
    }
}

/// The same place in a layer.
fn layered(land: &Land, board: &Board, at: Spot, layer: Layer) -> Vec3 {
    spot(land, board, at) + Vec3::Y * level(layer)
}

fn terrain_at(board: &Board, at: Spot) -> Option<Terrain> {
    board.terrain(Tile::new(at.0.round() as u8, at.1.round() as u8))
}

/// Which way a building looks. A Naval Yard faces its water.
fn front(board: &Board, piece: &Piece) -> f32 {
    if piece.kind != Kind::Building(Building::NavalYard) {
        return 0.;
    }
    let tile = Tile::new(piece.at.0.round() as u8, piece.at.1.round() as u8);
    let wet = |side: &Direction| {
        let beside = tile.step(*side).and_then(|it| board.terrain(it));
        beside == Some(Terrain::Water)
    };
    match Direction::ALL.into_iter().find(wet) {
        Some(Direction::South) => PI / 2.,
        Some(Direction::West) => PI,
        Some(Direction::North) => -PI / 2.,
        Some(Direction::East) | None => 0.,
    }
}

/// The clips of something that goes from one layer to another, and how it stays there.
fn passage(from: Layer, to: Layer) -> Option<&'static str> {
    Some(match (from, to) {
        (Layer::Air, Layer::Air) => return None,
        (_, Layer::Air) => "TakeOff",
        (Layer::Air, _) => "Land",
        (Layer::Surface, Layer::Submerged) => "Dive",
        (Layer::Submerged, Layer::Surface) => "Surface",
        (Layer::Surface, Layer::Ground) => "Beach",
        (Layer::Ground, Layer::Surface) => "Refloat",
        _ => return None,
    })
}

fn world(at: Spot) -> Vec3 {
    Vec3::new(at.0, 0., at.1)
}

/// Builds the ground when a board appears, and again wherever the editor changes it. The map is no
/// secret, so it stays under the cover.
pub fn terrain(
    desk: Res<Desk>,
    menu: Res<Menu>,
    look: Res<Look>,
    land: Res<Land>,
    water: Res<Water>,
    parts: Query<(Entity, &Ground)>,
    mut last: Local<Option<Board>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let bench = menu.editor().map(|bench| &bench.board);
    let board = bench.or(desk.screen.as_ref().map(|screen| &screen.known.board));
    let Some(board) = board.filter(|_| land.ready()) else {
        return;
    };
    if last.as_ref() == Some(board) {
        return;
    }
    *last = Some(board.clone());
    let mut wanted = BTreeMap::new();
    for x in (0..board.width()).step_by(PART.into()) {
        for y in (0..board.height()).step_by(PART.into()) {
            wanted.insert(Some((x, y)), part_number(board, x, y));
        }
    }
    // Beyond the edge only the size and the land along the edge count.
    let (width, height) = (board.width(), board.height());
    let edge =
        |tile: &Tile| tile.x == 0 || tile.y == 0 || tile.x == width - 1 || tile.y == height - 1;
    let rim = board.tiles().filter(|(tile, _)| edge(tile));
    wanted.insert(None, number((width, height, rim.collect::<Vec<_>>())));
    let mut done = std::collections::BTreeSet::new();
    for (entity, part) in &parts {
        if wanted.get(&part.0) == Some(&part.1) {
            done.insert(part.0);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (part, number) in wanted {
        let Some((x, y)) = part.filter(|_| !done.contains(&part)) else {
            continue;
        };
        commands.spawn((
            Ground(part, number),
            Mesh3d(meshes.add(part_mesh(&land, board, x, y))),
            MeshMaterial3d(land.paint.clone()),
        ));
        let tiles = part_tiles(board, x, y);
        if let Some(surface) = water::surface(tiles, &around(board)) {
            commands.spawn((
                Ground(part, number),
                Mesh3d(meshes.add(surface)),
                MeshMaterial3d(water.0.clone()),
                NotShadowCaster,
            ));
        }
    }
    if done.contains(&None) {
        return;
    }
    let rim = board.tiles().filter(|(tile, _)| edge(tile));
    let rim = Ground(None, number((width, height, rim.collect::<Vec<_>>()))).1;
    commands.spawn((
        Ground(None, rim),
        Mesh3d(meshes.add(scenery::outskirts(board))),
        MeshMaterial3d(land.paint.clone()),
    ));
    // A dark rim marks where the board ends and the land around it begins.
    let (width, height) = (f32::from(width), f32::from(height));
    let middle = Vec3::new((width - 1.) / 2., -0.26, (height - 1.) / 2.);
    for (way, along) in [(Vec3::X * width, height), (Vec3::Z * height, width)] {
        for side in [-0.5, 0.5] {
            let outward = way.normalize();
            let at = middle + way * side + outward * 0.15 * side;
            let across = (Vec3::ONE - Vec3::Y - outward) * (along + 0.3);
            commands.spawn((
                Ground(None, rim),
                Mesh3d(look.cube.clone()),
                MeshMaterial3d(look.dark.clone()),
                Transform::from_translation(at).with_scale(across + outward * 0.15 + Vec3::Y * 0.5),
            ));
        }
    }
}

/// The land on any tile, for whatever builds the ground.
pub fn around(board: &Board) -> impl Fn(i32, i32) -> Option<land::Name> {
    |x, y| {
        let tile = Tile::new(u8::try_from(x).ok()?, u8::try_from(y).ok()?);
        board.terrain(tile).map(land::name)
    }
}

fn part_tiles(board: &Board, x: u8, y: u8) -> impl Iterator<Item = (i32, i32)> {
    let (right, low) = (board.width().min(x + PART), board.height().min(y + PART));
    (x..right).flat_map(move |x| (y..low).map(move |y| (x.into(), y.into())))
}

fn part_mesh(land: &Land, board: &Board, x0: u8, y0: u8) -> Mesh {
    let mut shape = Shape::default();
    for tile in part_tiles(board, x0, y0) {
        land.tile(&mut shape, tile, &around(board));
    }
    shape.mesh()
}

/// The name of a unit's or building's model in the lists.
pub fn model_id(kind: Kind, data: &Data) -> &str {
    match kind {
        Kind::Building(building) => building.id(),
        Kind::Unit(unit) => &data.unit_values(unit).id,
    }
}

/// Makes the drawn units match the picture. Nothing else is ever drawn.
pub fn models(
    desk: Res<Desk>,
    menu: Res<Menu>,
    time: Res<Time>,
    land: Res<Land>,
    cast: Res<Cast>,
    kit: Res<Kit>,
    smoke: Res<Smoke>,
    mut shake: ResMut<Shake>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut models: Query<(Entity, &mut Model, &mut Transform)>,
    mut puppets: Query<&mut Puppet>,
    mut turrets: Query<&mut Transform, Without<Model>>,
    mut commands: Commands,
) {
    let Some(scene) = scene(&desk, &menu) else {
        for (entity, ..) in &models {
            commands.entity(entity).despawn();
        }
        return;
    };
    let (pieces, data) = (scene.pieces, scene.data);
    let ground = |at: Spot| spot(&land, scene.board, at);
    let mut missing: Vec<Name> = pieces.keys().copied().collect();
    let turn = 1. - (-14. * time.delta_secs()).exp();
    // The deck an aircraft is on: how the ship heads, and its place there.
    let deck = |piece: &Piece| {
        let near = |it: &&Piece| it.at == piece.at && it.layer == Layer::Surface;
        let ship = pieces.values().find(near)?;
        let mut aboard = pieces
            .values()
            .filter(|it| it.at == piece.at && it.layer == Layer::Aboard);
        let place = aboard.position(|it| std::ptr::eq(it, piece))?;
        Some((ship.facing, DECK[place % DECK.len()]))
    };
    // What a unit shares its tile with.
    let under = |piece: &Piece| {
        if piece.layer != Layer::Ground {
            return None;
        }
        let here = |it: &&Piece| it.kind.is_building() && it.at == piece.at;
        let site = pieces.values().find(here);
        let building = site.map(|it| model_id(it.kind, data));
        let tile = Tile::new(piece.at.0.round() as u8, piece.at.1.round() as u8);
        let well = scene.board.has_well(tile) && piece.at == (tile.x.into(), tile.y.into());
        let id = building.or(well.then_some(maps::OIL_WELL));
        let sheet = cast.sheet(id.or(piece.site.then_some("work_site"))?)?;
        Some((sheet, site.map_or(0., |site| front(scene.board, site))))
    };
    let stand = |piece: &Piece, facing: f32, up: f32| {
        let at = ground(piece.at) + Vec3::Y * up;
        if piece.kind.is_building() {
            let turn = Quat::from_rotation_y(-front(scene.board, piece));
            return Transform::from_translation(at).with_rotation(turn);
        }
        if piece.layer == Layer::Aboard
            && let Some((heading, (along, aside))) = deck(piece)
        {
            let turn = Quat::from_rotation_y(-heading);
            let place = at + turn * Vec3::new(along, DECK_HEIGHT, aside);
            return Transform::from_translation(place)
                .with_rotation(turn)
                .with_scale(Vec3::splat(DECK_SCALE));
        }
        self::stand(at, facing, under(piece))
    };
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
        let goal = level(piece.layer);
        let climb = 1. - (-CLIMB * time.delta_secs()).exp();
        model.up += (goal - model.up) * climb;
        if (goal - model.up).abs() < 0.002 {
            model.up = goal;
        }
        *place = stand(piece, model.facing, model.up);
        if let Some(parts) = model.stem {
            for (part, wanted) in parts.into_iter().zip(stem(model.up, piece.layer)) {
                if let Ok(mut part) = turrets.get_mut(part) {
                    *part = wanted;
                }
            }
        }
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
        puppet.advanced = piece.advanced;
        if model.acts != piece.act.0 {
            model.acts = piece.act.0;
            puppet.once = Some(piece.act.1);
            model.idle = 0.;
        }
        model.idle += time.delta_secs();
        if let Some(clip) = piece.works.filter(|_| model.idle > STROKE) {
            puppet.once = Some(clip);
            model.idle = 0.;
        }
        if model.layer != piece.layer {
            let change = passage(model.layer, piece.layer);
            puppet.once = change.or(puppet.once);
            model.layer = piece.layer;
        }
        let class = piece.kind.unit().map(|unit| data.unit_values(unit).class);
        let moves = model.halted < HALT && piece.driven > 0.;
        puppet.steady = match piece.kind {
            Kind::Unit(_) if class == Some(MovementClass::Air) && piece.layer != Layer::Air => {
                "Parked"
            }
            Kind::Unit(_) if piece.layer == Layer::Submerged => match moves {
                true => "MoveSubmerged",
                false => "Submerged",
            },
            Kind::Unit(_) if class == Some(MovementClass::Sea) && piece.layer == Layer::Ground => {
                match moves {
                    true => "MoveBeached",
                    false => "Beached",
                }
            }
            Kind::Building(_) if piece.suspended => "Suspended",
            Kind::Building(_) if piece.owner.is_none() => "Neutral",
            Kind::Building(_) if piece.busy => "Produce",
            Kind::Unit(_) if moves => "Move",
            _ => "Idle",
        };
        if piece.left < 1. && !model.falling {
            model.falling = true;
            puppet.once = Some("Destroyed");
        }
        // A vehicle is in pieces as soon as the fire hides it. Ships go down as a whole.
        let vehicle =
            class.is_some_and(|class| !matches!(class, MovementClass::Foot | MovementClass::Sea));
        if vehicle && piece.left < 0.8 {
            commands.entity(entity).insert(Visibility::Hidden);
        }
        if model.shots != piece.shots {
            model.shots = piece.shots;
            let weapons = piece
                .kind
                .unit()
                .map(|unit| &data.unit_values(unit).weapons);
            let second =
                weapons.is_some_and(|all| all.len() > 1 && all.get(1) == piece.weapon.as_ref());
            puppet.once = Some(if second { "Fire2" } else { "Fire" });
            let way = piece.aim.unwrap_or(piece.facing);
            let high = model.up + if piece.layer == Layer::Air { 0.1 } else { 0.34 };
            let front = ground(piece.at) + Vec3::new(way.cos() * 0.55, high, way.sin() * 0.55);
            let foot = matches!(piece.kind, Kind::Unit(unit)
                if data.unit_values(unit).class == MovementClass::Foot);
            let mut blaster = Blaster {
                commands: &mut commands,
                kit: &kit,
                smoke: &smoke,
                materials: &mut materials,
                shake: &mut shake,
                ground: &|_, _| 0.,
                menu: false,
                seed: piece.shots as i32,
            };
            // Nothing flashes under water.
            if piece.layer != Layer::Submerged {
                blaster.muzzle(front, way, if foot { 0.2 } else { 0.42 });
            }
        }
    }
    for actor in missing {
        let piece = &pieces[&actor];
        let team = look.team(scene.side(piece.owner), &mut materials);
        let up = level(piece.layer);
        let place = stand(piece, piece.facing, up);
        let root = commands.spawn((place, Visibility::default())).id();
        // Flat and gray, so nobody takes a memory for a unit (12.22). Buildings stay in place, so
        // theirs is a gray model.
        let puppet = if piece.marker && piece.kind.is_unit() {
            commands.spawn((
                ChildOf(root),
                Mesh3d(look.disc.clone()),
                MeshMaterial3d(look.remembered.clone()),
                Transform::from_xyz(0., 0.03, 0.).with_scale(Vec3::new(0.62, 0.02, 0.62)),
                NotShadowCaster,
            ));
            None
        } else {
            let id = model_id(piece.kind, data);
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
            let model = model.id();
            if piece.site {
                // It stays in the middle of the tile while its builder stands beside it.
                let site = cast.sheet("work_site").expect("the work site has a model");
                let back = place.compute_affine().inverse();
                let whole = Transform::from_translation(ground(piece.at))
                    .with_scale(Vec3::splat(site.scale));
                let team = look.team(scene.side(piece.owner), &mut materials);
                commands.spawn((
                    ChildOf(root),
                    Puppet::new("work_site", team),
                    Transform::from_matrix((back * whole.compute_affine()).into()),
                ));
            }
            Some(model)
        };
        let flies = piece.kind.unit().is_some_and(|unit| {
            data.unit_values(unit).class == MovementClass::Air && !piece.marker
        });
        let stem = flies.then(|| {
            stem(up, piece.layer).map(|place| {
                let mark = (
                    ChildOf(root),
                    Mesh3d(look.disc.clone()),
                    MeshMaterial3d(look.below.clone()),
                    place,
                    NotShadowCaster,
                );
                commands.spawn(mark).id()
            })
        });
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
            acts: piece.act.0,
            idle: 0.,
            layer: piece.layer,
            up,
            stem,
        });
    }
}

/// The model of an Oil Well with whoever holds it.
#[derive(Component)]
pub struct Well(Tile, Option<PlayerId>);

/// Oil Wells belong to the land, so they have no piece of their own.
pub fn wells(
    desk: Res<Desk>,
    menu: Res<Menu>,
    land: Res<Land>,
    cast: Res<Cast>,
    mut look: ResMut<Look>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shown: Query<(Entity, &Well)>,
    mut commands: Commands,
) {
    let mut wanted = BTreeMap::new();
    let scene = scene(&desk, &menu);
    if let Some(scene) = &scene {
        for &tile in scene.board.wells() {
            let at = (tile.x.into(), tile.y.into());
            let holds = |it: &&Piece| it.claims && it.at == at;
            let holder = scene.pieces.values().find(holds);
            wanted.insert(tile, holder.and_then(|it| it.owner));
        }
    }
    for (entity, Well(tile, holder)) in &shown {
        if wanted.get(tile) == Some(holder) {
            wanted.remove(tile);
        } else {
            commands.entity(entity).despawn();
        }
    }
    let (Some(scene), Some(sheet)) = (scene, cast.sheet(maps::OIL_WELL)) else {
        return;
    };
    for (tile, holder) in wanted {
        let team = look.team(scene.side(holder), &mut materials);
        let steady = if holder.is_some() { "Idle" } else { "Neutral" };
        let at = spot(&land, scene.board, (tile.x.into(), tile.y.into()));
        commands.spawn((
            Well(tile, holder),
            Puppet::new(maps::OIL_WELL, team).doing(steady),
            Transform::from_translation(at).with_scale(Vec3::splat(sheet.scale)),
        ));
    }
}

fn form(piece: &Piece) -> Form {
    Form {
        kind: piece.kind,
        owner: piece.owner,
        marker: piece.marker,
        site: piece.site,
    }
}

fn toward(from: f32, to: f32, share: f32) -> f32 {
    let way = (to - from + PI).rem_euclid(2. * PI) - PI;
    from + way * share
}

/// With `on`, the unit shares its tile with that building, which looks that way, and stands on its
/// free place.
fn stand(at: Vec3, facing: f32, on: Option<(&Sheet, f32)>) -> Transform {
    let (aside, scale) = on.map_or((Vec3::ZERO, 1.), |(sheet, front)| {
        let turn = Quat::from_rotation_y(-front);
        (
            turn * Vec3::from(sheet.stand) * sheet.scale,
            sheet.stand_scale,
        )
    });
    Transform::from_translation(at + aside)
        .with_rotation(Quat::from_rotation_y(-facing))
        .with_scale(Vec3::splat(scale))
}

/// The line from an aircraft down to its tile and the mark there. Without them nobody could tell
/// which tile it is over. They hang from the aircraft, and vanish when it is down.
fn stem(up: f32, layer: Layer) -> [Transform; 2] {
    let high = if layer == Layer::Air { up } else { 0. };
    let shown = if high > 0.05 { 1. } else { 0. };
    [
        Transform::from_xyz(0., -high / 2., 0.).with_scale(Vec3::new(0.018, high, 0.018) * shown),
        Transform::from_xyz(0., 0.03 - high, 0.).with_scale(Vec3::new(0.3, 0.008, 0.3) * shown),
    ]
}

/// Shows what weapons do where the player on the screen sees it.
pub fn effects(
    mut desk: ResMut<Desk>,
    land: Res<Land>,
    kit: Res<Kit>,
    smoke: Res<Smoke>,
    mut look: ResMut<Look>,
    mut shake: ResMut<Shake>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sounds: ResMut<Sounds>,
    mut commands: Commands,
    mut count: Local<i32>,
) {
    let Desk { screen, info, .. } = &mut *desk;
    let (Some(screen), Some(info)) = (screen, info) else {
        return;
    };
    for ((x, z), puff) in std::mem::take(&mut screen.puffs) {
        *count += 1;
        let board = &screen.known.board;
        let at = spot(&land, board, (x, z));
        let team = look.team(
            Some(info.players[screen.known.you.index()].color),
            &mut materials,
        );
        let mut blaster = Blaster {
            commands: &mut commands,
            kit: &kit,
            smoke: &smoke,
            materials: &mut materials,
            shake: &mut shake,
            ground: &|x, z| spot(&land, board, (x, z)).y,
            menu: false,
            seed: *count,
        };
        let values = &info.data.match_values;
        let radius = match puff {
            Puff::Ping => values.sonar_radius,
            _ => values.radar_radius,
        };
        blaster.puff(puff, at, &team, radius as f32);
        if let Some((key, gain)) = sound::small(puff) {
            sounds.effect(key, at, gain);
        }
    }
    for flight in std::mem::take(&mut screen.flights) {
        *count += 1;
        let board = &screen.known.board;
        let [from, to] = [flight.from, flight.to].map(|(place, layer)| {
            let at = layered(&land, board, place, layer);
            let wet = layer == Layer::Ground && terrain_at(board, place) == Some(Terrain::Water);
            at + Vec3::Y * if wet { water::LEVEL } else { 0. }
        });
        let weapon = &info.data.weapons[flight.weapon.0];
        let mut blaster = Blaster {
            commands: &mut commands,
            kit: &kit,
            smoke: &smoke,
            materials: &mut materials,
            shake: &mut shake,
            ground: &|_, _| 0.,
            menu: false,
            seed: *count,
        };
        let high = if weapon.fire == Fire::Indirect {
            1.
        } else {
            0.1
        };
        if weapon.id.contains("torpedo") {
            blaster.torpedo(from, to, flight.seconds);
        } else {
            blaster.shell_flight(from, to, high, flight.seconds);
        }
    }
    for burst in std::mem::take(&mut screen.bursts) {
        *count += 1;
        let board = &screen.known.board;
        let ground = terrain_at(board, burst.at);
        // Whatever comes down on the sea throws up water instead of dirt.
        let wet = burst.layer != Layer::Air && ground == Some(Terrain::Water);
        let at = match (burst.layer, wet) {
            (Layer::Ground, true) => layered(&land, board, burst.at, Layer::Surface),
            (Layer::Aboard, _) => layered(&land, board, burst.at, Layer::Surface),
            (layer, _) => layered(&land, board, burst.at, layer),
        };
        let kind = info.data.weapons[burst.weapon.0].damage_type;
        let boom = Boom::of(&info.data.damage_types[kind.0].id);
        let end = burst.killed.map(|(kind, owner)| {
            let side = owner.map(|owner| info.players[owner.index()].color);
            let class = match kind {
                Kind::Unit(unit) => Some(info.data.unit_values(unit).class),
                Kind::Building(_) => None,
            };
            (class, look.team(side, &mut materials))
        });
        let mut blaster = Blaster {
            commands: &mut commands,
            kit: &kit,
            smoke: &smoke,
            materials: &mut materials,
            shake: &mut shake,
            ground: &|x, z| spot(&land, board, (x, z)).y,
            menu: false,
            seed: *count,
        };
        // A vehicle's own explosion is larger than any hit.
        if end
            .as_ref()
            .is_none_or(|(class, _)| *class == Some(MovementClass::Foot))
        {
            match burst.layer {
                _ if wet => blaster.splash(at, if boom == Boom::Dirt { 0.5 } else { 1. }),
                Layer::Air => blaster.air_hit(at, boom),
                _ => blaster.hit(boom, at),
            }
            let heard = if wet {
                "effect/splash"
            } else {
                sound::impact(boom)
            };
            sounds.effect(heard, at, 0.9);
            let radius = info.data.weapon(burst.weapon).blast.filter(|_| burst.wide);
            if let Some(radius @ 1..) = radius {
                // Everything around is torn up as well, so the whole area shows.
                let middle = Tile::new(burst.at.0.round() as u8, burst.at.1.round() as u8);
                for tile in blast_tiles(board, radius, middle).filter(|it| *it != middle) {
                    let near = tile.distance(middle) == 1;
                    let at = spot(&land, board, (tile.x.into(), tile.y.into()));
                    if board.terrain(tile) == Some(Terrain::Water) {
                        let size = if near { 0.9 } else { 0.5 };
                        blaster.splash(at + Vec3::Y * water::LEVEL, size);
                        continue;
                    }
                    blaster.hit(if near { Boom::Shell } else { Boom::Dirt }, at);
                }
            }
        }
        if let Some((class, team)) = &end {
            match class {
                Some(MovementClass::Sea) if wet => blaster.sink(at, team),
                Some(MovementClass::Air) if burst.layer == Layer::Air => {
                    blaster.kill(MovementClass::Air, at, team);
                }
                // Parked, or aground.
                Some(MovementClass::Air | MovementClass::Sea) => {
                    blaster.kill(MovementClass::Wheeled, at, team);
                }
                Some(class) => blaster.kill(*class, at, team),
                None => blaster.collapse(at, team),
            }
            if *class == Some(MovementClass::Sea) && wet {
                sounds.effect(sound::impact(Boom::Mushroom), at, 0.9);
                sounds.later("effect/sink", at, 0.9, 0.5);
            } else if *class == Some(MovementClass::Foot) {
                sounds.later("effect/kit", at, 0.6, 0.35);
            } else {
                sounds.effect(sound::impact(Boom::Mushroom), at, 1.);
                sounds.later("effect/wreck", at, 0.7, 0.7);
            }
        }
    }
}
