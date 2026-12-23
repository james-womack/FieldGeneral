//! Named game actions between the devices and the game (13.44). Nothing else reads a key.

use bevy::{
    input::mouse::AccumulatedMouseScroll,
    picking::{hover::HoverMap, pointer::PointerId},
    prelude::*,
    window::PrimaryWindow,
};
use rules::command::{ActionNumber, Handle};

use crate::{
    camera::{Rig, ground, tile_at},
    desk::Desk,
};

#[derive(Clone, Copy, Debug, PartialEq, Message)]
pub enum Action {
    /// Press the pointed tile, or **Ready** on a covered screen.
    Confirm,
    Cancel,
    Next,
    Previous,
    End,
    Undo,
    UndoList,
    Capture,
    Rest,
    Waypoint,
    Inspect,
    /// Continue after a pause, or skip what is being watched.
    GoOn,
    TurnLeft,
    TurnRight,
    /// Moves the tile cursor up, right, down or left on the screen.
    Cursor(i32),
    // Only from the screen.
    UndoOne(ActionNumber),
    Select(Handle),
    OpenStack(Handle),
    Look(f32, f32),
    Quit,
}

const KEYS: &[(KeyCode, Action, &str)] = &[
    (KeyCode::Enter, Action::Confirm, "Enter"),
    (KeyCode::NumpadEnter, Action::Confirm, "Enter"),
    (KeyCode::Escape, Action::Cancel, "Esc"),
    (KeyCode::Tab, Action::Next, "Tab"),
    (KeyCode::KeyN, Action::Next, "N"),
    (KeyCode::KeyB, Action::Previous, "B"),
    (KeyCode::KeyE, Action::End, "E"),
    (KeyCode::KeyC, Action::Capture, "C"),
    (KeyCode::KeyR, Action::Rest, "R"),
    (KeyCode::KeyF, Action::Waypoint, "F"),
    (KeyCode::KeyI, Action::Inspect, "I"),
    (KeyCode::Space, Action::GoOn, "Space"),
    (KeyCode::KeyZ, Action::TurnLeft, "Z"),
    (KeyCode::KeyX, Action::TurnRight, "X"),
    (KeyCode::ArrowUp, Action::Cursor(0), "Up"),
    (KeyCode::ArrowRight, Action::Cursor(1), "Right"),
    (KeyCode::ArrowDown, Action::Cursor(2), "Down"),
    (KeyCode::ArrowLeft, Action::Cursor(3), "Left"),
];
const UNDO: KeyCode = KeyCode::KeyU;
/// Holding undo this long opens the list instead.
const HOLD: f32 = 0.4;
const EDGE: f32 = 2.;

/// The key to show on a button.
pub fn key(action: Action) -> Option<&'static str> {
    if action == Action::Undo {
        return Some("U");
    }
    let found = KEYS.iter().find(|(_, other, _)| *other == action);
    found.map(|(.., name)| *name)
}

#[derive(Default)]
pub struct Drag {
    from: Option<Vec2>,
    moved: bool,
    /// The pointer has been inside, so reaching the edge is meant.
    inside: bool,
}

pub fn read_keys(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut rig: ResMut<Rig>,
    mut undo: Local<Option<f32>>,
    mut actions: MessageWriter<Action>,
) {
    for (code, action, _) in KEYS {
        if keys.just_pressed(*code) {
            actions.write(*action);
        }
    }
    if keys.just_pressed(UNDO) {
        *undo = Some(0.);
    }
    if let Some(held) = &mut *undo {
        *held += time.delta_secs();
        if *held >= HOLD {
            actions.write(Action::UndoList);
            *undo = None;
        } else if !keys.pressed(UNDO) {
            actions.write(Action::Undo);
            *undo = None;
        }
    }
    let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
    let way = Vec2::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyW, KeyCode::KeyS),
    );
    if way != Vec2::ZERO {
        rig.pan(way.normalize() * time.delta_secs() * 0.8);
    }
    let zoom = axis(KeyCode::Minus, KeyCode::Equal);
    if zoom != 0. {
        rig.zoom((zoom * time.delta_secs() * 1.5).exp(), None);
    }
}

pub fn read_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    scroll: Res<AccumulatedMouseScroll>,
    hover: Res<HoverMap>,
    nodes: Query<(), With<Node>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut rig: ResMut<Rig>,
    mut desk: ResMut<Desk>,
    mut last: Local<Option<Vec2>>,
    mut drag: Local<Drag>,
    mut actions: MessageWriter<Action>,
) {
    let on_panel = hover
        .get(&PointerId::Mouse)
        .is_some_and(|found| found.keys().any(|&entity| nodes.contains(entity)));
    let place = window.cursor_position();
    let moved = place != *last;
    *last = place;
    let Some(screen) = &mut desk.screen else {
        *drag = Drag::default();
        return;
    };
    let (camera, transform) = *camera;
    let point = place.and_then(|place| ground(camera, transform, place));
    // The cursor keys keep their tile until the mouse moves again.
    if on_panel {
        if moved {
            screen.hand.point(None);
        }
    } else if moved || buttons.get_just_pressed().next().is_some() {
        let tile = point.and_then(|point| tile_at(point, &screen.known.board));
        screen.hand.point(tile);
    }
    drag.inside |= place.is_some_and(|place| {
        let far = |value: f32, size: f32| value > 20. && value < size - 20.;
        far(place.x, window.width()) && far(place.y, window.height())
    });
    if scroll.delta.y != 0. && !on_panel {
        rig.zoom((-scroll.delta.y.clamp(-3., 3.) * 0.12).exp(), point);
    }
    if buttons.just_pressed(MouseButton::Right) && !on_panel {
        actions.write(Action::Cancel);
    }
    // A press that moves the map is no press on a tile.
    if buttons.just_pressed(MouseButton::Left) && !on_panel {
        (drag.from, drag.moved) = (place, false);
    }
    let Some(from) = drag.from else {
        // Pushing against the edge of the screen moves the map.
        if let Some(place) = place.filter(|_| window.focused && !on_panel && drag.inside) {
            let push =
                |value: f32, size: f32| f32::from(value >= size - EDGE) - f32::from(value <= EDGE);
            let way = Vec2::new(
                push(place.x, window.width()),
                -push(place.y, window.height()),
            );
            if way != Vec2::ZERO {
                rig.pan(way.normalize() * time.delta_secs() * 0.6);
            }
        }
        return;
    };
    if let Some(place) = place
        && (drag.moved || from.distance(place) > 8.)
    {
        // Up the screen is foreshortened by the camera's angle.
        let size = window.size();
        let way = place - from;
        rig.pan(Vec2::new(-way.x / size.x, way.y / size.x / 0.79));
        (drag.from, drag.moved) = (Some(place), true);
    }
    if !buttons.pressed(MouseButton::Left) {
        if !drag.moved {
            actions.write(Action::Confirm);
        }
        drag.from = None;
    }
}
