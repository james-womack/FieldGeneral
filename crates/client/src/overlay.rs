//! One texture over the ground for everything that marks tiles (13.43). Every mark has a pattern
//! as well as a color (12.41).

use std::collections::BTreeSet;

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::PrimitiveTopology,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use rules::{
    actor::Kind,
    board::{Board, Tile},
    combat::{blast_tiles, sonar_tiles},
    command::GroupOrder,
};
use view::{
    orders::{bombards, moves},
    preview::{targets, visible_tiles},
};

use crate::{
    bench::Bench,
    board::around,
    desk::{Desk, Screen},
    hand::{Aim, Deed, Preview},
    land::Land,
    menu::Menu,
};

/// Points along one side of a tile.
const SIDE: usize = 32;

/// What is marked. The texture is painted again only when this changes.
#[derive(Clone, Default, PartialEq)]
pub struct Marks {
    width: usize,
    height: usize,
    unseen: BTreeSet<Tile>,
    reach: BTreeSet<Tile>,
    route: Vec<Tile>,
    waypoints: Vec<Tile>,
    selected: Option<Tile>,
    pointed: Option<Tile>,
    targets: BTreeSet<Tile>,
    /// What the pointed blast would cover, and all tiles where the weapon can aim.
    blast: BTreeSet<Tile>,
    range: BTreeSet<Tile>,
    held: Option<Tile>,
    /// Where something happened that was not played.
    results: BTreeSet<Tile>,
    /// What the tool in the editor would touch, and tiles with an error.
    aim: BTreeSet<Tile>,
    wrong: BTreeSet<Tile>,
}

/// Tiles along one side of a sheet. Only sheets whose marks change are painted again.
const PART: u8 = 16;

/// The marks over one part of the board, by its corner.
#[derive(Component)]
pub struct Sheet(Tile);

impl Marks {
    fn part(&self, corner: Tile) -> Self {
        let here = |tile: &Tile| {
            let inside = |at: u8, from: u8| (from..from.saturating_add(PART)).contains(&at);
            inside(tile.x, corner.x) && inside(tile.y, corner.y)
        };
        let some = |all: &BTreeSet<Tile>| all.iter().copied().filter(here).collect();
        let one = |tile: Option<Tile>| tile.filter(here);
        let crosses = self.route.iter().any(here);
        Self {
            width: self.width,
            height: self.height,
            unseen: some(&self.unseen),
            reach: some(&self.reach),
            route: if crosses {
                self.route.clone()
            } else {
                Vec::new()
            },
            waypoints: self.waypoints.iter().copied().filter(here).collect(),
            selected: one(self.selected),
            pointed: one(self.pointed),
            targets: some(&self.targets),
            blast: some(&self.blast),
            // Its outline depends on the neighbors in other parts.
            range: if self.range.iter().any(here) {
                self.range.clone()
            } else {
                BTreeSet::new()
            },
            held: one(self.held),
            results: some(&self.results),
            aim: some(&self.aim),
            wrong: some(&self.wrong),
        }
    }
}

fn bench_marks(bench: &Bench) -> Marks {
    let wrong = bench.problems.iter().filter(|problem| problem.is_error());
    Marks {
        width: bench.board.width().into(),
        height: bench.board.height().into(),
        pointed: bench.pointed,
        selected: bench.selected,
        aim: bench.aim().into_iter().collect(),
        wrong: wrong.filter_map(|problem| problem.tile).collect(),
        ..Marks::default()
    }
}

fn marks(screen: &Screen, data: &rules::data::Data) -> Marks {
    let view = &screen.known;
    let hand = &screen.hand;
    let seen = visible_tiles(data, view);
    let all = view.board.tiles().map(|(tile, _)| tile);
    let place = |actor| {
        let mut others = view.others.iter();
        others.find(|it| it.actor == actor).map(|it| it.tile)
    };
    let mut marks = Marks {
        width: view.board.width().into(),
        height: view.board.height().into(),
        unseen: all.filter(|tile| !seen.contains(tile)).collect(),
        pointed: hand.pointed,
        waypoints: hand.waypoints.clone(),
        held: hand.held.and_then(|aim| match aim {
            Aim::At(target, _) => place(target),
            Aim::Ground(tile, _) | Aim::Off(tile, _) | Aim::Land(tile) => Some(tile),
        }),
        results: screen
            .marks
            .iter()
            .map(|((x, y), _)| Tile::new(x.round() as u8, y.round() as u8))
            .collect(),
        ..Marks::default()
    };
    // The other one that a deed waiting for its second press is about.
    if let (Some(deed), Some(actor)) = (hand.asked, hand.selected) {
        marks.aim.extend(deed.place(view, actor));
        if let (Deed::Scan, Some(own)) = (deed, hand.own(view)) {
            let radius = data.match_values.radar_radius;
            match own.kind.is_unit() {
                true => marks.aim.extend(sonar_tiles(data, &view.board, own.tile)),
                false => marks.aim.extend(blast_tiles(&view.board, radius, own.tile)),
            }
        }
    }
    let own = hand.own(view).map(|own| own.tile);
    marks.selected = own.or_else(|| hand.selected.and_then(place));
    if !screen.ready() {
        return marks;
    }
    let mut hits = Vec::new();
    if let Some(own) = hand.able(view) {
        let tiles = moves(data, view, own).into_iter();
        marks.reach = tiles.map(|(tile, _)| tile).collect();
        hits = targets(data, view, own);
        let aims = bombards(data, view, own).into_iter();
        marks.range = aims
            .filter_map(|order| match order {
                GroupOrder::Bombard { at, .. } => Some(at),
                _ => None,
            })
            .collect();
    }
    match hand.preview(data, view) {
        Some(Preview::Move(found)) => {
            marks.route.extend(own);
            marks.route.extend(&found.route);
            hits = found.in_range;
            // The range moves along with the unit.
            marks.range.clear();
        }
        Some(Preview::Blast { weapon, at, .. }) => {
            if let Some(Kind::Unit(unit)) = hand.own(view).map(|own| own.kind) {
                let weapon = data.unit_values(unit).weapons[weapon];
                let radius = data.weapon(weapon).blast.unwrap_or(0);
                marks.blast = blast_tiles(&view.board, radius, at).collect();
            }
        }
        _ => {}
    }
    marks.targets = hits.into_iter().filter_map(place).collect();
    marks
}

pub fn draw(
    desk: Res<Desk>,
    menu: Res<Menu>,
    land: Res<Land>,
    mut last: Local<(Option<Board>, Marks)>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    sheets: Query<(Entity, &Sheet)>,
    mut commands: Commands,
) {
    let (found, board) = match (menu.editor(), desk.drawn(&menu), &desk.info) {
        (Some(bench), ..) => (bench_marks(bench), Some(&bench.board)),
        (_, Some(screen), Some(info)) => (marks(screen, &info.data), Some(&screen.known.board)),
        _ => (Marks::default(), None),
    };
    let board = board.filter(|_| land.ready());
    let same_board = last.0.as_ref() == board;
    if same_board && found == last.1 {
        return;
    }
    let old = std::mem::replace(&mut last.1, found);
    if !same_board {
        last.0 = board.cloned();
    }
    let Some(board) = board else {
        for (sheet, _) in &sheets {
            commands.entity(sheet).despawn();
        }
        return;
    };
    let columns = (0..board.width()).step_by(PART.into());
    let rows = (0..board.height()).step_by(PART.into());
    let corners = columns.flat_map(|x| rows.clone().map(move |y| Tile::new(x, y)));
    let changed: BTreeSet<Tile> = corners
        .filter(|corner| !same_board || old.part(*corner) != last.1.part(*corner))
        .collect();
    for (sheet, corner) in &sheets {
        if !same_board || changed.contains(&corner.0) {
            commands.entity(sheet).despawn();
        }
    }
    for corner in changed {
        let part = last.1.part(corner);
        let (width, height) = (
            PART.min(board.width() - corner.x),
            PART.min(board.height() - corner.y),
        );
        let size = Extent3d {
            width: u32::from(width) * SIDE as u32,
            height: u32::from(height) * SIDE as u32,
            depth_or_array_layers: 1,
        };
        let image = Image::new(
            size,
            TextureDimension::D2,
            paint(&part, corner, width.into(), height.into()),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        commands.spawn((
            Sheet(corner),
            Mesh3d(meshes.add(sheet(&land, board, corner, width, height))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(images.add(image)),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::from_xyz(0., 0.015, 0.),
            NotShadowCaster,
        ));
    }
}

/// Flat over flat land, and the shape of the land itself on hills and mountains, so marks are
/// neither buried nor in the air.
fn sheet(land: &Land, board: &Board, corner: Tile, width: u8, height: u8) -> Mesh {
    let (mut places, mut spots) = (Vec::new(), Vec::new());
    let at = around(board);
    for x in corner.x..corner.x + width {
        for y in corner.y..corner.y + height {
            let mut points = land.slopes(&at, (x.into(), y.into()));
            if points.is_empty() {
                let (x, z) = (f32::from(x), f32::from(y));
                let point = |dx: f32, dz: f32| Vec3::new(x + dx, 0., z + dz);
                let [a, b, c, d] = [
                    point(-0.5, -0.5),
                    point(-0.5, 0.5),
                    point(0.5, 0.5),
                    point(0.5, -0.5),
                ];
                points = vec![a, b, c, a, c, d];
            }
            for point in points {
                let part = |value: f32, from: u8, size: u8| {
                    (value + 0.5 - f32::from(from)) / f32::from(size)
                };
                spots.push([
                    part(point.x, corner.x, width),
                    part(point.z, corner.y, height),
                ]);
                places.push(point.to_array());
            }
        }
    }
    let normals = vec![[0., 1., 0.]; places.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, spots)
}

struct Canvas {
    corner: Tile,
    width: usize,
    height: usize,
    points: Vec<[f32; 4]>,
}

impl Canvas {
    /// Lays a color over a point.
    fn put(&mut self, x: usize, y: usize, [r, g, b, a]: [f32; 4]) {
        let old = &mut self.points[y * self.width + x];
        let alpha = a + old[3] * (1. - a);
        if alpha > 0. {
            for (old, new) in old.iter_mut().zip([r, g, b]) {
                *old = (new * a + *old * (alpha - a)) / alpha;
            }
        }
        old[3] = alpha;
    }

    /// Colors every point of a tile that `color` wants, given its place inside the tile.
    fn tile(&mut self, tile: Tile, color: impl Fn(usize, usize) -> Option<[f32; 4]>) {
        let place = |at: u8, from: u8| Some(usize::from(at.checked_sub(from)?) * SIDE);
        let left = place(tile.x, self.corner.x).filter(|left| *left < self.width);
        let top = place(tile.y, self.corner.y).filter(|top| *top < self.height);
        let (Some(left), Some(top)) = (left, top) else {
            return;
        };
        for y in 0..SIDE {
            for x in 0..SIDE {
                if let Some(color) = color(x, y) {
                    self.put(left + x, top + y, color);
                }
            }
        }
    }
}

fn paint(marks: &Marks, corner: Tile, wide: usize, high: usize) -> Vec<u8> {
    let (width, height) = (wide * SIDE, high * SIDE);
    let mut canvas = Canvas {
        corner,
        width,
        height,
        points: vec![[0.; 4]; width * height],
    };
    // Distance to the nearest edge of the tile.
    let edge = |x: usize, y: usize| x.min(y).min(SIDE - 1 - x).min(SIDE - 1 - y);
    for y in 0..high as u8 {
        for x in 0..wide as u8 {
            let tile = Tile::new(corner.x + x, corner.y + y);
            canvas.tile(tile, |x, y| (edge(x, y) == 0).then_some([0., 0., 0., 0.22]));
        }
    }
    for &tile in &marks.unseen {
        canvas.tile(tile, |x, y| {
            let line = (x + y) % 8 < 2;
            Some([0.02, 0.03, 0.06, if line { 0.72 } else { 0.56 }])
        });
    }
    for &tile in &marks.reach {
        canvas.tile(tile, |x, y| {
            let dot = x % 8 < 2 && y % 8 < 2 && edge(x, y) > 2;
            let blue = if dot { 0.75 } else { 0.2 };
            Some([0.45, 0.78, 1., blue])
        });
    }
    for &tile in &marks.blast {
        canvas.tile(tile, |x, y| {
            let strong = if edge(x, y) < 2 { 0.7 } else { 0.32 };
            Some([1., 0.42, 0.12, strong])
        });
    }
    for &tile in &marks.range {
        let open = |x: Option<u8>, y: Option<u8>| {
            let next = x.zip(y).map(|(x, y)| Tile::new(x, y));
            next.is_none_or(|next| !marks.range.contains(&next))
        };
        let (left, right) = (tile.x.checked_sub(1), tile.x.checked_add(1));
        let (up, down) = (tile.y.checked_sub(1), tile.y.checked_add(1));
        let (left, right) = (open(left, Some(tile.y)), open(right, Some(tile.y)));
        let (up, down) = (open(Some(tile.x), up), open(Some(tile.x), down));
        canvas.tile(tile, |x, y| {
            let last = SIDE - 3;
            let on = left && x < 3 || right && x >= last || up && y < 3 || down && y >= last;
            on.then_some([1., 0.35, 0.2, 0.8])
        });
    }
    for &tile in &marks.targets {
        // Corner brackets.
        canvas.tile(tile, |x, y| {
            let from_middle = |v: usize| v.min(SIDE - 1 - v);
            let near = from_middle(x) < 10 && from_middle(y) < 10;
            (near && (1..5).contains(&edge(x, y))).then_some([1., 0.35, 0.2, 0.95])
        });
    }
    if let Some(tile) = marks.held {
        canvas.tile(tile, |x, y| {
            let line = (x + y) % 6 < 2;
            let frame = edge(x, y) < 5;
            let strong = if frame { 1. } else { 0.55 };
            (frame || line).then_some([1., 0.15, 0.1, strong])
        });
    }
    for &tile in &marks.results {
        // Two frames, one inside the other.
        canvas.tile(tile, |x, y| {
            matches!(edge(x, y), 2 | 3 | 7 | 8).then_some([1., 0.6, 0.15, 0.95])
        });
    }
    for &tile in &marks.wrong {
        // A cross.
        canvas.tile(tile, |x, y| {
            let near = x.abs_diff(y).min((x + y).abs_diff(SIDE - 1));
            (near < 2 && edge(x, y) > 3).then_some([1., 0.2, 0.12, 0.95])
        });
    }
    for &tile in &marks.aim {
        canvas.tile(tile, |x, y| {
            let line = (x + SIDE - y) % 8 < 2;
            Some([1., 0.93, 0.45, if line { 0.5 } else { 0.22 }])
        });
    }
    if let Some(tile) = marks.pointed {
        // White between dark lines, to stand out on every land. A gamepad has no other pointer.
        canvas.tile(tile, |x, y| match edge(x, y) {
            1..4 => Some([1., 1., 1., 0.95]),
            0 | 4 => Some([0., 0., 0., 0.55]),
            _ => None,
        });
    }
    if let Some(tile) = marks.selected {
        canvas.tile(tile, |x, y| {
            (1..5).contains(&edge(x, y)).then_some([1., 0.93, 0.45, 1.])
        });
    }
    // Parts of the route may lie on other sheets.
    let middle = |tile: Tile| {
        let half =
            |at: u8, from: u8| (i32::from(at) - i32::from(from)) * SIDE as i32 + SIDE as i32 / 2;
        (half(tile.x, corner.x), half(tile.y, corner.y))
    };
    const WHITE: [f32; 4] = [1., 1., 1., 0.95];
    for pair in marks.route.windows(2) {
        let ((ax, ay), (bx, by)) = (middle(pair[0]), middle(pair[1]));
        for y in ay.min(by) - 2..ay.max(by) + 2 {
            for x in ax.min(bx) - 2..ax.max(bx) + 2 {
                if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                    canvas.put(x as usize, y as usize, WHITE);
                }
            }
        }
    }
    let round = |radius: f32| {
        move |x: usize, y: usize| {
            let half = SIDE as f32 / 2. - 0.5;
            let away = (x as f32 - half).hypot(y as f32 - half);
            (away < radius).then_some(WHITE)
        }
    };
    if let Some(&end) = marks.route.last() {
        canvas.tile(end, round(8.));
    }
    for &tile in &marks.waypoints {
        canvas.tile(tile, |x, y| {
            (edge(x, y) > 10).then_some([1., 0.93, 0.45, 1.])
        });
    }
    let bytes = canvas.points.into_iter().flatten();
    bytes.map(|value| (value * 255.).round() as u8).collect()
}
