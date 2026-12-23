//! Pictures of units and buildings for the interface, taken once from the game's own models.

use std::collections::BTreeMap;

use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
    render::render_resource::TextureFormat,
};
use rules::{
    actor::Kind,
    board::Tile,
    command::Handle as Name,
    data::{Building, Data, MovementClass, Terrain, UnitId},
};
use view::message::{Color as Side, Match};

use crate::{
    bench::colors,
    board::{model_id, shade},
    cast::{Cast, Puppet, STUDIO, cloud},
    desk::{Desk, Screen},
    land::{self, Land},
    menu::Menu,
    scenery::Shape,
};

const SIZE: u32 = 160;
/// Frames between dressing a model and closing its studio, so that its paint has arrived.
const FRAMES: u32 = 12;

/// From the model to its camera.
const BACK: Vec3 = Vec3::new(0., 9., 18.);
/// Height of the horizon above the middle, as a share of the picture.
const HORIZON: f32 = 0.12;
/// Room around a model, as a share of its size.
const MARGIN: f32 = 1.12;

/// Tiles of land on every side of a model, enough to fill the picture.
const LAND: i32 = 4;
/// Pictures taken at the same time.
const STUDIOS: usize = 8;

/// Which model, in whose color and on which land.
type Subject = (String, Option<usize>, usize);

#[derive(Default, Resource)]
pub struct Portraits(BTreeMap<Subject, Shot>);

struct Shot {
    image: Handle<Image>,
    done: bool,
}

/// The land in a picture. Ships swim, also those still in their yard, and whoever flies over water
/// is as easy to know over grass.
fn stage(kind: Kind, land: Terrain, data: &Data) -> Terrain {
    let sea = matches!(kind, Kind::Unit(unit)
        if data.unit_values(unit).class == MovementClass::Sea);
    match land {
        Terrain::Beach => land,
        _ if sea => Terrain::Water,
        Terrain::Water => Terrain::Plains,
        _ => land,
    }
}

fn subject(kind: Kind, side: Option<Side>, land: Terrain, data: &Data) -> Subject {
    let land = stage(kind, land, data);
    let id = model_id(kind, data).to_owned();
    (id, side.map(|it| it as usize), land as usize)
}

impl Portraits {
    /// The picture on this land. While that one is taken, one on other land has to do.
    pub fn of(
        &self,
        kind: Kind,
        side: Option<Side>,
        land: Terrain,
        data: &Data,
    ) -> Option<Handle<Image>> {
        let (id, side, land) = subject(kind, side, land, data);
        let any = (id.clone(), side, 0)..=(id.clone(), side, usize::MAX);
        let exact = self.0.get(&(id, side, land)).filter(|shot| shot.done);
        let other = || {
            self.0
                .range(any)
                .map(|(_, shot)| shot)
                .find(|shot| shot.done)
        };
        exact.or_else(other).map(|shot| shot.image.clone())
    }
}

/// The land an actor stands on, as far as the player knows. Without a tile, such as in a factory,
/// it is plains.
pub fn land_under(screen: &Screen, actor: Name) -> Terrain {
    let known = &screen.known;
    let own = known.own.iter().find(|it| it.actor == actor);
    let other = || known.others.iter().find(|it| it.actor == actor);
    let tile = own.map(|it| it.tile).or_else(|| other().map(|it| it.tile));
    let tile = tile.or_else(|| {
        let at = screen.play.pieces.get(&actor)?.at;
        Some(Tile::new(at.0.round() as u8, at.1.round() as u8))
    });
    let land = tile.and_then(|tile| known.board.terrain(tile));
    land.unwrap_or(Terrain::Plains)
}

/// A model in front of its camera.
#[derive(Component)]
pub struct Studio {
    subject: Subject,
    place: usize,
    model: Entity,
    land: Entity,
    shadow: Entity,
    ready: u32,
}

pub fn setup(mut commands: Commands) {
    for (strength, from) in [
        (10_000., Vec3::new(1., 4., 5.)),
        (5_000., Vec3::new(-4., 3., -3.)),
    ] {
        commands.spawn((
            DirectionalLight {
                illuminance: strength,
                ..default()
            },
            Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y),
            RenderLayers::layer(STUDIO),
        ));
    }
}

/// Each studio is far from the others, so no camera sees two models.
fn studios_floor(place: usize) -> Vec3 {
    Vec3::new(place as f32 * 60., 0., 8000.)
}

/// Moves each camera so that its whole model is in the picture.
pub fn frame(
    mut studios: Query<(&Studio, &mut Transform, &mut Projection), With<Camera3d>>,
    mut shadows: Query<&mut Transform, Without<Camera3d>>,
    children: Query<&Children>,
    parts: Query<(
        &Mesh3d,
        &GlobalTransform,
        &InheritedVisibility,
        Option<&SkinnedMesh>,
    )>,
    places: Query<&GlobalTransform>,
    meshes: Res<Assets<Mesh>>,
    skins: Res<Assets<SkinnedMeshInverseBindposes>>,
) {
    for (studio, mut camera, mut projection) in &mut studios {
        let turn = camera.rotation;
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for part in children.iter_descendants(studio.model) {
            let Ok((mesh, at, seen, skin)) = parts.get(part) else {
                continue;
            };
            if !seen.get() {
                continue;
            }
            for point in points(meshes.get(&mesh.0), at, skin, &places, &skins) {
                // As the camera sees it: right, up and toward it.
                let point = turn.inverse() * point;
                (low, high) = (low.min(point), high.max(point));
            }
        }
        if !low.is_finite() {
            continue;
        }
        let size = high - low;
        let middle = (low + high) / 2.;
        if let Ok(mut shadow) = shadows.get_mut(studio.shadow) {
            shadow.scale = Vec3::splat(size.x * 1.05);
        }
        camera.translation = turn * (middle + Vec3::Z * BACK.length());
        if let Projection::Orthographic(lens) = &mut *projection {
            let viewport_height = size.x.max(size.y) * MARGIN;
            // The land ends at an even line above the middle, with the team's color as the sky.
            // Its points at one distance from the camera are all equally high in the picture.
            let (sine, cosine) = (BACK.normalize().y, BACK.normalize().z);
            let ground = turn.inverse() * studios_floor(studio.place);
            let line = middle.y + viewport_height * HORIZON;
            let away = (line - ground.y) * cosine / sine;
            let far = middle.z - (ground.z - away);
            lens.far = BACK.length() + far.max(size.z / 2. + 0.01);
            lens.scaling_mode = ScalingMode::FixedVertical { viewport_height };
        }
    }
}

/// Every point of a mesh as it is posed now.
fn points(
    mesh: Option<&Mesh>,
    at: &GlobalTransform,
    skin: Option<&SkinnedMesh>,
    places: &Query<&GlobalTransform>,
    skins: &Assets<SkinnedMeshInverseBindposes>,
) -> Vec<Vec3> {
    let found = mesh.and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3());
    let Some(rest) = found else {
        return Vec::new();
    };
    let rest = rest.iter().map(|point| Vec3::from(*point));
    let bones = mesh.zip(skin).and_then(|(mesh, skin)| {
        let binds = skins.get(&skin.inverse_bindposes)?;
        let bone =
            |(joint, bind): (&Entity, &Mat4)| Some(places.get(*joint).ok()?.to_matrix() * *bind);
        let bones: Option<Vec<Mat4>> = skin.joints.iter().zip(binds.iter()).map(bone).collect();
        let VertexAttributeValues::Uint16x4(joints) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)?
        else {
            return None;
        };
        let VertexAttributeValues::Float32x4(weights) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
        else {
            return None;
        };
        Some((bones?, joints, weights))
    });
    match bones {
        Some((bones, joints, weights)) => rest
            .zip(joints.iter().zip(weights))
            .map(|(point, (joints, weights))| {
                let pull = |(joint, weight): (&u16, &f32)| {
                    bones[usize::from(*joint)].transform_point3(point) * *weight
                };
                joints.iter().zip(weights).map(pull).sum()
            })
            .collect(),
        None => rest.map(|point| at.transform_point(point)).collect(),
    }
}

/// Everything the player on the screen knows about.
fn in_match(screen: &Screen, info: &Match) -> Vec<(Kind, Option<Side>, Terrain)> {
    let own = screen.known.own.iter();
    let own = own.map(|it| (it.actor, it.kind, Some(screen.known.you)));
    let others = screen.known.others.iter();
    let others = others.map(|it| (it.actor, it.kind, it.owner));
    let shown = screen.play.pieces.iter();
    let shown = shown.map(|(actor, it)| (*actor, it.kind, it.owner));
    let all = own.chain(others).chain(shown);
    let wanted = all.map(|(actor, kind, owner)| {
        let side = owner.map(|owner| info.players[owner.index()].color);
        (kind, side, land_under(screen, actor))
    });
    // Cards also show what can be ordered and built.
    let data = &info.data;
    let units = (0..data.units.len()).map(UnitId);
    let offered = Building::ALL.map(Kind::Building).into_iter();
    let offered = offered.chain(units.map(Kind::Unit));
    let mine = Some(info.players[screen.known.you.index()].color);
    let offered = offered.map(|kind| (kind, mine, Terrain::Plains));
    wanted.chain(offered).collect()
}

/// Takes a picture of everything the player on the screen knows about.
pub fn take(
    desk: Res<Desk>,
    menu: Res<Menu>,
    cast: Res<Cast>,
    land: Res<Land>,
    mut portraits: ResMut<Portraits>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut studios: Query<(Entity, &mut Studio)>,
    puppets: Query<&Puppet>,
    mut commands: Commands,
) {
    let mut free: Vec<usize> = (0..STUDIOS).collect();
    for (camera, mut studio) in &mut studios {
        free.retain(|place| *place != studio.place);
        if puppets.get(studio.model).is_ok_and(|model| model.dressed()) {
            studio.ready += 1;
        }
        if studio.ready > FRAMES {
            if let Some(shot) = portraits.0.get_mut(&studio.subject) {
                shot.done = true;
            }
            for part in [studio.model, studio.land, studio.shadow, camera] {
                commands.entity(part).despawn();
            }
        }
    }
    if !land.ready() {
        return;
    }
    let mut wanted: Vec<(Kind, Option<Side>, Terrain)> = Vec::new();
    let mut data = None;
    if let Some(bench) = menu.editor() {
        // The palette shows everything that can be placed.
        let units = bench.units().into_iter().map(Kind::Unit);
        let all = units.chain(Building::ALL.map(Kind::Building));
        let sides = colors().into_iter().take(bench.map().seats().into());
        for side in sides {
            wanted.extend(all.clone().map(|kind| (kind, Some(side), Terrain::Plains)));
        }
        let neutral = Building::ALL.into_iter().filter(|it| *it != Building::Hq);
        wanted.extend(neutral.map(|it| (Kind::Building(it), None, Terrain::Plains)));
        data = Some(bench.data());
    } else if let (Some(screen), Some(info)) = (&desk.screen, &desk.info) {
        wanted = in_match(screen, info);
        data = Some(&info.data);
    }
    let Some(data) = data else {
        return;
    };
    for (kind, side, terrain) in wanted {
        let terrain = stage(kind, terrain, data);
        let subject = subject(kind, side, terrain, data);
        if portraits.0.contains_key(&subject) {
            continue;
        }
        let Some(place) = free.pop() else {
            return;
        };
        let image = Image::new_target_texture(SIZE, SIZE, TextureFormat::Rgba8UnormSrgb, None);
        let image = images.add(image);
        let shot = Shot {
            image: image.clone(),
            done: false,
        };
        portraits.0.insert(subject.clone(), shot);
        let floor = studios_floor(place);
        let paint = materials.add(StandardMaterial {
            base_color: side.map_or(Color::srgb(0.65, 0.66, 0.67), shade),
            perceptual_roughness: 0.6,
            ..default()
        });
        let id = model_id(kind, data);
        let scale = cast.sheet(id).map_or(1., |sheet| sheet.scale);
        let stand = Transform::from_translation(floor).with_rotation(Quat::from_rotation_y(-0.6));
        let mut shape = Shape::default();
        // A road runs the way the unit looks.
        let around = |_: i32, z: i32| {
            let beside = terrain == Terrain::Road && z != 0;
            Some(land::name(if beside { Terrain::Plains } else { terrain }))
        };
        let top = Vec3::Y * land.height(&around, 0., 0.);
        let on_top = Transform::from_translation(floor + top).with_rotation(stand.rotation);
        let model = commands.spawn((
            Puppet::new(id, paint).on_layer(STUDIO),
            on_top.with_scale(Vec3::splat(scale)),
        ));
        let model = model.id();
        for x in -LAND..=LAND {
            for z in -LAND..=LAND {
                land.tile(&mut shape, (x, z), &around);
            }
        }
        let ground = commands.spawn((
            Mesh3d(meshes.add(shape.mesh())),
            MeshMaterial3d(land.paint.clone()),
            stand,
            RenderLayers::layer(STUDIO),
        ));
        let ground = ground.id();
        let dark = commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(1., 1.))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.04, 0.05, 0.02, 0.6),
                base_color_texture: Some(images.add(cloud())),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::from_translation(floor + top + Vec3::Y * 0.012),
            RenderLayers::layer(STUDIO),
        ));
        let shadow = dark.id();
        commands.spawn((
            Studio {
                subject,
                place,
                model,
                land: ground,
                shadow,
                ready: 0,
            },
            Camera3d::default(),
            Camera {
                order: -1 - place as isize,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::from(image),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: 1.,
                },
                ..OrthographicProjection::default_3d()
            }),
            AmbientLight {
                brightness: 420.,
                ..default()
            },
            Transform::from_translation(floor + BACK).looking_at(floor, Vec3::Y),
            RenderLayers::layer(STUDIO),
        ));
    }
}
