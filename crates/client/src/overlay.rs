//! One texture over the ground for everything that marks tiles (13.43). Every mark has a pattern
//! as well as a color (12.41).

use std::collections::BTreeSet;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use rules::board::Tile;
use view::{
    orders::moves,
    preview::{targets, visible_tiles},
};

use crate::{
    desk::{Desk, Screen},
    hand::Preview,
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
    held: Option<Tile>,
    /// Where something happened that was not played.
    results: BTreeSet<Tile>,
}

#[derive(Component)]
pub struct Sheet;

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
        held: hand.held.and_then(place),
        results: screen
            .marks
            .iter()
            .map(|((x, y), _)| Tile::new(x.round() as u8, y.round() as u8))
            .collect(),
        ..Marks::default()
    };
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
    }
    if let Some(Preview::Move(found)) = hand.preview(data, view) {
        marks.route.extend(own);
        marks.route.extend(&found.route);
        hits = found.in_range;
    }
    marks.targets = hits.into_iter().filter_map(place).collect();
    marks
}

pub fn draw(
    desk: Res<Desk>,
    menu: Res<Menu>,
    mut last: Local<Marks>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    sheets: Query<Entity, With<Sheet>>,
    mut commands: Commands,
) {
    let found = match (desk.drawn(&menu), &desk.info) {
        (Some(screen), Some(info)) => marks(screen, &info.data),
        _ => Marks::default(),
    };
    if found == *last {
        return;
    }
    for sheet in &sheets {
        commands.entity(sheet).despawn();
    }
    *last = found;
    if last.width == 0 {
        return;
    }
    let size = Extent3d {
        width: (last.width * SIDE) as u32,
        height: (last.height * SIDE) as u32,
        depth_or_array_layers: 1,
    };
    let image = Image::new(
        size,
        TextureDimension::D2,
        paint(&last),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let (width, height) = (last.width as f32, last.height as f32);
    commands.spawn((
        Sheet,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(width, height))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image)),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_xyz((width - 1.) / 2., 0.015, (height - 1.) / 2.),
    ));
}

struct Canvas {
    width: usize,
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
        let (left, top) = (usize::from(tile.x) * SIDE, usize::from(tile.y) * SIDE);
        for y in 0..SIDE {
            for x in 0..SIDE {
                if let Some(color) = color(x, y) {
                    self.put(left + x, top + y, color);
                }
            }
        }
    }
}

fn paint(marks: &Marks) -> Vec<u8> {
    let width = marks.width * SIDE;
    let mut canvas = Canvas {
        width,
        points: vec![[0.; 4]; width * marks.height * SIDE],
    };
    // Distance to the nearest edge of the tile.
    let edge = |x: usize, y: usize| x.min(y).min(SIDE - 1 - x).min(SIDE - 1 - y);
    for y in 0..marks.height {
        for x in 0..marks.width {
            let tile = Tile::new(x as u8, y as u8);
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
    if let Some(tile) = marks.pointed {
        canvas.tile(tile, |x, y| {
            (1..3).contains(&edge(x, y)).then_some([1., 1., 1., 0.65])
        });
    }
    if let Some(tile) = marks.selected {
        canvas.tile(tile, |x, y| {
            (1..5).contains(&edge(x, y)).then_some([1., 0.93, 0.45, 1.])
        });
    }
    let middle = |tile: Tile| {
        let half = |side: u8| usize::from(side) * SIDE + SIDE / 2;
        (half(tile.x), half(tile.y))
    };
    const WHITE: [f32; 4] = [1., 1., 1., 0.95];
    for pair in marks.route.windows(2) {
        let ((ax, ay), (bx, by)) = (middle(pair[0]), middle(pair[1]));
        for y in ay.min(by) - 2..ay.max(by) + 2 {
            for x in ax.min(bx) - 2..ax.max(bx) + 2 {
                canvas.put(x, y, WHITE);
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
