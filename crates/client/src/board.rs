//! Terrain, units, buildings and effects. All of it comes from the picture in `playback`.

use std::{
    collections::BTreeMap,
    f32::consts::PI,
    hash::{DefaultHasher, Hash, Hasher},
};

use bevy::{light::NotShadowCaster, prelude::*};
use rules::{
    actor::Kind,
    board::{Board, Tile},
    combat::blast_tiles,
    command::{Handle as Name, PlayerId},
    data::{Data, Fire, MovementClass},
};
use view::message::Color as Side;

use crate::{
    blast::{Blaster, Boom, Kit, Shake},
    cast::{Cast, Puppet, Sheet},
    desk::{Desk, scene},
    land::{self, Land},
    menu::Menu,
    playback::{Piece, Spot},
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
    commands.insert_resource(Look {
        teams: BTreeMap::new(),
        nobody,
        dark,
        remembered,
        cube: meshes.add(Cuboid::from_length(1.)),
        disc: meshes.add(Cylinder::new(0.5, 1.)),
    });
}

/// A place on the ground. Whoever stands on a mountain is on top of it.
pub fn spot(land: &Land, board: &Board, at: Spot) -> Vec3 {
    world(at) + Vec3::Y * land.height(&around(board), at.0, at.1)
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
    // What a unit shares its tile with.
    let under = |piece: &Piece| {
        let here = |it: &&Piece| it.kind.is_building() && it.at == piece.at;
        let building = pieces.values().find(here).map(|it| model_id(it.kind, data));
        let tile = Tile::new(piece.at.0.round() as u8, piece.at.1.round() as u8);
        let well = scene.board.has_well(tile) && piece.at == (tile.x.into(), tile.y.into());
        let id = building.or(well.then_some(maps::OIL_WELL));
        cast.sheet(id.or(piece.site.then_some("work_site"))?)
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
        *place = stand(ground(piece.at), piece, model.facing, under(piece));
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
        puppet.steady = match piece.kind {
            Kind::Building(_) if piece.suspended => "Suspended",
            Kind::Building(_) if piece.owner.is_none() => "Neutral",
            Kind::Building(_) if piece.busy => "Produce",
            Kind::Unit(_) if model.halted < HALT && piece.driven > 0. => "Move",
            _ => "Idle",
        };
        if piece.left < 1. && !model.falling {
            model.falling = true;
            puppet.once = Some("Destroyed");
        }
        // A vehicle is in pieces as soon as the fire hides it.
        let vehicle = matches!(piece.kind, Kind::Unit(unit)
            if data.unit_values(unit).class != MovementClass::Foot);
        if vehicle && piece.left < 0.8 {
            commands.entity(entity).insert(Visibility::Hidden);
        }
        if model.shots != piece.shots {
            model.shots = piece.shots;
            puppet.once = Some("Fire");
            let way = piece.aim.unwrap_or(piece.facing);
            let front = ground(piece.at) + Vec3::new(way.cos() * 0.55, 0.34, way.sin() * 0.55);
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
            blaster.muzzle(front, way, if foot { 0.2 } else { 0.42 });
        }
    }
    for actor in missing {
        let piece = &pieces[&actor];
        let team = look.team(scene.side(piece.owner), &mut materials);
        let place = stand(ground(piece.at), piece, piece.facing, under(piece));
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

/// With `on`, the unit shares its tile with that building and stands on its free place.
fn stand(at: Vec3, piece: &Piece, facing: f32, on: Option<&Sheet>) -> Transform {
    if piece.kind.is_building() {
        return Transform::from_translation(at);
    }
    let (aside, scale) = on.map_or((Vec3::ZERO, 1.), |sheet| {
        (Vec3::from(sheet.stand) * sheet.scale, sheet.stand_scale)
    });
    Transform::from_translation(at + aside)
        .with_rotation(Quat::from_rotation_y(-facing))
        .with_scale(Vec3::splat(scale))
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
        blaster.puff(puff, at, &team, info.data.match_values.radar_radius as f32);
        if let Some((key, gain)) = sound::small(puff) {
            sounds.effect(key, at, gain);
        }
    }
    for flight in std::mem::take(&mut screen.flights) {
        *count += 1;
        let board = &screen.known.board;
        let [from, to] = [flight.from, flight.to].map(|place| spot(&land, board, place));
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
        blaster.shell_flight(from, to, high, flight.seconds);
    }
    for burst in std::mem::take(&mut screen.bursts) {
        *count += 1;
        let board = &screen.known.board;
        let at = spot(&land, board, burst.at);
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
            blaster.hit(boom, at);
            sounds.effect(sound::impact(boom), at, 0.9);
            let radius = info.data.weapon(burst.weapon).blast.filter(|_| burst.wide);
            if let Some(radius @ 1..) = radius {
                // Everything around is torn up as well, so the whole area shows.
                let middle = Tile::new(burst.at.0.round() as u8, burst.at.1.round() as u8);
                for tile in blast_tiles(board, radius, middle).filter(|it| *it != middle) {
                    let near = tile.distance(middle) == 1;
                    let at = spot(&land, board, (tile.x.into(), tile.y.into()));
                    blaster.hit(if near { Boom::Shell } else { Boom::Dirt }, at);
                }
            }
        }
        if let Some((class, team)) = &end {
            match class {
                Some(class) => blaster.kill(*class, at, team),
                None => blaster.collapse(at, team),
            }
            if *class == Some(MovementClass::Foot) {
                sounds.later("effect/kit", at, 0.6, 0.35);
            } else {
                sounds.effect(sound::impact(Boom::Mushroom), at, 1.);
                sounds.later("effect/wreck", at, 0.7, 0.7);
            }
        }
    }
}
