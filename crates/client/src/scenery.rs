//! Land that nobody plays on: around the board, and the map that scrolls behind the menu. It is
//! made from numbers only, so it looks the same for the same map on every computer.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rules::{
    board::{Board, Tile},
    data::Terrain,
};

use crate::{
    land::{BRIDGE, Land, Name, Part, WATER},
    water::{self, sheet_order},
};

pub type Paint = [f32; 3];

pub const PLAINS: Paint = [0.20, 0.30, 0.10];
pub const DESERT: Paint = [0.62, 0.47, 0.26];
pub const BEACH: Paint = [0.70, 0.62, 0.40];
pub const ASPHALT: Paint = [0.17, 0.17, 0.18];
const LINE: Paint = [0.6, 0.55, 0.35];
const LEAVES: Paint = [0.07, 0.16, 0.06];
const BARK: Paint = [0.13, 0.08, 0.05];

pub fn ground(terrain: Terrain) -> Paint {
    match terrain {
        Terrain::Desert => DESERT,
        Terrain::Beach => BEACH,
        _ => PLAINS,
    }
}

/// A mesh with one color for each point.
#[derive(Default)]
pub struct Shape {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    order: Vec<u32>,
}

impl Shape {
    fn point(&mut self, at: Vec3, normal: Vec3, paint: Paint) -> u32 {
        self.places.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colors.push([paint[0], paint[1], paint[2], 1.]);
        self.places.len() as u32 - 1
    }

    /// Corners go around against the clock, seen from outside.
    pub fn face(&mut self, corners: &[Vec3], paint: Paint) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let normal = normal.normalize_or(Vec3::Y);
        let start = self.places.len() as u32;
        for &corner in corners {
            self.point(corner, normal, paint);
        }
        for next in 2..corners.len() as u32 {
            self.order.extend([start, start + next - 1, start + next]);
        }
    }

    /// A flat square between two corners, lighter and darker like the land around it.
    pub fn patch(&mut self, from: Vec3, to: Vec3, paint: Paint, light: impl Fn(Vec3) -> f32) {
        let (low, high) = (from.min(to), from.max(to));
        let corners = [
            (low.x, low.z),
            (low.x, high.z),
            (high.x, high.z),
            (high.x, low.z),
        ];
        let start = self.places.len() as u32;
        for (x, z) in corners {
            let at = Vec3::new(x, from.y, z);
            self.point(at, Vec3::Y, paint.map(|part| part * light(at)));
        }
        self.order
            .extend([0, 1, 2, 0, 2, 3].map(|corner| start + corner));
    }

    /// Flat on the ground, `half` its size in each direction from the middle.
    pub fn flat(&mut self, x: f32, z: f32, half: (f32, f32), height: f32, paint: Paint) {
        let corner = |dx: f32, dz: f32| Vec3::new(x + dx * half.0, height, z + dz * half.1);
        let corners = [
            corner(-1., -1.),
            corner(-1., 1.),
            corner(1., 1.),
            corner(1., -1.),
        ];
        self.face(&corners, paint);
    }

    /// A round body with two radii. Zero makes a point.
    pub fn round(&mut self, from: Vec3, to: Vec3, radii: (f32, f32), sides: usize, paint: Paint) {
        let along = (to - from).normalize_or(Vec3::Y);
        let across = along.any_orthonormal_vector();
        let other = along.cross(across);
        let ring = |middle: Vec3, radius: f32, side: usize| {
            let angle = side as f32 / sides as f32 * std::f32::consts::TAU;
            middle + (across * angle.cos() + other * angle.sin()) * radius
        };
        for side in 0..sides {
            let (a, b) = (ring(from, radii.0, side), ring(from, radii.0, side + 1));
            let (c, d) = (ring(to, radii.1, side + 1), ring(to, radii.1, side));
            if radii.1 == 0. {
                self.face(&[a, b, to], paint);
            } else if radii.0 == 0. {
                self.face(&[from, c, d], paint);
            } else {
                self.face(&[a, b, c, d], paint);
            }
        }
        let cap = |middle, radius| (0..sides).map(move |side| ring(middle, radius, side));
        if radii.0 > 0. {
            let corners: Vec<Vec3> = cap(from, radii.0).rev().collect();
            self.face(&corners, paint);
        }
        if radii.1 > 0. {
            let corners: Vec<Vec3> = cap(to, radii.1).collect();
            self.face(&corners, paint);
        }
    }

    fn tree(&mut self, at: Vec3, size: f32, shade: f32) {
        let green = LEAVES.map(|part| part * shade);
        let up = |height: f32| at + Vec3::Y * height * size;
        self.round(at, up(0.2), (0.05 * size, 0.04 * size), 5, BARK);
        self.round(up(0.15), up(0.62), (0.26 * size, 0.), 6, green);
        let lighter = green.map(|part| part * 1.25);
        self.round(up(0.42), up(0.9), (0.18 * size, 0.), 6, lighter);
    }

    /// Adds a modelled piece. `light` makes each point lighter or darker by where it ends up.
    pub fn lay(&mut self, part: &Part, place: Transform, light: impl Fn(Vec3) -> f32) {
        self.lay_as(part, place, |at, paint| {
            (at, paint.map(|it| it * light(at)))
        });
    }

    /// Adds a modelled piece, with a last word on where each point goes and its color.
    pub fn lay_as(
        &mut self,
        part: &Part,
        place: Transform,
        change: impl Fn(Vec3, Paint) -> (Vec3, Paint),
    ) {
        let start = self.places.len() as u32;
        let points = part.places.iter().zip(&part.normals).zip(&part.colors);
        for ((at, normal), color) in points {
            let at = place.transform_point(Vec3::from(*at));
            let (at, paint) = change(at, [color[0], color[1], color[2]]);
            self.point(at, place.rotation * Vec3::from(*normal), paint);
        }
        self.order.extend(part.order.iter().map(|it| start + it));
    }

    /// Adds a tile of `fine` by `fine` cells through these points.
    pub fn sheet(&mut self, fine: i32, point: impl Fn(i32, i32) -> (Vec3, Paint)) {
        let start = self.places.len() as u32;
        for z in 0..=fine {
            for x in 0..=fine {
                let (at, paint) = point(x, z);
                self.point(at, Vec3::Y, paint);
            }
        }
        self.order.extend(sheet_order(fine).map(|it| start + it));
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.order))
    }
}

/// An even spread of values from 0 to 1.
pub fn chance(x: i32, z: i32, salt: u32) -> f32 {
    let mut value = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (z as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    value = (value ^ (value >> 15)).wrapping_mul(0x2C1B_3C6D);
    value = (value ^ (value >> 12)).wrapping_mul(0x297A_2D39);
    ((value ^ (value >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// Soft hills and patches from 0 to 1. With a `round` it repeats after that many steps along x.
pub fn soft(x: f32, z: f32, salt: u32, round: Option<i32>) -> f32 {
    let (left, top) = (x.floor(), z.floor());
    let ease = |part: f32| part * part * (3. - 2. * part);
    let (across, down) = (ease(x - left), ease(z - top));
    let at = |dx: i32, dz: i32| {
        let x = left as i32 + dx;
        chance(
            round.map_or(x, |round| x.rem_euclid(round)),
            top as i32 + dz,
            salt,
        )
    };
    let upper = at(0, 0).lerp(at(1, 0), across);
    let lower = at(0, 1).lerp(at(1, 1), across);
    upper.lerp(lower, down)
}

fn step(from: f32, to: f32, value: f32) -> f32 {
    let part = ((value - from) / (to - from)).clamp(0., 1.);
    part * part * (3. - 2. * part)
}

pub fn mix(a: Paint, b: Paint, share: f32) -> Paint {
    [0, 1, 2].map(|part| a[part].lerp(b[part], share))
}

/// How far the land goes on, enough for the widest view from any corner.
fn reach(width: f32, height: f32) -> f32 {
    (width + height) * 1.2 * 1.35
}

struct Outskirts<'a> {
    board: &'a Board,
    size: Vec2,
    /// Middles of the roads that leave the board, and whether they run along x.
    roads: Vec<(Vec2, Vec2)>,
}

impl Outskirts<'_> {
    fn new(board: &Board) -> Outskirts<'_> {
        let (width, height) = (board.width(), board.height());
        let mut roads = Vec::new();
        for (tile, terrain) in board.tiles() {
            if terrain != Terrain::Road {
                continue;
            }
            let at = Vec2::new(tile.x.into(), tile.y.into());
            let mut leave = |leaves: bool, way: Vec2| {
                if leaves {
                    roads.push((at + way * 0.5, way));
                }
            };
            leave(tile.x == 0, Vec2::NEG_X);
            leave(tile.x + 1 == width, Vec2::X);
            leave(tile.y == 0, Vec2::NEG_Y);
            leave(tile.y + 1 == height, Vec2::Y);
        }
        Outskirts {
            board,
            size: Vec2::new(width.into(), height.into()),
            roads,
        }
    }

    /// How far outside the board a point is.
    fn away(&self, at: Vec2) -> f32 {
        let nearest = at.clamp(Vec2::splat(-0.5), self.size - 0.5);
        at.distance(nearest)
    }

    fn road_distance(&self, at: Vec2) -> f32 {
        let away = self.roads.iter().map(|&(start, way)| {
            let along = (at - start).dot(way).max(0.);
            at.distance(start + way * along)
        });
        away.fold(f32::INFINITY, f32::min)
    }

    /// Level with the board at its edge, with low hills farther out.
    fn height(&self, at: Vec2) -> f32 {
        let hills = soft(at.x / 6., at.y / 6., 1, None) * 1.1
            + soft(at.x / 19., at.y / 19., 2, None) * 2.6
            - 0.9;
        let rise = step(3., 18., self.away(at)) * step(0.5, 5., self.road_distance(at));
        hills.max(0.) * rise - 0.03
    }

    /// The land of the nearest tile goes on, then turns into fields. It is duller than the board,
    /// so nobody takes it for a place to go.
    fn paint(&self, at: Vec2) -> Paint {
        let near = at.round().clamp(Vec2::ZERO, self.size - 1.);
        let terrain = self.board.terrain(Tile::new(near.x as u8, near.y as u8));
        let near = ground(terrain.unwrap_or(Terrain::Plains));
        let patch = step(0.62, 0.74, soft(at.x / 9., at.y / 9., 3, None));
        let field = mix(PLAINS, DESERT, patch * 0.8);
        let uneven = 0.86 + 0.28 * soft(at.x / 2.3, at.y / 2.3, 4, None);
        let away = self.away(at) + soft(at.x / 3., at.y / 3., 5, None) * 4.;
        let paint = mix(near, field, step(2., 7., away)).map(|part| part * uneven);
        let gray = (paint[0] + paint[1] + paint[2]) / 3.;
        mix(paint, [gray * 0.95, gray, gray * 1.02], 0.3).map(|part| part * 0.3)
    }
}

/// Everything around the board out to beyond the widest view.
pub fn outskirts(board: &Board) -> Mesh {
    let land = Outskirts::new(board);
    let far = reach(land.size.x, land.size.y);
    // Fine near the board, coarse in the distance.
    let lines = |size: f32| {
        let mut out = Vec::new();
        let (mut at, mut wide) = (0., 1.);
        while at < far {
            at += wide;
            if at > 14. {
                wide *= 1.18;
            }
            out.push(at);
        }
        let before = out.iter().rev().map(|away| -0.5 - away);
        let inside = (0..=size as u32).map(|line| line as f32 - 0.5);
        let after = out.iter().map(|away| size - 0.5 + away);
        before.chain(inside).chain(after).collect::<Vec<f32>>()
    };
    let (columns, rows) = (lines(land.size.x), lines(land.size.y));
    let mut shape = Shape::default();
    for &z in &rows {
        for &x in &columns {
            let at = Vec2::new(x, z);
            let height = |dx: f32, dz: f32| land.height(at + Vec2::new(dx, dz));
            let slope = (
                height(-0.5, 0.) - height(0.5, 0.),
                height(0., -0.5) - height(0., 0.5),
            );
            let normal = Vec3::new(slope.0, 1., slope.1).normalize();
            shape.point(Vec3::new(x, height(0., 0.), z), normal, land.paint(at));
        }
    }
    let wide = columns.len() as u32;
    for row in 0..rows.len() as u32 - 1 {
        for column in 0..wide - 1 {
            let middle = Vec2::new(
                (columns[column as usize] + columns[column as usize + 1]) / 2.,
                (rows[row as usize] + rows[row as usize + 1]) / 2.,
            );
            if land.away(middle) == 0. {
                continue;
            }
            let corner = row * wide + column;
            let below = corner + wide;
            shape
                .order
                .extend([corner, below, below + 1, corner, below + 1, corner + 1]);
        }
    }
    for &(start, way) in &land.roads {
        let half = |along: f32, across: f32| {
            let size = way.abs() * along + way.perp().abs() * across;
            (size.x, size.y)
        };
        let middle = start + way * far / 2.;
        let dull = |paint: Paint| paint.map(|part| part * 0.34);
        shape.flat(
            middle.x,
            middle.y,
            half(far / 2., 0.27),
            -0.012,
            dull(ASPHALT),
        );
        for dash in 0..(far.min(60.) as u32) {
            let at = start + way * (dash as f32 + 0.5);
            shape.flat(at.x, at.y, half(0.2, 0.015), -0.008, dull(LINE));
        }
    }
    let wooded = far.min(34.) as i32;
    for z in -wooded..land.size.y as i32 + wooded {
        for x in -wooded..land.size.x as i32 + wooded {
            let push = Vec2::new(chance(x, z, 6), chance(x, z, 7)) * 0.8 - 0.4;
            let at = Vec2::new(x as f32, z as f32) + push;
            let wood = soft(at.x / 5., at.y / 5., 8, None);
            let dense = step(0.5, 0.75, wood) * 0.85 + 0.02;
            // Nothing stands so near that it could hide a tile.
            let room = land.away(at) > 2.2 && land.road_distance(at) > 0.9;
            if room && chance(x, z, 9) < dense {
                let size = 0.75 + 0.5 * chance(x, z, 10);
                let place = Vec3::new(at.x, land.height(at) - 0.02, at.y);
                shape.tree(place, size, 0.4);
            }
        }
    }
    shape.mesh()
}

/// Tiles after which the map behind the menu repeats.
pub const ROUND: i32 = 48;
/// The road the column drives along.
pub const ROAD: i32 = 2;
pub const DEEP: i32 = 30;

/// The middle of the river on the map behind the menu.
pub fn river(x: i32) -> i32 {
    let turn = x as f32 / ROUND as f32 * std::f32::consts::TAU;
    (-8. + 2.4 * turn.sin() + 1.2 * (turn * 2.).cos()).round() as i32
}

/// How far the water reaches to each side of the middle. In one place it is a lake.
pub fn width(x: i32) -> i32 {
    let away = (x.rem_euclid(ROUND) - LAKE) as f32 / 8.;
    1 + (4.4 * (1. - away * away).max(0.)).round() as i32
}

/// The middle of the lake.
pub const LAKE: i32 = 27;

/// The land on the map behind the menu. It shows every terrain there is.
pub fn look(x: i32, z: i32) -> Option<Name> {
    let near = |x: i32, z: i32, salt, size: f32| {
        let round = Some(ROUND / size as i32);
        soft(x as f32 / size, z as f32 / size, salt, round)
    };
    let x = x.rem_euclid(ROUND);
    // Tiles beyond the water, from 1.
    let bank = (z - river(x)).abs() - width(x);
    let lake = width(x) > 2;
    let road = z == ROAD || (x == 12 && z > ROAD) || (x == 37 && z < ROAD);
    // Open ground where the column drives and the lines fight.
    let open = bank <= 4 || (z - ROAD).abs() <= 1;
    let village = (x - 14).abs() <= 3 && (5..10).contains(&z);
    Some(match () {
        () if (x - LAKE - 2).abs() + (z - river(LAKE) + 1).abs() == 0 => "Beach",
        () if road && bank <= 0 => BRIDGE,
        () if bank <= 0 => WATER,
        () if road => "Road",
        () if lake && bank == 1 => "Beach",
        () if bank <= 2 && near(x, z, 27, 4.) > 0.62 => "Swamp",
        () if near(x, z, 20, 8.) > 0.62 => "Desert",
        () if open => "Plains",
        () if village && chance(x, z, 21) < 0.7 => "Urban",
        () if near(x, z, 24, 6.) > 0.52 => "Forest",
        () if near(x, z, 25, 6.) > 0.72 => "Mountain",
        () if near(x, z, 25, 6.) > 0.6 => "Hill",
        () => "Plains",
    })
}

/// One stretch of the map behind the menu, with the surface of its water. Copies fit together along
/// x.
pub fn stretch(land: &Land) -> (Mesh, Mesh) {
    let mut shape = Shape::default();
    for z in -DEEP..DEEP {
        for x in 0..ROUND {
            land.tile(&mut shape, (x, z), &look);
        }
    }
    let tiles = (-DEEP..DEEP).flat_map(|z| (0..ROUND).map(move |x| (x, z)));
    let surface = water::surface(tiles, &look).expect("there is a river");
    (shape.mesh(), surface)
}

/// Fire that leaves a barrel along +x, about 1 long.
pub fn muzzle_flash() -> Mesh {
    let mut shape = Shape::default();
    for (size, paint) in [(1., [1., 0.3, 0.02]), (0.66, [1., 0.85, 0.35])] {
        let mut spike = |way: Vec3, long: f32, wide: f32| {
            let root = way * 0.1 * long;
            shape.round(Vec3::ZERO, root, (0., wide * size), 5, paint);
            shape.round(root, way * long * size, (wide * size, 0.), 5, paint);
        };
        spike(Vec3::X, 1.1, 0.16);
        for index in 0..7 {
            let around = Quat::from_rotation_x(index as f32 * 0.9);
            let spread: f32 = if index % 2 == 0 { 0.65 } else { 1.15 };
            let way = around * Vec3::new(spread.cos(), spread.sin(), 0.);
            spike(way, if index % 2 == 0 { 0.8 } else { 0.55 }, 0.11);
        }
    }
    shape.mesh()
}

/// A round of ammunition of height 1, standing on its base.
pub fn cartridge() -> Mesh {
    let mut shape = Shape::default();
    let up = |height: f32| Vec3::Y * height;
    let (brass, copper) = ([0.72, 0.44, 0.12], [0.48, 0.17, 0.07]);
    shape.round(up(0.), up(0.05), (0.155, 0.155), 12, brass);
    shape.round(up(0.05), up(0.08), (0.125, 0.125), 12, brass);
    shape.round(up(0.08), up(0.55), (0.155, 0.145), 12, brass);
    shape.round(up(0.55), up(0.63), (0.145, 0.1), 12, brass);
    shape.round(up(0.63), up(0.82), (0.095, 0.075), 12, copper);
    shape.round(up(0.82), up(1.), (0.075, 0.), 12, copper);
    shape.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_meets_the_board_and_leaves_its_roads_flat() {
        let mut terrain = vec![Terrain::Plains; 12 * 12];
        terrain[5 * 12] = Terrain::Road;
        terrain[7] = Terrain::Road;
        let board = Board::new(12, terrain).unwrap();
        let land = Outskirts::new(&board);
        assert_eq!(land.roads.len(), 2);
        for step in 0..12 {
            let at = Vec2::new(step as f32, -0.5);
            assert_eq!(land.away(at), 0.);
            assert!(land.height(at) < 0. && land.height(at) > -0.05);
            let on_road = Vec2::new(-2. * step as f32 - 1., 5.);
            assert!(land.height(on_road) < -0.012);
        }
        // Coarse land between its points must not cover the road either.
        outskirts(&board);
        assert_eq!(
            soft(48.3 / 8., 0.4, 1, Some(6)),
            soft(0.3 / 8., 0.4, 1, Some(6))
        );
    }
}
