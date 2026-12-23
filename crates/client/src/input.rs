//! Named game actions between the devices and the game (13.44). Nothing else reads a key.

use std::f32::consts::FRAC_PI_4;

use bevy::{
    input::{keyboard::KeyboardInput, mouse::AccumulatedMouseScroll},
    picking::{hover::HoverMap, pointer::PointerId},
    prelude::*,
    window::PrimaryWindow,
};
use rules::{
    board::Tile,
    command::{ActionNumber, Handle},
};

use crate::{
    bench::{Bench, Tap, Tool, WHEEL},
    board::spot,
    camera::{Gliding, Rig, ground, on_land, tile_at},
    desk::Desk,
    focus::Focus,
    hand::Deed,
    land::Land,
    menu::{Choice, Menu},
    settings::Settings,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Press the focused button, or else the pointed tile.
    Confirm,
    /// Press the pointed tile.
    Press,
    Ready,
    Cancel,
    Next,
    Previous,
    End,
    Undo,
    UndoList,
    Capture,
    Rest,
    /// Another corner on the way, or for a building the next side for new units.
    Waypoint,
    /// Something else to do at the pointed tile.
    Turn,
    /// Something a unit or building can do where it stands, by itself or by its place on the card.
    Do(Deed),
    Digit(u8),
    /// Answers an offer of a draw.
    Vote(bool),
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
    Menu,
    /// Shows the controls.
    Help,
    /// Moves between the board and the buttons.
    Panels,
    Speed,
    CloseSince,
    Choose(Choice),
    // Only in the map editor, where a press and its end count apart, so a drag paints.
    Edit(Tap),
    Point(Option<Tile>),
    Release,
    /// Takes what is on the pointed tile into the hand.
    Pick,
    /// Turns the wheel of tools.
    Spoke(Option<usize>),
}

/// Actions of this frame, in order.
#[derive(Default, Resource)]
pub struct Pressed(pub Vec<Action>);

/// What the player last used, for the names on the buttons.
#[derive(Clone, Copy, Debug, Default, Resource, PartialEq, Eq)]
pub enum Device {
    #[default]
    Keys,
    /// Any gamepad without names of its own here.
    Xbox,
    DualShock,
    DualSense,
}

impl Device {
    pub fn is_pad(self) -> bool {
        self != Device::Keys
    }

    /// The kind of a gamepad, by the numbers that it gives over USB and Bluetooth.
    fn of(vendor: Option<u16>, product: Option<u16>) -> Device {
        const SONY: u16 = 0x054c;
        match (vendor, product) {
            // Both models of the PlayStation 4 and its wireless adapter.
            (Some(SONY), Some(0x05c4 | 0x09cc | 0x0ba0)) => Device::DualShock,
            (Some(SONY), _) => Device::DualSense,
            _ => Device::Xbox,
        }
    }

    /// Zooming out and in.
    pub fn triggers(self) -> (&'static str, &'static str) {
        match self {
            Device::DualShock | Device::DualSense => ("L2", "R2"),
            _ => ("LT", "RT"),
        }
    }

    /// The name of a button that an Xbox gamepad calls `name`. The four signs of a PlayStation
    /// are drawn, see [`Shape`].
    fn name(self, name: &'static str) -> &'static str {
        if !matches!(self, Device::DualShock | Device::DualSense) {
            return name;
        }
        match name {
            "A" => "✕",
            "B" => "○",
            "X" => "□",
            "hold X" => "hold □",
            "Y" => "△",
            "LB" => "L1",
            "RB" => "R1",
            "View" if self == Device::DualShock => "Share",
            "View" => "Create",
            "Menu" => "Options",
            "hold Menu" => "hold Options",
            "LS" => "L3",
            "RS" => "R3",
            _ => name,
        }
    }
}

/// The signs on a PlayStation's buttons, which the fonts of the game do not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Cross,
    Circle,
    Square,
    Triangle,
}

impl Shape {
    pub const ALL: [Shape; 4] = [Shape::Cross, Shape::Circle, Shape::Square, Shape::Triangle];

    pub fn sign(self) -> char {
        match self {
            Shape::Cross => '✕',
            Shape::Circle => '○',
            Shape::Square => '□',
            Shape::Triangle => '△',
        }
    }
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
    (KeyCode::KeyT, Action::Turn, "T"),
    (KeyCode::KeyI, Action::Inspect, "I"),
    (KeyCode::KeyV, Action::Speed, "V"),
    (KeyCode::KeyG, Action::Panels, "G"),
    (KeyCode::KeyM, Action::Menu, "M"),
    (KeyCode::F1, Action::Help, "F1"),
    (KeyCode::KeyH, Action::Help, "H"),
    (KeyCode::Space, Action::GoOn, "Space"),
    (KeyCode::KeyZ, Action::TurnLeft, "Z"),
    (KeyCode::KeyX, Action::TurnRight, "X"),
    (KeyCode::ArrowUp, Action::Cursor(0), "Up"),
    (KeyCode::ArrowRight, Action::Cursor(1), "Right"),
    (KeyCode::ArrowDown, Action::Cursor(2), "Down"),
    (KeyCode::ArrowLeft, Action::Cursor(3), "Left"),
];
/// The deeds on the card, in order.
const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];
/// More keys in the map editor. The others keep their sense: next, undo, look and so on.
const BENCH: &[(KeyCode, Tap, &str)] = &[
    (KeyCode::Digit1, Tap::Tool(Tool::Land), "1"),
    (KeyCode::Digit2, Tap::Tool(Tool::Building), "2"),
    (KeyCode::Digit3, Tap::Tool(Tool::Unit), "3"),
    (KeyCode::Digit4, Tap::Tool(Tool::Owner), "4"),
    (KeyCode::Digit5, Tap::Tool(Tool::Erase), "5"),
    (KeyCode::Digit6, Tap::Tool(Tool::Pick), "6"),
    (KeyCode::KeyP, Tap::Play, "P"),
];
/// The same with Ctrl held.
const BENCH_CTRL: &[(KeyCode, Tap, &str)] = &[
    (KeyCode::KeyS, Tap::Save, "Ctrl S"),
    (KeyCode::KeyY, Tap::Redo, "Ctrl Y"),
    (KeyCode::KeyZ, Tap::Undo, "Ctrl Z"),
];
const PAD: &[(GamepadButton, Action, &str)] = &[
    (GamepadButton::South, Action::Confirm, "A"),
    (GamepadButton::East, Action::Cancel, "B"),
    (GamepadButton::RightTrigger, Action::Next, "RB"),
    (GamepadButton::LeftTrigger, Action::Previous, "LB"),
    (GamepadButton::North, Action::Panels, "Y"),
    (GamepadButton::Select, Action::End, "View"),
    (GamepadButton::Start, Action::Menu, "Menu"),
    (GamepadButton::RightThumb, Action::TurnRight, "RS"),
    (GamepadButton::LeftThumb, Action::Inspect, "LS"),
    (GamepadButton::DPadUp, Action::Cursor(0), "Up"),
    (GamepadButton::DPadRight, Action::Cursor(1), "Right"),
    (GamepadButton::DPadDown, Action::Cursor(2), "Down"),
    (GamepadButton::DPadLeft, Action::Cursor(3), "Left"),
];
const PAD_UNDO: GamepadButton = GamepadButton::West;
const DEAD: f32 = 0.5;
/// Seconds until a held direction repeats, and between repeats.
const FIRST: f32 = 0.35;
const REPEAT: f32 = 0.12;
const UNDO: KeyCode = KeyCode::KeyU;
/// Holding undo this long opens the list instead.
const HOLD: f32 = 0.4;
const EDGE: f32 = 2.;

/// The key or gamepad button to show on a button.
pub fn key(action: Action, device: Device) -> Option<&'static str> {
    let name = key_of(action, device.is_pad())?;
    Some(device.name(name))
}

fn key_of(action: Action, pad: bool) -> Option<&'static str> {
    // Skipping and going on are on the main button there, as nothing else can be done meanwhile.
    match (action, pad) {
        (Action::Undo, false) => return Some("U"),
        (Action::Undo, true) => return Some("X"),
        (Action::GoOn, true) => return Some("A"),
        (Action::Help, true) => return Some("hold Menu"),
        (Action::Ready, false) => return Some("Enter"),
        (Action::Ready, true) => return Some("A"),
        (Action::Edit(Tap::Wheel), true) => return Some("View"),
        (Action::Edit(Tap::Undo), true) => return Some("X"),
        (Action::Edit(Tap::Redo), true) => return Some("hold X"),
        (Action::Edit(tap), false) => {
            let mut all = BENCH.iter().chain(BENCH_CTRL);
            return all.find(|(_, other, _)| *other == tap).map(|it| it.2);
        }
        _ => {}
    }
    if pad {
        PAD.iter()
            .find(|(_, other, _)| *other == action)
            .map(|it| it.2)
    } else {
        KEYS.iter()
            .find(|(_, other, _)| *other == action)
            .map(|it| it.2)
    }
}

/// A button that does something else when held.
#[derive(Default)]
pub struct Hold(Option<f32>);

impl Hold {
    fn undo(&mut self, pressed: bool, held: bool, time: f32) -> Option<Action> {
        let long = self.long(pressed, held, time)?;
        Some(if long { Action::UndoList } else { Action::Undo })
    }

    /// Whether the press that ends now was a long one.
    fn long(&mut self, pressed: bool, held: bool, time: f32) -> Option<bool> {
        if pressed {
            self.0 = Some(0.);
        }
        let past = self.0.as_mut()?;
        *past += time;
        let long = match (*past >= HOLD, held) {
            (true, _) => true,
            (_, false) => false,
            _ => return None,
        };
        self.0 = None;
        Some(long)
    }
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
    mut typed: MessageReader<KeyboardInput>,
    mut rig: ResMut<Rig>,
    mut menu: ResMut<Menu>,
    mut settings: ResMut<Settings>,
    mut undo: Local<Hold>,
    mut since_ctrl: Local<f32>,
    mut device: ResMut<Device>,
    mut pressed: ResMut<Pressed>,
) {
    if keys.get_just_pressed().next().is_some() {
        device.set_if_neq(Device::Keys);
    }
    if menu.editing.is_some() {
        for key in typed.read().filter(|key| key.state.is_pressed()) {
            match (key.key_code, &key.text) {
                (KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Escape | KeyCode::Tab, _) => {
                    menu.editing = None;
                }
                (KeyCode::Backspace, _) => menu.erase(&mut settings),
                (_, Some(text)) => menu.write(text, &mut settings),
                _ => {}
            }
        }
        return;
    }
    typed.clear();
    let bench = menu.building() && menu.page.is_none();
    if bench {
        // Ctrl counts a moment longer, since quick fingers let go of it before the other key.
        let ctrl = [KeyCode::ControlLeft, KeyCode::ControlRight];
        if keys.any_pressed(ctrl) || keys.any_just_released(ctrl) {
            *since_ctrl = 0.;
        } else {
            *since_ctrl += time.delta_secs();
        }
        let ctrl = *since_ctrl < 0.1;
        let own = if ctrl { BENCH_CTRL } else { BENCH };
        for (code, tap, _) in own {
            if keys.just_pressed(*code) {
                pressed.0.push(Action::Edit(*tap));
            }
        }
        if ctrl {
            return;
        }
        if keys.any_just_released([KeyCode::Enter, KeyCode::NumpadEnter]) {
            pressed.0.push(Action::Release);
        }
    }
    if !bench && menu.page.is_none() {
        for (place, code) in DIGITS.into_iter().enumerate() {
            if keys.just_pressed(code) {
                pressed.0.push(Action::Digit(place as u8));
            }
        }
    }
    for (code, action, _) in KEYS {
        if keys.just_pressed(*code) {
            pressed.0.push(*action);
        }
    }
    let held = keys.pressed(UNDO);
    pressed
        .0
        .extend(undo.undo(keys.just_pressed(UNDO), held, time.delta_secs()));
    if menu.page.is_some() {
        return;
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

/// The way a stick points, as a direction of the arrows. The board stands on a corner, so there
/// each quarter of the stick is one direction of the map.
fn stick_way(stick: Vec2, board: bool) -> Option<i32> {
    if stick.length() < DEAD {
        return None;
    }
    let way = if board {
        Vec2::from_angle(FRAC_PI_4).rotate(stick)
    } else {
        stick
    };
    Some(match (way.x.abs() > way.y.abs(), way.x > 0., way.y > 0.) {
        (false, _, true) => 0,
        (true, true, _) => 1,
        (false, _, false) => 2,
        (true, false, _) => 3,
    })
}

pub fn read_pad(
    pads: Query<&Gamepad>,
    time: Res<Time>,
    mut focus: ResMut<Focus>,
    mut rig: ResMut<Rig>,
    mut menu: ResMut<Menu>,
    mut settings: ResMut<Settings>,
    mut undo: Local<Hold>,
    mut start: Local<Hold>,
    mut stick: Local<Option<(i32, f32)>>,
    mut device: ResMut<Device>,
    mut pressed: ResMut<Pressed>,
) {
    let time = time.delta_secs();
    let any = |button| pads.iter().any(|pad| pad.pressed(button));
    let new = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let before = pressed.0.len();
    for (button, action, _) in PAD {
        // The directions repeat, and the menu button does something else when held.
        if new(*button) && !matches!(action, Action::Cursor(_) | Action::Menu) {
            pressed.0.push(*action);
        }
    }
    let held = any(GamepadButton::Start);
    if let Some(long) = start.long(new(GamepadButton::Start), held, time) {
        pressed
            .0
            .push(if long { Action::Help } else { Action::Menu });
    }
    let bench = menu.building() && menu.page.is_none();
    if bench
        && pads
            .iter()
            .any(|pad| pad.just_released(GamepadButton::South))
    {
        pressed.0.push(Action::Release);
    }
    let undone = undo.undo(new(PAD_UNDO), any(PAD_UNDO), time);
    pressed.0.extend(undone);
    // Whichever stick is pushed furthest, so either of two gamepads works.
    let furthest = |stick: fn(&Gamepad) -> Vec2| {
        let all = pads.iter().map(stick);
        all.max_by(|a, b| a.length().total_cmp(&b.length()))
            .unwrap_or_default()
    };
    let left = furthest(Gamepad::left_stick);
    let wheel = bench && menu.editor().is_some_and(|bench| bench.wheel.is_some());
    if wheel && left.length() > DEAD {
        // Clockwise from the top.
        let part = left.x.atan2(left.y) / std::f32::consts::TAU * WHEEL.len() as f32;
        let spoke = (part.round() as i32).rem_euclid(WHEEL.len() as i32) as usize;
        pressed.0.push(Action::Spoke(Some(spoke)));
    }
    let arrow = PAD.iter().find_map(|(button, action, _)| match action {
        Action::Cursor(way) if any(*button) => Some(*way),
        _ => None,
    });
    let way = arrow.or_else(|| stick_way(left, !focus.on).filter(|_| !wheel));
    match (way, &mut *stick) {
        (None, held) => *held = None,
        (Some(way), Some((last, wait))) if *last == way => {
            *wait -= time;
            if *wait <= 0. {
                *wait += REPEAT;
                pressed.0.push(Action::Cursor(way));
            }
        }
        (Some(way), held) => {
            *held = Some((way, FIRST));
            pressed.0.push(Action::Cursor(way));
        }
    }
    let right = furthest(Gamepad::right_stick);
    let zoom =
        f32::from(any(GamepadButton::LeftTrigger2)) - f32::from(any(GamepadButton::RightTrigger2));
    if pressed.0.len() > before || right.length() > 0.2 || zoom != 0. {
        // Two people may use different ones.
        let used = |pad: &&Gamepad| {
            let sticks = pad.left_stick().length().max(pad.right_stick().length());
            sticks > 0.2 || pad.get_pressed().next().is_some()
        };
        if let Some(pad) = pads.iter().find(used) {
            device.set_if_neq(Device::of(pad.vendor_id(), pad.product_id()));
        } else {
            // A button let go, such as the one for undo.
            let changed = pads
                .iter()
                .find(|pad| pad.get_just_released().next().is_some());
            if let Some(pad) = changed {
                device.set_if_neq(Device::of(pad.vendor_id(), pad.product_id()));
            }
        }
    }
    if menu.editing.is_some() {
        for action in pressed.0.drain(before..) {
            match action {
                Action::Cursor(way) => menu.spell(way, &mut settings),
                Action::Confirm | Action::Cancel | Action::Menu => menu.editing = None,
                _ => {}
            }
        }
        return;
    }
    focus.scroll = match menu.page.is_some() && right.y.abs() > 0.2 {
        true => right.y * time * 900.,
        false => 0.,
    };
    if menu.page.is_none() {
        if right.length() > 0.2 {
            rig.pan(right * time * 0.8);
        }
        if zoom != 0. {
            rig.zoom((zoom * time * 1.5).exp(), None);
        }
    }
}

pub fn read_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    scroll: Res<AccumulatedMouseScroll>,
    hover: Res<HoverMap>,
    nodes: Query<(), With<Node>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Gliding>>,
    settings: Res<Settings>,
    menu: Res<Menu>,
    land: Res<Land>,
    mut rig: ResMut<Rig>,
    mut desk: ResMut<Desk>,
    mut last: Local<Option<Vec2>>,
    mut drag: Local<Drag>,
    mut device: ResMut<Device>,
    mut pressed: ResMut<Pressed>,
) {
    let on_panel = hover
        .get(&PointerId::Mouse)
        .is_some_and(|found| found.keys().any(|&entity| nodes.contains(entity)));
    let place = window.cursor_position();
    let moved = place != *last;
    *last = place;
    if moved || buttons.get_just_pressed().next().is_some() {
        device.set_if_neq(Device::Keys);
    }
    let bench = menu.editor().filter(|_| menu.page.is_none());
    let board = bench.map(|bench| &bench.board);
    let board = board.or(desk.screen.as_ref().map(|screen| &screen.known.board));
    let Some(board) = board else {
        *drag = Drag::default();
        return;
    };
    let (camera, transform) = *camera;
    let point = place.and_then(|place| ground(camera, transform, place));
    let height = |x, z| spot(&land, board, (x, z)).y;
    let tile = place.and_then(|place| on_land(camera, transform, place, height));
    let tile = tile.and_then(|point| tile_at(point, board));
    // The cursor keys keep their tile until the mouse moves again.
    // A stroke goes on under the panels.
    let stroking = bench.is_some_and(Bench::stroking);
    let tile = tile.filter(|_| !on_panel || stroking);
    if moved || !on_panel && buttons.get_just_pressed().next().is_some() {
        match &mut desk.screen {
            _ if bench.is_some() => pressed.0.push(Action::Point(tile)),
            Some(screen) => screen.hand.point(tile),
            None => {}
        }
    }
    drag.inside |= place.is_some_and(|place| {
        let far = |value: f32, size: f32| value > 20. && value < size - 20.;
        far(place.x, window.width()) && far(place.y, window.height())
    });
    if scroll.delta.y != 0. && !on_panel {
        rig.zoom((-scroll.delta.y.clamp(-3., 3.) * 0.12).exp(), point);
    }
    // In the editor the left button paints, so the others move the map.
    let mut hand = MouseButton::Left;
    if let Some(bench) = bench {
        if buttons.just_pressed(MouseButton::Left) && !on_panel {
            pressed.0.push(Action::Press);
        }
        if buttons.just_released(MouseButton::Left) && (bench.stroking() || !on_panel) {
            pressed.0.push(Action::Release);
        }
        hand = match buttons.pressed(MouseButton::Middle)
            || buttons.just_released(MouseButton::Middle)
        {
            true => MouseButton::Middle,
            false => MouseButton::Right,
        };
    } else if buttons.just_pressed(MouseButton::Right) && !on_panel {
        pressed.0.push(Action::Cancel);
    }
    // A press that moves the map is no press on a tile.
    if buttons.just_pressed(hand) && !on_panel {
        (drag.from, drag.moved) = (place, false);
    }
    let Some(from) = drag.from else {
        // Pushing against the edge of the screen moves the map.
        if let Some(place) =
            place.filter(|_| settings.edge_scroll && window.focused && !on_panel && drag.inside)
        {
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
    if !buttons.pressed(hand) {
        if !drag.moved {
            pressed.0.push(match bench {
                Some(_) => Action::Pick,
                None => Action::Press,
            });
        }
        drag.from = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_follows_the_board_and_the_menus() {
        let ways = |board| {
            let all = [(0.7, 0.7), (0.7, -0.7), (-0.7, -0.7), (-0.7, 0.7)];
            all.map(|(x, y)| stick_way(Vec2::new(x, y), board).unwrap())
        };
        // Map directions lie on the diagonals of the screen, north to the upper right.
        assert_eq!(ways(true), [0, 1, 2, 3]);
        assert_eq!(stick_way(Vec2::Y, false), Some(0));
        assert_eq!(stick_way(Vec2::X, false), Some(1));
        assert_eq!(stick_way(Vec2::new(0.2, 0.2), true), None);
    }

    #[test]
    fn every_action_of_a_turn_has_a_key_and_a_way_on_the_gamepad() {
        for action in [
            Action::Next,
            Action::Undo,
            Action::End,
            Action::Menu,
            Action::Panels,
        ] {
            for device in [
                Device::Keys,
                Device::Xbox,
                Device::DualShock,
                Device::DualSense,
            ] {
                assert!(key(action, device).is_some());
            }
        }
    }

    #[test]
    fn a_gamepad_is_known_and_its_own_buttons_are_named() {
        let of = |vendor, product| Device::of(Some(vendor), Some(product));
        assert_eq!(of(0x045e, 0x028e), Device::Xbox);
        assert_eq!(of(0x054c, 0x0ce6), Device::DualSense);
        assert_eq!(of(0x054c, 0x0df2), Device::DualSense);
        assert_eq!(of(0x054c, 0x09cc), Device::DualShock);
        assert_eq!(Device::of(None, None), Device::Xbox);
        assert_eq!(key(Action::Confirm, Device::Xbox), Some("A"));
        assert_eq!(key(Action::Confirm, Device::DualSense), Some("✕"));
        assert_eq!(key(Action::Undo, Device::DualSense), Some("□"));
        assert_eq!(key(Action::End, Device::DualSense), Some("Create"));
        assert_eq!(key(Action::End, Device::DualShock), Some("Share"));
        // Every name of an Xbox gamepad has another one here, but for the directions.
        for (button, _, name) in PAD {
            let same = Device::DualSense.name(name) == *name;
            use GamepadButton::*;
            let shared = matches!(button, DPadUp | DPadRight | DPadDown | DPadLeft);
            assert_eq!(same, shared, "{name}");
        }
    }

    #[test]
    fn holding_undo_opens_the_list() {
        let mut hold = Hold::default();
        assert_eq!(hold.undo(true, true, 0.1), None);
        assert_eq!(hold.undo(false, false, 0.1), Some(Action::Undo));
        assert_eq!(hold.undo(true, true, 0.1), None);
        assert_eq!(hold.undo(false, true, 0.4), Some(Action::UndoList));
        assert_eq!(hold.undo(false, false, 0.1), None);
    }
}
