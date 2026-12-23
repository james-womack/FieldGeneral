//! Water: its bed, which falls away from the shore, and the moving surface above it.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::{
    land::Name,
    land::wet,
    menu::Menu,
    scenery::{Paint, Shape, mix, soft},
    settings::Settings,
};

pub type WaterPaint = ExtendedMaterial<StandardMaterial, Waves>;

/// Height of the surface when it is still. The models of the shore are made for it.
pub const LEVEL: f32 = -0.07;
/// Width of the shore inside a tile of water.
const SHORE: f32 = 0.08;
/// Tiles from the shore beyond which it gets no deeper.
const FAR: i32 = 4;
/// Steps a tile.
const FINE: i32 = 6;

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
pub struct Waves {
    /// Only the first is used, for the time.
    #[uniform(100)]
    sea: Vec4,
}

impl MaterialExtension for Waves {
    fn vertex_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
pub struct Water(pub Handle<WaterPaint>);

pub fn setup(mut commands: Commands, mut paints: ResMut<Assets<WaterPaint>>) {
    commands.insert_resource(Water(paints.add(ExtendedMaterial {
        base: StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            // Marks on the board lie above it.
            depth_bias: -10.,
            ..default()
        },
        extension: Waves { sea: Vec4::ZERO },
    })));
}

/// Lets the water move, unless it lies behind a menu that has to stand still.
pub fn flow(
    time: Res<Time>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    water: Res<Water>,
    mut paints: ResMut<Assets<WaterPaint>>,
) {
    if menu.covers() && !settings.moving_menu {
        return;
    }
    if let Some(mut paint) = paints.get_mut(&water.0) {
        paint.extension.sea.x += time.delta_secs().min(0.1);
    }
}

type Around<'a> = &'a dyn Fn(i32, i32) -> Option<Name>;

/// Tiles from a point on the water to the nearest shore.
pub fn shore(at: &dyn Fn(i32, i32) -> Option<Name>, x: f32, z: f32) -> f32 {
    let (left, top) = (x.round() as i32, z.round() as i32);
    let mut least = FAR as f32;
    for tile_z in top - FAR..=top + FAR {
        for tile_x in left - FAR..=left + FAR {
            if wet(at(tile_x, tile_z)) {
                continue;
            }
            let aside = ((x - tile_x as f32).abs() - 0.5).max(0.);
            let ahead = ((z - tile_z as f32).abs() - 0.5).max(0.);
            least = least.min(aside.hypot(ahead));
        }
    }
    (least - SHORE).max(0.)
}

/// Height of the bed this far from the shore.
pub fn bed(shore: f32) -> f32 {
    LEVEL - 0.012 - 0.62 * (1. - (-0.75 * shore).exp())
}

/// Sand that turns to weed and mud.
pub fn bed_paint(x: f32, z: f32, shore: f32) -> Paint {
    let sand = mix([0.62, 0.52, 0.32], [0.17, 0.24, 0.2], (shore / 1.6).min(1.));
    let weed = (soft(x * 2., z * 2., 71, Some(96)) - 0.55).max(0.) * 2. * (shore * 2.).min(1.);
    mix(sand, [0.05, 0.12, 0.07], weed)
}

/// Adds the bed of one tile.
pub fn floor(shape: &mut Shape, (x, z): (i32, i32), at: Around) {
    let point = |dx: i32, dz: i32| {
        let x = x as f32 - 0.5 + dx as f32 / FINE as f32;
        let z = z as f32 - 0.5 + dz as f32 / FINE as f32;
        let shore = shore(at, x, z);
        (Vec3::new(x, bed(shore), z), bed_paint(x, z, shore))
    };
    shape.sheet(FINE, point);
}

/// The surface of all water among these tiles, if there is any.
pub fn surface(
    tiles: impl Iterator<Item = (i32, i32)>,
    at: &dyn Fn(i32, i32) -> Option<Name>,
) -> Option<Mesh> {
    let (mut places, mut shores, mut order) = (Vec::new(), Vec::new(), Vec::new());
    for (x, z) in tiles.filter(|&(x, z)| at(x, z).is_some() && wet(at(x, z))) {
        let start = places.len() as u32;
        for dz in 0..=FINE {
            for dx in 0..=FINE {
                let x = x as f32 - 0.5 + dx as f32 / FINE as f32;
                let z = z as f32 - 0.5 + dz as f32 / FINE as f32;
                places.push([x, LEVEL, z]);
                shores.push([shore(at, x, z), 0.]);
            }
        }
        order.extend(sheet_order(FINE).map(|point| start + point));
    }
    if places.is_empty() {
        return None;
    }
    let normals = vec![[0., 1., 0.]; places.len()];
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shores)
    .with_inserted_indices(Indices::U32(order));
    Some(mesh)
}

/// The corners of a square of `fine` by `fine` cells, whose points run along x first.
pub fn sheet_order(fine: i32) -> impl Iterator<Item = u32> {
    let row = fine as u32 + 1;
    (0..fine as u32).flat_map(move |z| {
        (0..fine as u32).flat_map(move |x| {
            let here = z * row + x;
            [
                here,
                here + row,
                here + row + 1,
                here,
                here + row + 1,
                here + 1,
            ]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::WATER;

    #[test]
    fn water_gets_deeper_away_from_the_shore() {
        // Land west of x = 0, open water to the east.
        let at = |x: i32, _: i32| Some(if x < 0 { "Plains" } else { WATER });
        let shores: Vec<f32> = (0..8).map(|x| shore(&at, x as f32, 0.)).collect();
        assert!(shores.is_sorted());
        assert!(shores[0] < 0.5 && shores[7] > 3.);
        assert!(bed(shores[7]) < bed(shores[0]) && bed(0.) < LEVEL);
    }

    #[test]
    fn dry_land_has_no_surface() {
        let tiles = (0..4).map(|x| (x, 0));
        assert!(surface(tiles, &|_, _| Some("Swamp")).is_none());
    }
}
