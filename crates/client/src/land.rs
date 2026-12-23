//! The modelled land. The list beside the models gives the variants of each terrain, and here chance
//! picks among them, turns them, strews loose things and shades the whole. Chance depends on the
//! place alone, so a map looks the same every time and on every computer.

use std::collections::BTreeMap;

use bevy::{
    gltf::{Gltf, GltfMesh},
    mesh::VertexAttributeValues,
    prelude::*,
};
use rules::data::Terrain;
use serde::Deserialize;

use crate::{
    scenery::{Paint, Shape, chance, soft},
    water,
};

const LIST: &str = include_str!("../../../assets/models/terrain.ron");
/// The sides of a piece in the order of its list, as quarter turns from +x toward +z.
const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Land as the list names it.
pub type Name = &'static str;
pub const WATER: Name = "Water";
pub const BRIDGE: Name = "Bridge";

pub fn name(terrain: Terrain) -> Name {
    match terrain {
        Terrain::Plains => "Plains",
        Terrain::Road => "Road",
        Terrain::Forest => "Forest",
        Terrain::Swamp => "Swamp",
        Terrain::Desert => "Desert",
        Terrain::Beach => "Beach",
        Terrain::Hill => "Hill",
        Terrain::Mountain => "Mountain",
        Terrain::Urban => "Urban",
        Terrain::Water => WATER,
    }
}

#[derive(Deserialize)]
struct List {
    /// Earlier ones grow over the edge of later ones.
    spread: Vec<String>,
    pieces: Vec<Piece>,
    props: Vec<Prop>,
    scatter: Vec<Scatter>,
}

#[derive(Deserialize)]
struct Piece {
    mesh: String,
    file: String,
    terrain: String,
    kind: String,
    /// Where a path leaves the tile.
    sides: [bool; 4],
    weight: f32,
    /// How many quarter turns it may take.
    turns: u32,
    /// Height of the ground in the middle, where a unit stands.
    #[serde(default)]
    stand: f32,
}

#[derive(Deserialize)]
struct Prop {
    mesh: String,
    file: String,
    scale: (f32, f32),
}

#[derive(Deserialize)]
struct Scatter {
    terrain: String,
    count: (u32, u32),
    props: Vec<(String, f32)>,
}

/// The color of the modelled roads.
const ASPHALT: Paint = [0.171, 0.191, 0.22];

/// The corners of one modelled piece.
pub struct Part {
    pub places: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub order: Vec<u32>,
}

#[derive(Resource)]
pub struct Land {
    list: List,
    files: BTreeMap<String, Handle<Gltf>>,
    /// Empty until every file is loaded.
    parts: BTreeMap<String, Part>,
    pub paint: Handle<StandardMaterial>,
}

fn list() -> List {
    ron::from_str(LIST).expect("the list of land is correct")
}

pub fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let list = list();
    let pieces = list.pieces.iter().map(|piece| &piece.file);
    let files = pieces.chain(list.props.iter().map(|prop| &prop.file));
    let files = files.map(|file| (file.clone(), server.load(file.clone())));
    commands.insert_resource(Land {
        files: files.collect(),
        list,
        parts: BTreeMap::new(),
        paint: materials.add(StandardMaterial {
            perceptual_roughness: 0.95,
            ..default()
        }),
    });
}

/// Copies the pieces out of their files once all are loaded.
pub fn gather(
    mut land: ResMut<Land>,
    models: Res<Assets<Gltf>>,
    groups: Res<Assets<GltfMesh>>,
    meshes: Res<Assets<Mesh>>,
) {
    if land.ready() {
        return;
    }
    let mut parts = BTreeMap::new();
    for file in land.files.values() {
        let Some(model) = models.get(file) else {
            return;
        };
        for (name, group) in &model.named_meshes {
            let mesh = groups.get(group);
            let mesh = mesh.and_then(|group| meshes.get(&group.primitives[0].mesh));
            let Some(mesh) = mesh else {
                return;
            };
            let part = part(mesh).expect("land has places, normals and colors");
            parts.insert(name.to_string(), part);
        }
    }
    land.parts = parts;
}

fn part(mesh: &Mesh) -> Option<Part> {
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let VertexAttributeValues::Float32x4(colors) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else {
        return None;
    };
    Some(Part {
        places: places.to_vec(),
        normals: normals.to_vec(),
        colors: colors.clone(),
        order: mesh.indices()?.iter().map(|it| it as u32).collect(),
    })
}

/// Picks one by weight, with a `chance` from 0 to 1.
fn pick<T>(all: &[(T, f32)], chance: f32) -> Option<&T> {
    let mut left = chance * all.iter().map(|(_, weight)| weight).sum::<f32>();
    let found = all.iter().find(|(_, weight)| {
        left -= weight;
        left < 0.
    });
    found.or(all.last()).map(|(it, _)| it)
}

impl List {
    fn of(&self, kind: &str, terrain: &str) -> Vec<(&Piece, f32)> {
        let pieces = self.pieces.iter();
        let pieces = pieces.filter(|it| it.kind == kind && it.terrain == terrain);
        pieces.map(|it| (it, it.weight)).collect()
    }

    /// Every piece with a turn that opens it to these sides.
    fn joined(&self, kind: &str, terrain: &str, sides: [bool; 4]) -> Vec<((&Piece, usize), f32)> {
        let fits = |piece: &Piece| {
            let fits = |turn: &usize| (0..4).all(|it| piece.sides[it] == sides[(it + turn) % 4]);
            (0..4).find(fits)
        };
        let pieces = self.of(kind, terrain).into_iter();
        pieces
            .filter_map(|(piece, weight)| Some(((piece, fits(piece)?), weight)))
            .collect()
    }
}

/// Water, also under a bridge or beyond the edge.
pub fn wet(land: Option<Name>) -> bool {
    land.is_none_or(|it| it == WATER || it == BRIDGE)
}

/// The share of a tile's height this far from its middle.
fn climb(away: f32) -> f32 {
    let down = ((away - 0.18) / 0.32).clamp(0., 1.);
    1. - down * down * (3. - 2. * down)
}

fn quarter(turns: usize) -> Quat {
    Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2 * turns as f32)
}

impl Land {
    pub fn ready(&self) -> bool {
        !self.parts.is_empty()
    }

    /// How high whoever stands or passes here is. The borders of all tiles are level, so on the way
    /// to the next tile it goes down and up again.
    pub fn height(&self, at: &dyn Fn(i32, i32) -> Option<Name>, x: f32, z: f32) -> f32 {
        let tile = (x.round() as i32, z.round() as i32);
        let Some(land) = at(tile.0, tile.1) else {
            return 0.;
        };
        let ground = self.list.of("ground", land);
        let piece = pick(&ground, chance(tile.0, tile.1, 61));
        let away = (x - tile.0 as f32).abs().max((z - tile.1 as f32).abs());
        piece.map_or(0., |piece| piece.stand * climb(away))
    }

    /// The surface of a tile that is not flat, as triangles, for marks that lie on it.
    pub fn slopes(&self, at: &dyn Fn(i32, i32) -> Option<Name>, (x, z): (i32, i32)) -> Vec<Vec3> {
        let Some(land) = at(x, z) else {
            return Vec::new();
        };
        let ground = self.list.of("ground", land);
        let piece = pick(&ground, chance(x, z, 61)).filter(|piece| piece.stand > 0.05);
        let Some(piece) = piece else {
            return Vec::new();
        };
        let turn = quarter((chance(x, z, 62) * piece.turns as f32) as usize);
        let part = &self.parts[&piece.mesh];
        let middle = Vec3::new(x as f32, 0., z as f32);
        let point = |index: &u32| turn * Vec3::from(part.places[*index as usize]) + middle;
        part.order.iter().map(point).collect()
    }

    /// Lays one tile. `at` tells the land around it, with nothing beyond the edge.
    pub fn tile(
        &self,
        shape: &mut Shape,
        (x, z): (i32, i32),
        around: &dyn Fn(i32, i32) -> Option<Name>,
    ) {
        let at = around;
        let Some(land) = at(x, z) else {
            return;
        };
        let list = &self.list;
        let middle = Vec3::new(x as f32, 0., z as f32);
        let near = SIDES.map(|(dx, dz)| at(x + dx, z + dz));
        // Soft patches of lighter and darker land that run on over the edges of tiles.
        let light = |at: Vec3| 0.86 + 0.28 * soft(at.x / 3., at.z / 3., 60, Some(16));
        let lay = |shape: &mut Shape, piece: &Piece, turn: usize| {
            let place = Transform::from_translation(middle).with_rotation(quarter(turn));
            shape.lay(&self.parts[&piece.mesh], place, light);
        };
        if wet(Some(land)) {
            // What lies under the surface becomes part of the bed.
            let shore = |at: Vec3, paint: Paint| {
                if at.y > water::LEVEL + 0.003 {
                    return (at, paint);
                }
                let shore = water::shore(around, at.x, at.z);
                let low = Vec3::new(at.x, water::bed(shore) - 0.004, at.z);
                (low, water::bed_paint(at.x, at.z, shore))
            };
            let lay_shore = |shape: &mut Shape, piece: &Piece, turn: usize| {
                let place = Transform::from_translation(middle + Vec3::Y * water::LEVEL);
                let place = place.with_rotation(quarter(turn));
                shape.lay_as(&self.parts[&piece.mesh], place, shore);
            };
            let found = list.joined("water", WATER, near.map(wet));
            let open = near.into_iter().all(wet);
            if let Some((piece, turn)) = pick(&found, chance(x, z, 61)).filter(|_| !open) {
                lay_shore(shape, piece, *turn);
            }
            for turn in 0..4 {
                let (one, two) = (SIDES[turn], SIDES[(turn + 1) % 4]);
                let tip = wet(near[turn])
                    && wet(near[(turn + 1) % 4])
                    && !wet(at(x + one.0 + two.0, z + one.1 + two.1));
                let points = list.of("point", WATER);
                if let Some(piece) = pick(&points, chance(x, z, 63)).filter(|_| tip) {
                    lay_shore(shape, piece, turn);
                }
            }
            water::floor(shape, (x, z), around);
            if land == BRIDGE {
                let joins = near.map(|it| matches!(it, Some("Road" | BRIDGE)));
                let along = usize::from(joins[1] || joins[3]);
                for kind in ["deck", "pier"] {
                    if let Some(piece) = pick(&list.of(kind, BRIDGE), chance(x, z, 64)) {
                        lay(shape, piece, along);
                    }
                }
                for side in (0..4).filter(|&side| !joins[side]) {
                    if let Some(piece) = pick(&list.of("rail", BRIDGE), 0.) {
                        lay(shape, piece, side);
                    }
                }
            }
            return;
        }
        // Whatever has no ground of its own, such as a road, lies on that of the land beside it.
        let rank = |land: Name| list.spread.iter().position(|it| it == land);
        let base = |land: Name| if rank(land).is_some() { land } else { "Plains" };
        let own = match rank(land) {
            Some(_) => land,
            None => {
                let count = |land| near.iter().filter(|it| **it == Some(land)).count();
                if count("Desert") > count("Plains") {
                    "Desert"
                } else {
                    "Plains"
                }
            }
        };
        if let Some(piece) = pick(&list.of("ground", own), chance(x, z, 61)) {
            lay(
                shape,
                piece,
                (chance(x, z, 62) * piece.turns as f32) as usize,
            );
        }
        for (side, next) in near.into_iter().enumerate() {
            let over = next.is_some_and(|next| !wet(Some(next)) && rank(own) < rank(base(next)));
            let fringes = list.of("fringe", own);
            if let Some(piece) = pick(&fringes, chance(x, z, 63 + side as u32)).filter(|_| over) {
                lay(shape, piece, side);
            }
        }
        // Roads go on beyond the edge.
        let sides = near.map(|it| it.is_none_or(|next| next == land || next == BRIDGE));
        let path = list.joined("path", land, sides);
        if let Some((piece, turn)) = pick(&path, chance(x, z, 67)) {
            lay(shape, piece, *turn);
        }
        // Where four tiles of road meet, their corners are paved too, so a wide road has no holes.
        let paved = |way: Vec3| {
            let (dx, dz) = (way.x.signum() as i32, way.z.signum() as i32);
            let all = [(dx, 0), (0, dz), (dx, dz)];
            land == "Road" && all.iter().all(|to| at(x + to.0, z + to.1) == Some(land))
        };
        for (dx, dz) in [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)] {
            let way = Vec3::new(dx, 0., dz);
            if paved(way) {
                let up = Vec3::Y * 0.0065;
                shape.patch(
                    middle + way * 0.2 + up,
                    middle + way * 0.5 + up,
                    ASPHALT,
                    light,
                );
            }
        }
        let Some(scatter) = list.scatter.iter().find(|it| it.terrain == land) else {
            return;
        };
        let (least, most) = scatter.count;
        let count = least + (chance(x, z, 68) * (most - least + 1) as f32) as u32;
        for index in 0..count {
            let roll = |salt: u32| chance(x, z, 100 + index * 10 + salt);
            let Some(name) = pick(&scatter.props, roll(0)) else {
                continue;
            };
            let Some(prop) = list.props.iter().find(|it| it.mesh == *name) else {
                continue;
            };
            // Along a path only its sides are free.
            let mut to = Vec3::new(roll(1) - 0.5, 0., roll(2) - 0.5) * 0.84;
            if !path.is_empty() {
                let corner = |value: f32| (0.34 + 0.1 * value.abs()).copysign(value);
                to = Vec3::new(corner(to.x), 0., corner(to.z));
            }
            if paved(to) {
                continue;
            }
            let place = Transform {
                translation: middle + to,
                rotation: Quat::from_rotation_y(roll(3) * std::f32::consts::TAU),
                scale: Vec3::splat(prop.scale.0.lerp(prop.scale.1, roll(4))),
            };
            let tint = 0.85 + 0.3 * roll(5);
            shape.lay(&self.parts[&prop.mesh], place, |_| tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roads_and_water_fit_wherever_they_lead() {
        let list = list();
        for sides in 0..16 {
            let sides = [0, 1, 2, 3].map(|side| sides >> side & 1 == 1);
            assert!(!list.joined("path", "Road", sides).is_empty(), "{sides:?}");
            assert!(!list.joined("water", WATER, sides).is_empty(), "{sides:?}");
        }
    }

    #[test]
    fn the_way_between_tiles_has_no_steps() {
        assert_eq!((climb(0.), climb(0.1), climb(0.5)), (1., 1., 0.));
        let way: Vec<f32> = (0..=50).map(|step| climb(step as f32 / 100.)).collect();
        assert!(
            way.windows(2)
                .all(|two| two[0] >= two[1] && two[0] - two[1] < 0.06)
        );
    }

    #[test]
    fn all_land_has_ground_and_all_strewn_things_exist() {
        let list = list();
        for terrain in Terrain::ALL.map(name) {
            let found =
                terrain == "Road" || terrain == WATER || !list.of("ground", terrain).is_empty();
            assert!(found, "{terrain}");
        }
        for (name, _) in list.scatter.iter().flat_map(|it| &it.props) {
            assert!(list.props.iter().any(|it| it.mesh == *name), "{name}");
        }
    }
}
