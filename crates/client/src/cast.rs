//! The game's models, for the board and the title. The lists beside the models say how large they
//! are and which clips they have, so a new model needs no code.

use std::collections::BTreeMap;

use bevy::{
    animation::transition::AnimationTransitions,
    asset::RenderAssetUsages,
    camera::visibility::{NoFrustumCulling, RenderLayers},
    gltf::{Gltf, GltfMaterialName},
    light::NotShadowCaster,
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use serde::Deserialize;
use std::time::Duration;

use crate::scenery::chance;

const LISTS: [&str; 2] = [
    include_str!("../../../assets/models/units.ron"),
    include_str!("../../../assets/models/buildings.ron"),
];
/// The layer where portraits are taken. Nothing smokes there.
pub const STUDIO: usize = 2;
/// Seconds to go over from one clip into another.
const BLEND: f32 = 0.15;

/// What the lists say about a model. Fields the client has no use for yet are skipped.
#[derive(Clone, Debug, Deserialize)]
pub struct Sheet {
    pub id: String,
    file: String,
    pub scale: f32,
    pub domain: String,
    clips: Vec<Clip>,
    weapons: Vec<Weapon>,
    track_length: f32,
    /// Empty nodes where smoke leaves the engine, along their +x.
    #[serde(default)]
    exhausts: Vec<String>,
    /// Buildings only: where a unit stands on them, and its size there.
    #[serde(default)]
    pub stand: (f32, f32, f32),
    #[serde(default)]
    pub stand_scale: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct Clip {
    name: String,
    loops: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct Weapon {
    shots: Vec<f32>,
    muzzles: Vec<String>,
    turrets: Vec<String>,
}

struct Role {
    sheet: Sheet,
    scene: Handle<WorldAsset>,
    model: Handle<Gltf>,
    graph: Option<Handle<AnimationGraph>>,
}

#[derive(Resource)]
pub struct Cast {
    roles: BTreeMap<String, Role>,
    puff: Handle<Mesh>,
    smoke: Handle<StandardMaterial>,
}

/// One model in the world. Whoever owns it says what it does, and it finds its own parts.
#[derive(Component)]
#[require(Transform, Visibility)]
pub struct Puppet {
    pub id: String,
    paint: Handle<StandardMaterial>,
    /// Paints all but the team's parts, for what is only remembered.
    dull: Option<Handle<StandardMaterial>>,
    layer: usize,
    /// The clip it plays whenever nothing else happens.
    pub steady: &'static str,
    /// A clip to play once, now.
    pub once: Option<&'static str>,
    /// Tiles driven, for tracks.
    pub driven: f32,
    playing: &'static str,
    begun: bool,
    player: Option<Entity>,
    pub muzzle: Option<Entity>,
    pub turret: Option<Entity>,
    tracks: Vec<Handle<StandardMaterial>>,
    exhausts: Vec<Entity>,
    next_puff: f32,
}

impl Puppet {
    pub fn new(id: &str, paint: Handle<StandardMaterial>) -> Self {
        Self {
            id: id.to_owned(),
            paint,
            dull: None,
            layer: 0,
            steady: "Idle",
            once: None,
            driven: 0.,
            playing: "",
            begun: false,
            player: None,
            muzzle: None,
            turret: None,
            tracks: Vec::new(),
            exhausts: Vec::new(),
            next_puff: 0.,
        }
    }

    pub fn faded(mut self, paint: Handle<StandardMaterial>) -> Self {
        self.dull = Some(paint);
        self
    }

    pub fn on_layer(mut self, layer: usize) -> Self {
        self.layer = layer;
        self
    }

    /// Whether it is loaded and painted.
    pub fn dressed(&self) -> bool {
        self.begun
    }

    pub fn doing(mut self, steady: &'static str) -> Self {
        self.steady = steady;
        self
    }
}

impl Cast {
    pub fn sheet(&self, id: &str) -> Option<&Sheet> {
        self.roles.get(id).map(|role| &role.sheet)
    }

    /// Seconds after the start of the first weapon's clip at which it fires.
    pub fn shots(&self, id: &str) -> &[f32] {
        let sheet = self.sheet(id);
        let weapon = sheet.and_then(|sheet| sheet.weapons.first());
        weapon.map_or(&[], |weapon| &weapon.shots)
    }
}

/// A white spot that fades out toward its rim.
pub fn cloud() -> Image {
    const WIDE: u32 = 32;
    let middle = (WIDE as f32 - 1.) / 2.;
    let pixels = (0..WIDE * WIDE).flat_map(|index| {
        let (x, y) = ((index % WIDE) as f32, (index / WIDE) as f32);
        let away = (x - middle).hypot(y - middle) / middle;
        let thick = (1. - away * away).max(0.).powf(1.5);
        [255, 255, 255, (thick * 255.) as u8]
    });
    Image::new(
        Extent3d {
            width: WIDE,
            height: WIDE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn sheets() -> impl Iterator<Item = Sheet> {
    LISTS.iter().flat_map(|list| {
        ron::from_str::<Vec<Sheet>>(list).expect("the lists of models are correct")
    })
}

pub fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let roles = sheets().map(|sheet| {
        let role = Role {
            scene: server.load(GltfAssetLabel::Scene(0).from_asset(sheet.file.clone())),
            model: server.load(sheet.file.clone()),
            graph: None,
            sheet,
        };
        (role.sheet.id.clone(), role)
    });
    commands.insert_resource(Cast {
        roles: roles.collect(),
        puff: meshes.add(Rectangle::new(1., 1.)),
        smoke: materials.add(StandardMaterial {
            base_color: Color::srgba(0.7, 0.69, 0.67, 0.5),
            base_color_texture: Some(images.add(cloud())),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    });
}

/// Loads the models of new puppets and, once they are there, paints them and finds their parts.
pub fn dress(
    mut cast: ResMut<Cast>,
    models: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut puppets: Query<(Entity, &mut Puppet, Has<WorldAssetRoot>)>,
    children: Query<&Children>,
    names: Query<&Name>,
    paints: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    players: Query<(), With<AnimationPlayer>>,
    mut commands: Commands,
) {
    for role in cast.roles.values_mut().filter(|role| role.graph.is_none()) {
        let Some(model) = models.get(&role.model) else {
            continue;
        };
        // Node 0 is the root, and the clips follow in the order of the list.
        let clips = role.sheet.clips.iter().map(|clip| {
            let found = model.named_animations.get(clip.name.as_str());
            found.cloned().unwrap_or_default()
        });
        role.graph = Some(graphs.add(AnimationGraph::from_clips(clips).0));
    }
    for (root, mut puppet, loading) in &mut puppets {
        if puppet.begun {
            continue;
        }
        let Some(role) = cast.roles.get(&puppet.id) else {
            continue;
        };
        if !loading {
            let scene = WorldAssetRoot(role.scene.clone());
            commands.entity(root).insert(scene);
            continue;
        }
        let Some(graph) = role.graph.clone() else {
            continue;
        };
        let parts: Vec<Entity> = children.iter_descendants(root).collect();
        let Some(&player) = parts.iter().find(|&&part| players.contains(part)) else {
            continue;
        };
        puppet.begun = true;
        puppet.player = Some(player);
        commands
            .entity(player)
            .insert((AnimationGraphHandle(graph), AnimationTransitions::new()));
        let weapon = role.sheet.weapons.first();
        let first = |list: fn(&Weapon) -> &Vec<String>| weapon.and_then(|it| list(it).first());
        let (muzzle, turret) = (first(|it| &it.muzzles), first(|it| &it.turrets));
        for part in parts {
            // Clips move parts past the bounds Bevy worked out.
            commands.entity(part).insert(NoFrustumCulling);
            if puppet.layer != 0 {
                let layer = RenderLayers::layer(puppet.layer);
                commands.entity(part).insert(layer);
            }
            if let Ok(name) = names.get(part) {
                let is = |wanted: Option<&String>| wanted.is_some_and(|it| it == name.as_str());
                if is(muzzle) {
                    puppet.muzzle = Some(part);
                }
                if is(turret) {
                    puppet.turret = Some(part);
                }
                if role.sheet.exhausts.iter().any(|it| it == name.as_str()) {
                    puppet.exhausts.push(part);
                }
            }
            let Ok((name, paint)) = paints.get(part) else {
                continue;
            };
            let own = if name.0 == "Team" {
                puppet.paint.clone()
            } else if let Some(dull) = &puppet.dull {
                dull.clone()
            } else if name.0.starts_with("Track") {
                let own = materials.get(&paint.0).cloned().unwrap_or_default();
                let own = materials.add(own);
                puppet.tracks.push(own.clone());
                own
            } else {
                continue;
            };
            commands.entity(part).insert(MeshMaterial3d(own));
        }
    }
}

/// Plays the clips and turns the tracks.
pub fn perform(
    cast: Res<Cast>,
    mut puppets: Query<(Entity, &mut Puppet)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let blend = Duration::from_secs_f32(BLEND);
    for (root, mut puppet) in &mut puppets {
        let Some((mut player, mut change)) = puppet.player.and_then(|it| players.get_mut(it).ok())
        else {
            continue;
        };
        let Some(role) = cast.roles.get(&puppet.id) else {
            continue;
        };
        let clips = &role.sheet.clips;
        let find = |name: &str| clips.iter().position(|clip| clip.name == name);
        let node = |index: usize| AnimationNodeIndex::new(index + 1);
        let odd = root.index_u32();
        if let Some(name) = puppet.once.take()
            && let Some(index) = find(name)
        {
            // Also when it is playing already, so a second shot kicks again.
            if change.get_main_animation() == Some(node(index)) {
                player.start(node(index));
            } else {
                player.stop(node(index));
                change.play(&mut player, node(index), Duration::ZERO);
            }
            puppet.playing = name;
        }
        let busy = find(puppet.playing).is_some_and(|index| {
            let active = player.animation(node(index));
            !clips[index].loops && active.is_some_and(|clip| !clip.is_finished())
        });
        if !busy && puppet.playing != puppet.steady {
            // Half of them stand another way, and all are out of step.
            let other = (puppet.steady == "Idle" && odd % 2 == 1).then(|| find("Idle2"));
            if let Some(index) = other.flatten().or_else(|| find(puppet.steady)) {
                let started = change.play(&mut player, node(index), blend).repeat();
                started.seek_to(chance(odd as i32, 0, 90));
                started.set_speed(0.92 + 0.16 * chance(odd as i32, 0, 91));
            }
            puppet.playing = puppet.steady;
        }
        for track in &puppet.tracks {
            let along = (puppet.driven / role.sheet.scale / role.sheet.track_length).fract();
            let wanted = Affine2::from_translation(Vec2::Y * along);
            if materials
                .get(track)
                .is_some_and(|it| it.uv_transform != wanted)
                && let Some(mut track) = materials.get_mut(track)
            {
                track.uv_transform = wanted;
            }
        }
    }
}

/// A cloud from an engine.
#[derive(Component)]
pub struct Puff {
    layer: usize,
    age: f32,
    way: Vec3,
    size: f32,
}

const PUFF: f32 = 1.1;

/// Engines smoke a little while they stand and more on the move. Only what is drawn smokes, so it
/// gives nothing away.
pub fn smoke(
    time: Res<Time>,
    cast: Res<Cast>,
    mut puppets: Query<(Entity, &mut Puppet, &GlobalTransform, &InheritedVisibility)>,
    places: Query<&GlobalTransform>,
    cameras: Query<(&GlobalTransform, Option<&RenderLayers>), With<Camera3d>>,
    mut puffs: Query<(Entity, &mut Puff, &mut Transform)>,
    mut commands: Commands,
) {
    for (entity, mut puff, mut place) in &mut puffs {
        puff.age += time.delta_secs();
        let part = puff.age / PUFF;
        if part >= 1. {
            commands.entity(entity).despawn();
            continue;
        }
        let sees = |layers: Option<&RenderLayers>| match layers {
            Some(layers) => layers.intersects(&RenderLayers::layer(puff.layer)),
            None => puff.layer == 0,
        };
        // Flat, so it always faces whoever looks.
        if let Some((camera, _)) = cameras.iter().find(|(_, layers)| sees(*layers)) {
            place.rotation = camera.rotation();
        }
        let rise = Vec3::Y * puff.size * 1.4 * part;
        place.translation += (puff.way * (1. - part) + rise) * time.delta_secs();
        // Grows quickly, then thins out.
        let size = (part * 3.).min(1.) * (1. - part).sqrt() * (0.5 + part);
        place.scale = Vec3::splat(puff.size * size);
    }
    for (root, mut puppet, body, seen) in &mut puppets {
        let Some(role) = cast.roles.get(&puppet.id) else {
            continue;
        };
        let runs = role.sheet.track_length != 0. || !puppet.exhausts.is_empty();
        if !puppet.begun || puppet.dull.is_some() || puppet.layer == STUDIO || !runs || !seen.get()
        {
            continue;
        }
        puppet.next_puff -= time.delta_secs();
        if puppet.next_puff > 0. {
            continue;
        }
        let moving = puppet.steady == "Move";
        let odd = (time.elapsed_secs() * 60.) as i32;
        let wait = if moving { 0.13 } else { 0.3 };
        puppet.next_puff = wait * (0.7 + 0.6 * chance(root.index_u32() as i32, odd, 92));
        let unit = body.scale().y;
        // Until a model names its outlets, vehicles smoke at the back.
        let back = role.sheet.domain == "ground" && puppet.exhausts.is_empty();
        let back = back.then(|| {
            let turn = body.rotation();
            let at = body.transform_point(Vec3::new(-2.75, 0.85, 0.5));
            (at, turn * Vec3::NEG_X)
        });
        let named = puppet.exhausts.iter().filter_map(|&outlet| {
            let place = places.get(outlet).ok()?;
            Some((place.translation(), place.rotation() * Vec3::X))
        });
        for (at, way) in named.chain(back) {
            commands.spawn((
                Puff {
                    layer: puppet.layer,
                    age: 0.,
                    way: way * unit * if moving { 2.6 } else { 1.7 },
                    size: unit * if moving { 2.1 } else { 1.5 },
                },
                Mesh3d(cast.puff.clone()),
                MeshMaterial3d(cast.smoke.clone()),
                NotShadowCaster,
                Transform::from_translation(at).with_scale(Vec3::ZERO),
                RenderLayers::layer(puppet.layer),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_in_the_lists_can_stand_move_and_fire() {
        for sheet in sheets() {
            let has = |name: &str| sheet.clips.iter().any(|clip| clip.name == name);
            assert!(has("Idle"), "{} cannot stand", sheet.id);
            assert!(sheet.domain == "building" || has("Move"), "{}", sheet.id);
            assert!(sheet.weapons.is_empty() || has("Fire"), "{}", sheet.id);
            let file = format!("{}/../../assets/{}", env!("CARGO_MANIFEST_DIR"), sheet.file);
            assert!(std::path::Path::new(&file).is_file(), "{file}");
        }
    }
}
