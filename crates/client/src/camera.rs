//! Mild perspective, four diagonal views and zoom (12.4–12.6).

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::{
    post_process::dof::{DepthOfField, DepthOfFieldMode},
    prelude::*,
    window::PrimaryWindow,
};
use rules::board::{Board, Direction, Tile};

use crate::{blast::Shake, desk::Desk, menu::Menu, playback::Spot, settings::Settings};

const FIELD: f32 = 25. * std::f32::consts::PI / 180.;
/// Down from level, steep enough that far tiles stay easy to point at.
const PITCH: f32 = 52. * std::f32::consts::PI / 180.;
const CLOSEST: f32 = 8.;

/// Where the camera should be. It glides there.
#[derive(Clone, Debug, PartialEq, Resource)]
pub struct Rig {
    pub center: Vec2,
    /// Tiles across the screen.
    pub across: f32,
    /// Quarter turns.
    pub turn: i32,
    size: Vec2,
}

/// The camera as drawn now.
#[derive(Component, Clone)]
pub struct Gliding {
    center: Vec2,
    across: f32,
    turn: f32,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            center: Vec2::splat(6.),
            across: 14.,
            turn: 0,
            size: Vec2::splat(12.),
        }
    }
}

impl Rig {
    pub fn start(&mut self, tile: Option<Tile>, board: &Board) {
        self.size = Vec2::new(board.width().into(), board.height().into());
        let middle = (self.size - 1.) / 2.;
        let own = tile.map_or(middle, |tile| Vec2::new(tile.x.into(), tile.y.into()));
        // Small maps start whole, large ones at home.
        let whole = self.whole();
        (self.across, self.center) = if whole <= 30. {
            (whole, middle)
        } else {
            (24., own)
        };
    }

    /// The board became larger or smaller while it was edited.
    pub fn resize(&mut self, board: &Board) {
        self.size = Vec2::new(board.width().into(), board.height().into());
        self.across = self.across.min(self.whole().max(CLOSEST));
        self.keep_inside();
    }

    /// Tiles across at which every corner of the map is in sight on a wide screen.
    fn whole(&self) -> f32 {
        (self.size.x + self.size.y) * 1.2
    }

    /// Whether the whole map is in sight, so that following events would only shake it.
    pub fn fits(&self) -> bool {
        self.across >= self.whole()
    }

    /// Whether a point will be well inside the screen once the camera has arrived.
    pub fn shows(&self, at: Spot, aspect: f32) -> bool {
        let gliding = Gliding {
            center: self.center,
            across: self.across,
            turn: self.turn as f32,
        };
        let from = place(&gliding, aspect);
        let point = Vec3::new(at.0, 0., at.1) - from.translation;
        let far = point.dot(*from.forward()) * (FIELD / 2.).tan();
        let (x, y) = (point.dot(*from.right()), point.dot(*from.up()));
        // The card of the selected unit covers the lower part.
        x.abs() < far * aspect * 0.8 && y < far * 0.72 && y > far * -0.42
    }

    pub fn look(&mut self, at: Spot) {
        self.center = Vec2::new(at.0, at.1);
        self.keep_inside();
    }

    /// Moves by a part of the screen, right and away from the viewer.
    pub fn pan(&mut self, way: Vec2) {
        let yaw = yaw(self.turn as f32);
        let away = -Vec2::new(yaw.sin(), yaw.cos());
        let right = Vec2::new(-away.y, away.x);
        self.center += (right * way.x + away * way.y) * self.across;
        self.keep_inside();
    }

    /// Zooms while the point under the pointer stays where it is.
    pub fn zoom(&mut self, factor: f32, toward: Option<Vec2>) {
        let before = self.across;
        let most = self.whole().max(CLOSEST);
        self.across = (self.across * factor).clamp(CLOSEST, most);
        if let Some(point) = toward {
            self.center = point + (self.center - point) * (self.across / before);
        }
        self.keep_inside();
    }

    fn keep_inside(&mut self) {
        self.center = self.center.clamp(Vec2::splat(-0.5), self.size - 0.5);
    }

    /// How far north is turned from up on the screen, clockwise in radians.
    pub fn north(&self) -> f32 {
        yaw(self.turn as f32)
    }

    /// The map direction that goes up, right, down or left on the screen, counted from 0.
    pub fn direction(&self, screen: i32) -> Direction {
        // Seen from the south-east, north lies to the upper right.
        Direction::ALL[(screen - self.turn).rem_euclid(4) as usize]
    }
}

fn yaw(turn: f32) -> f32 {
    FRAC_PI_4 + turn * FRAC_PI_2
}

/// A view from the south-east that shows this many tiles across.
pub fn view(center: Vec2, across: f32, aspect: f32) -> Transform {
    let gliding = Gliding {
        center,
        across,
        turn: 0.,
    };
    place(&gliding, aspect)
}

fn place(gliding: &Gliding, aspect: f32) -> Transform {
    let distance = gliding.across / aspect / 2. / (FIELD / 2.).tan();
    let yaw = yaw(gliding.turn);
    let level = PITCH.cos();
    let back = Vec3::new(yaw.sin() * level, PITCH.sin(), yaw.cos() * level);
    let center = Vec3::new(gliding.center.x, 0., gliding.center.y);
    Transform::from_translation(center + back * distance).looking_at(center, Vec3::Y)
}

pub fn setup(mut commands: Commands) {
    let rig = Rig::default();
    commands.spawn((
        Camera3d::default(),
        // The title has a camera of its own, which draws over the interface.
        IsDefaultUiCamera,
        Projection::Perspective(PerspectiveProjection {
            fov: FIELD,
            near: 1.,
            ..default()
        }),
        AmbientLight {
            brightness: 300.,
            ..default()
        },
        Transform::default(),
        Gliding {
            center: rig.center,
            across: rig.across,
            turn: 0.,
        },
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 9_500.,
            ..default()
        },
        Transform::from_xyz(3., 9., 1.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn glide(
    time: Res<Time>,
    rig: Res<Rig>,
    shake: Res<Shake>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Transform, &mut Gliding)>,
) {
    let (mut transform, mut gliding) = camera.into_inner();
    let share = 1. - (-12. * time.delta_secs()).exp();
    let center = gliding.center;
    gliding.center += (rig.center - center) * share;
    gliding.across += (rig.across - gliding.across) * share;
    gliding.turn += (rig.turn as f32 - gliding.turn) * share;
    let aspect = window.width() / window.height().max(1.);
    *transform = place(&gliding, aspect.max(1.));
    let (now, far) = (
        time.elapsed_secs(),
        shake.0 * shake.0 * gliding.across * 0.008,
    );
    let aside = transform.right() * (now * 53.).sin() + transform.up() * (now * 67.).sin();
    transform.translation += aside * far;
}

/// Puts the board out of focus behind a menu during a match. The main menu stays sharp.
pub fn blur(
    menu: Res<Menu>,
    desk: Res<Desk>,
    settings: Res<Settings>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(Entity, Option<&DepthOfField>), With<Gliding>>,
    mut commands: Commands,
) {
    let (camera, now) = *camera;
    let wide = if menu.page.is_none() || desk.drawn(&menu).is_none() {
        None
    } else if menu.covers() {
        // A pause on one device must not give time to study the board (M5).
        Some(0.045)
    } else {
        settings.blur.then_some(0.012)
    };
    let wide = wide.map(|part| part * window.physical_height() as f32);
    if wide == now.map(|it| it.max_circle_of_confusion_diameter) {
        return;
    }
    match wide {
        // So near that everything on the board is equally far out of focus.
        Some(wide) => commands.entity(camera).insert(DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            focal_distance: 0.5,
            aperture_f_stops: 0.002,
            max_circle_of_confusion_diameter: wide,
            ..default()
        }),
        None => commands.entity(camera).remove::<DepthOfField>(),
    };
}

/// The point on the ground under a place on the screen, by calculation (13.43).
pub fn ground(camera: &Camera, transform: &GlobalTransform, place: Vec2) -> Option<Vec2> {
    let ray = camera.viewport_to_world(transform, place).ok()?;
    let along = -ray.origin.y / ray.direction.y;
    let point = ray.origin + *ray.direction * along;
    (along > 0.).then_some(Vec2::new(point.x, point.z))
}

/// The same for land that is not flat: the first point along the look that is under the ground.
pub fn on_land(
    camera: &Camera,
    transform: &GlobalTransform,
    place: Vec2,
    height: impl Fn(f32, f32) -> f32,
) -> Option<Vec2> {
    /// Higher than any land.
    const TOP: f32 = 1.2;
    const STEPS: i32 = 40;
    let ray = camera.viewport_to_world(transform, place).ok()?;
    let at = |level: f32| ray.origin + *ray.direction * ((level - ray.origin.y) / ray.direction.y);
    let points = (0..=STEPS).map(|step| at(TOP * (1. - step as f32 / STEPS as f32)));
    let mut points = points.filter(|point| point.y <= height(point.x, point.z) + 0.001);
    let found = points.next().unwrap_or(at(0.));
    (ray.direction.y < 0.).then_some(Vec2::new(found.x, found.z))
}

pub fn tile_at(point: Vec2, board: &Board) -> Option<Tile> {
    let near = point.round();
    let inside = |value: f32, side: u8| value >= 0. && value < side.into();
    let on_board = inside(near.x, board.width()) && inside(near.y, board.height());
    on_board.then(|| Tile::new(near.x as u8, near.y as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Moving up on the screen must follow the map direction the arrow keys use.
    #[test]
    fn arrow_keys_match_the_screen_in_every_view() {
        for turn in 0..4 {
            let rig = Rig {
                turn,
                ..Rig::default()
            };
            let gliding = Gliding {
                center: rig.center,
                across: rig.across,
                turn: turn as f32,
            };
            let transform = place(&gliding, 1.6);
            for (screen, wanted) in [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X]
                .into_iter()
                .enumerate()
            {
                let tile = Tile::new(6, 6).step(rig.direction(screen as i32)).unwrap();
                let way = Vec3::new(f32::from(tile.x) - 6., 0., f32::from(tile.y) - 6.);
                let (right, up) = (transform.right(), transform.up());
                let seen = Vec2::new(way.dot(*right), way.dot(*up));
                assert!(seen.dot(wanted) > 0.3, "view {turn}, way {screen}: {seen}");
            }
        }
    }
}
