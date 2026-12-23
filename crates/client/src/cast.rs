//! The game's models, for the board and the title. The lists beside the models say how large they
//! are and which clips they have, so a new model needs no code.

use std::{collections::BTreeMap, f32::consts::PI, time::Duration};

use bevy::{
    animation::transition::AnimationTransitions,
    asset::RenderAssetUsages,
    camera::visibility::{NoFrustumCulling, RenderLayers},
    gltf::{Gltf, GltfMaterialName},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_hanabi::prelude::EffectSpawner;
use serde::Deserialize;

use crate::{scenery::chance, smoke::Smoke};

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
    engines: Vec<Entity>,
    /// The foam behind a ship.
    wake: Option<Entity>,
    /// What only an upgraded producer shows, and whether it shows now.
    tier: Option<Entity>,
    pub advanced: bool,
    raised: Option<bool>,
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
            engines: Vec::new(),
            wake: None,
            tier: None,
            advanced: false,
            raised: None,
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

pub fn setup(mut commands: Commands, server: Res<AssetServer>) {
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
                if name.as_str() == "Advanced" {
                    puppet.tier = Some(part);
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
    mut commands: Commands,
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
        if let Some(tier) = puppet.tier
            && puppet.raised != Some(puppet.advanced)
        {
            puppet.raised = Some(puppet.advanced);
            commands.entity(tier).insert(match puppet.advanced {
                true => Visibility::Inherited,
                false => Visibility::Hidden,
            });
        }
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

/// Engines smoke a little while they stand and more on the move. Only what is drawn smokes, so it
/// gives nothing away.
pub fn smoke(
    cast: Res<Cast>,
    smoke: Res<Smoke>,
    mut puppets: Query<(Entity, &mut Puppet, &GlobalTransform)>,
    mut engines: Query<&mut EffectSpawner>,
    mut commands: Commands,
) {
    for (root, mut puppet, body) in &mut puppets {
        let Some(role) = cast.roles.get(&puppet.id) else {
            continue;
        };
        let sails = role.sheet.domain == "sea" && puppet.layer != STUDIO;
        if sails && puppet.begun && puppet.dull.is_none() {
            let layer = puppet.layer;
            let wake = *puppet.wake.get_or_insert_with(|| {
                let stern = Transform::from_xyz(-2.6, 0.12, 0.);
                let wake = smoke.emitter(&smoke.wake);
                let layer = RenderLayers::layer(layer);
                commands.spawn((ChildOf(root), wake, stern, layer)).id()
            });
            if let Ok(mut spawner) = engines.get_mut(wake) {
                spawner.active = puppet.steady.starts_with("Move");
            }
        }
        let runs = role.sheet.track_length != 0. || !puppet.exhausts.is_empty();
        if !puppet.begun || puppet.dull.is_some() || puppet.layer == STUDIO || !runs {
            continue;
        }
        if puppet.engines.is_empty() {
            let mut outlets: Vec<_> = puppet.exhausts.iter().map(|&it| (it, default())).collect();
            // Until a model names its outlets, vehicles smoke at the back.
            if role.sheet.domain == "ground" && outlets.is_empty() {
                let back = Transform::from_xyz(-2.75, 0.85, 0.5);
                outlets.push((root, back.with_rotation(Quat::from_rotation_y(PI))));
            }
            for (outlet, place) in outlets {
                let engine = commands.spawn((
                    ChildOf(outlet),
                    smoke.engine(1.6 * body.scale().y),
                    place,
                    RenderLayers::layer(puppet.layer),
                ));
                puppet.engines.push(engine.id());
            }
        }
        let rate = if puppet.steady == "Move" { 9. } else { 4. };
        for &engine in &puppet.engines {
            if let Ok(mut spawner) = engines.get_mut(engine)
                && spawner.settings.count() != rate.into()
            {
                spawner.settings.set_count(rate.into());
            }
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
