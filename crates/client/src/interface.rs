//! Panels, timeline, labels over units and the covered screen (12.10, 12.15, 12.20–12.29).
//!
//! Each panel is made from a plain value and built again only when that value changes, so nothing
//! old can stay on it.

use std::collections::BTreeMap;

use bevy::{
    asset::RenderAssetUsages,
    input::mouse::AccumulatedMouseScroll,
    picking::hover::Hovered,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::{Pressed as Down, UiGlobalTransform},
    ui_widgets::{Activate, ActivateOnPress, Button},
    window::PrimaryWindow,
};
use rules::{
    actor::{Defeat, Kind, Opening, Outcome, Placed},
    board::{Direction, Layer},
    combat::AttackLimit,
    command::{Handle as Name, Job, PlayerId},
    data::{Cover as Shelter, Data, MovementClass, Terrain, TerrainValues},
    economy::{build_ticks, full_health, repair_amount},
    numbers::Quarters,
    route::RouteError,
};
use view::{
    Own, Undelivered,
    message::{Color as Side, Match},
    orders::{finishes, is_former_hq},
    preview::{NoAttack, Supply, has_use, percent, supply, unused},
};

use crate::{
    bench::Tap,
    board::{ALTITUDE, shade, spot},
    camera::{Gliding, Rig},
    desk::{Desk, Note, Screen, kind_name, scene, why},
    focus::Focus,
    hand::{Aim, Deed, Preview, deeds},
    input::{Action, Device, Pressed, Shape, key},
    land::Land,
    menu::{Choice, Line, Menu, Page, speed_name},
    picture::Picture,
    playback::{PAUSE, PAUSE_BUTTON},
    portrait::{Portraits, land_under},
    settings::{Settings, Speed},
    sound::{Channel, Sounds},
    text::{Text as Words, fill},
    title::Logo,
    workshop,
};

// Olive drab, gunmetal and amber.
pub const PANEL: Color = Color::srgba(0.07, 0.08, 0.06, 0.93);
pub const EDGE: Color = Color::srgb(0.32, 0.35, 0.25);
pub const BUTTON: Color = Color::srgb(0.18, 0.205, 0.14);
const OVER: Color = Color::srgb(0.28, 0.32, 0.2);
const DOWN: Color = Color::srgb(0.38, 0.43, 0.26);
const OFF: Color = Color::srgb(0.1, 0.11, 0.085);
pub const WHITE: Color = Color::srgb(0.95, 0.94, 0.89);
pub const SOFT: Color = Color::srgb(0.75, 0.76, 0.67);
const FAINT: Color = Color::srgb(0.46, 0.48, 0.41);
pub const WARM: Color = Color::srgb(1., 0.72, 0.2);
pub const ALARM: Color = Color::srgb(1., 0.5, 0.42);
/// The main button of a menu page: rest, pointed at and pressed.
pub const MAIN: [Color; 3] = [
    Color::srgb(0.93, 0.62, 0.13),
    Color::srgb(1., 0.74, 0.28),
    Color::srgb(0.75, 0.47, 0.07),
];
pub const INK: Color = Color::srgb(0.09, 0.07, 0.03);
/// Every button and setting of a menu page is this wide.
const WIDE: f32 = 460.;
/// The same on the first page.
const TITLE_WIDE: f32 = 360.;
/// The controls stand beside what they do.
const GUIDE_WIDE: f32 = 640.;
/// Corners are nearly square.
pub const ROUND: f32 = 3.;

/// Points north on the screen.
#[derive(Component)]
pub struct Compass;

/// The main button of a menu page.
#[derive(Component)]
pub struct Main;

/// What a button does.
#[derive(Component, Clone, Copy)]
pub struct Does(pub Action);

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Panel {
    Top,
    Timer,
    /// Money and supply.
    Purse,
    Notes,
    Card,
    Corner,
    Cover,
    Menu,
    // Of the map editor, in `workshop`.
    BenchTop,
    BenchLeft,
    BenchRight,
    BenchLow,
    BenchWheel,
}

/// A mark over one unit.
#[derive(Component)]
pub struct Label(Name);

/// A timeline entry, which shows its two numbers when pointed at.
#[derive(Component)]
pub struct Entry(Name);

#[derive(Resource)]
pub struct Art {
    font: Handle<Font>,
    bold: Handle<Font>,
    /// Stencil letters for titles and menu buttons.
    stencil: Handle<Font>,
    /// Slanted warning stripes, one repeat.
    stripes: Handle<Image>,
    emblems: [Handle<Image>; 8],
    /// The signs of a PlayStation's buttons.
    signs: [Handle<Image>; 4],
    pub device: Device,
}

pub fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    words: Res<Words>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.insert_resource(Art {
        font: server.load("fonts/NotoSans-Regular.ttf"),
        bold: server.load("fonts/NotoSans-Bold.ttf"),
        stencil: server.load("fonts/BlackOpsOne-Regular.ttf"),
        stripes: images.add(stripes()),
        emblems: Side::ALL.map(|side| images.add(emblem(side))),
        signs: Shape::ALL.map(|shape| images.add(sign(shape))),
        device: Device::Keys,
    });
    let at = |panel, node| (panel, node, Pickable::IGNORE);
    let row = |justify| Node {
        position_type: PositionType::Absolute,
        width: percent_of(100.),
        justify_content: justify,
        ..default()
    };
    commands.spawn(at(
        Panel::Top,
        Node {
            top: px(8),
            width: Val::Auto,
            ..row(JustifyContent::Center)
        },
    ));
    commands.spawn(at(
        Panel::Timer,
        Node {
            position_type: PositionType::Absolute,
            top: px(8),
            left: px(8),
            ..default()
        },
    ));
    commands.spawn(at(
        Panel::Purse,
        Node {
            position_type: PositionType::Absolute,
            top: px(8),
            right: px(8),
            ..default()
        },
    ));
    commands.spawn(at(
        Panel::Notes,
        Node {
            position_type: PositionType::Absolute,
            top: px(112),
            right: px(8),
            max_width: px(300),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: px(4),
            ..default()
        },
    ));
    commands.spawn(at(
        Panel::Card,
        Node {
            width: Val::Auto,
            ..row(JustifyContent::Center)
        },
    ));
    commands.spawn(at(
        Panel::Corner,
        Node {
            position_type: PositionType::Absolute,
            bottom: px(8),
            right: px(8),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: px(6),
            ..default()
        },
    ));
    let round = Node {
        position_type: PositionType::Absolute,
        bottom: px(12),
        left: px(12),
        width: px(52),
        height: px(52),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(26)),
        align_items: AlignItems::FlexStart,
        justify_content: JustifyContent::Center,
        ..default()
    };
    // The arrow points up until it is turned.
    let needle = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    };
    let arrow = (
        ImageNode::new(images.add(emblem(Side::Purple))),
        Node {
            width: px(14),
            height: px(14),
            ..default()
        },
        Pickable::IGNORE,
    );
    let letter = (
        Text::new(words.words.north.clone()),
        TextFont {
            font: server.load("fonts/NotoSans-Bold.ttf").into(),
            font_size: FontSize::Px(16.),
            ..default()
        },
        TextColor(WHITE),
        Pickable::IGNORE,
    );
    commands.spawn((
        Compass,
        round,
        UiTransform::default(),
        BackgroundColor(PANEL),
        BorderColor::all(WARM),
        Pickable::IGNORE,
        children![(needle, Pickable::IGNORE, children![arrow, letter])],
    ));
    commands.spawn(at(
        Panel::BenchTop,
        Node {
            top: px(8),
            left: px(8),
            right: px(8),
            width: Val::Auto,
            ..row(JustifyContent::Center)
        },
    ));
    for (panel, left) in [(Panel::BenchLeft, true), (Panel::BenchRight, false)] {
        commands.spawn((at(panel, workshop::column(left)), Scroll));
    }
    commands.spawn(at(Panel::BenchLow, workshop::low()));
    commands.spawn((
        at(
            Panel::BenchWheel,
            Node {
                height: percent_of(100.),
                align_items: AlignItems::Center,
                ..row(JustifyContent::Center)
            },
        ),
        GlobalZIndex(5),
    ));
    commands.spawn((
        Panel::Menu,
        GlobalZIndex(20),
        Node {
            position_type: PositionType::Absolute,
            width: percent_of(100.),
            height: percent_of(100.),
            ..default()
        },
        Pickable::IGNORE,
    ));
    commands.spawn((
        Panel::Cover,
        GlobalZIndex(10),
        Node {
            position_type: PositionType::Absolute,
            width: percent_of(100.),
            height: percent_of(100.),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// The picture of a map, until it has become an image.
#[derive(Component)]
pub struct MapPicture(Option<Image>);

pub fn map_pictures(
    mut pictures: Query<(Entity, &mut MapPicture)>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    for (entity, mut picture) in &mut pictures {
        if let Some(image) = picture.0.take() {
            let image = images.add(image);
            commands
                .entity(entity)
                .insert(ImageNode::new(image))
                .remove::<MapPicture>();
        }
    }
}

/// The page of a menu, which scrolls when it is longer than the window.
#[derive(Component)]
pub struct Scroll;

pub fn menu(
    menu: Res<Menu>,
    settings: Res<Settings>,
    art: Res<Art>,
    words: Res<Words>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<(bool, (bool, bool), u32, Vec<Line>)>>,
) {
    let pen = Pen {
        art: &art,
        words: &words,
    };
    let first = menu.page == Some(Page::Main);
    let guide = matches!(menu.page, Some(Page::Help(_)));
    let room = (window.width() / scale.0) as u32;
    let now = (
        menu.covers(),
        (first, guide),
        room,
        menu.lines(&settings, &words),
    );
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Menu,
        &mut last,
        now,
        |parts, (covers, (first, guide), room, lines)| {
            let Some((Line::Title(title), lines)) = lines.split_first() else {
                return;
            };
            let page = Node {
                width: percent_of(100.),
                height: percent_of(100.),
                overflow: Overflow::scroll_y(),
                flex_direction: FlexDirection::Column,
                ..default()
            };
            // In the middle, but a long page begins at the top.
            let list = Node {
                width: percent_of(100.),
                min_height: percent_of(100.),
                justify_content: JustifyContent::Center,
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            };
            // The map behind stays in sight around the panel, and the board only where no menu
            // stops the match.
            let shade = |alpha| BACK.with_alpha(alpha);
            let back = match (first, covers) {
                (true, _) => (shade(0.4), shade(0.5)),
                (_, true) => (shade(0.45), shade(0.75)),
                _ => (shade(0.35), shade(0.35)),
            };
            let back = BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::auto(back.0),
                ColorStop::auto(back.1),
            ]));
            let body = Node {
                padding: UiRect::all(px(if *first { 14 } else { 18 })),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::bottom(px(ROUND)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(9),
                ..default()
            };
            let wide = match (first, guide) {
                (true, _) => TITLE_WIDE,
                (_, true) => GUIDE_WIDE.min(*room as f32 - 80.),
                _ => WIDE,
            };
            parts.spawn((Scroll, page, back)).with_children(|parts| {
                parts.spawn(list).with_children(|parts| {
                    if *first {
                        pen.logo(parts, title, *room as f32);
                    } else {
                        pen.heading(parts, title, wide + 38.);
                    }
                    let panel = (body, BackgroundColor(PANEL), BorderColor::all(EDGE));
                    parts.spawn(panel).with_children(|parts| {
                        for line in lines {
                            pen.menu_line(parts, line, wide);
                        }
                    });
                });
            });
        },
    );
}

/// How the panels were scrolled.
#[derive(Default)]
pub struct Scrolled {
    page: Option<Page>,
    focus: Option<Action>,
    /// By their place from left to right.
    panels: BTreeMap<i32, (Option<Entity>, f32)>,
}

/// Keeps the focused button in sight, and lets the wheel scroll.
pub fn scroll(
    focus: Res<Focus>,
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    menu: Res<Menu>,
    buttons: Query<(&Does, &UiGlobalTransform, Has<Main>)>,
    pages: Query<
        (
            Entity,
            &mut ScrollPosition,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        With<Scroll>,
    >,
    mut last: Local<Scrolled>,
) {
    let pointer = window.physical_cursor_position();
    // Without a ring in the editor, what will be painted or placed stays in sight.
    let thing = |does: Action| {
        use Tap::{Land, Thing, Unit};
        matches!(does, Action::Edit(Land(_) | Thing(_) | Unit(_)))
    };
    let mut things = buttons
        .iter()
        .filter(|(does, _, main)| *main && thing(does.0));
    let aim = match focus.on {
        true => focus.at,
        false => things.next().map(|(does, ..)| does.0),
    };
    let moved = last.focus != aim;
    last.focus = aim;
    if last.page != menu.page {
        *last = Scrolled {
            page: menu.page,
            focus: aim,
            ..default()
        };
    }
    for (entity, mut position, page, place) in pages {
        if page.size.y <= 0. {
            continue;
        }
        // A panel is built again after every change, and goes on where the one before it was.
        let (seen, before) = last.panels.entry(place.translation.x as i32).or_default();
        let new = *seen != Some(entity);
        if new {
            (*seen, position.y) = (Some(entity), *before);
        }
        // Several may be on the screen, such as in the editor.
        let holds = |at: Vec2| {
            let away = (at - place.translation).abs();
            away.x <= page.size.x / 2. && away.y <= page.size.y / 2.
        };
        let beside = |at: Vec2| (at.x - place.translation.x).abs() <= page.size.x / 2.;
        let turned = match pointer {
            Some(at) if !holds(at) => 0.,
            _ => wheel.delta.y,
        };
        let scale = page.inverse_scale_factor;
        let height = page.size.y;
        let most = (page.content_size.y - height).max(0.) * scale;
        let mut wanted = position.y - turned * 40. - focus.scroll;
        let edge_top = place.translation.y - height / 2.;
        let near = |at: Vec2| at.distance_squared(focus.place);
        let same = buttons.iter().filter(|(does, ..)| Some(does.0) == aim);
        let at = same.min_by(|a, b| near(a.1.translation).total_cmp(&near(b.1.translation)));
        let at = at.filter(|(_, at, _)| beside(at.translation));
        // Under a mouse in use nothing moves away.
        let still = !menu.device.is_pad() && pointer.is_some_and(holds);
        let at = at.filter(|_| focus.on || !still);
        if let Some((_, at, _)) = at.filter(|_| (moved || new) && wheel.delta.y == 0.) {
            let edge = 60. / scale;
            let over = (at.translation.y - edge_top - (height - edge)).max(0.)
                + (at.translation.y - edge_top - edge).min(0.);
            wanted += over * scale;
            // The first button also shows the title above it.
            let first = buttons
                .iter()
                .filter(|(_, other, _)| beside(other.translation))
                .all(|(_, other, _)| other.translation.y >= at.translation.y - 1.);
            if first {
                wanted = 0.;
            }
        }
        let wanted = wanted.clamp(0., most);
        if (position.y - wanted).abs() > 0.5 {
            position.y = wanted;
        }
        *before = position.y;
    }
}

/// Names on buttons follow the device that was used last.
pub fn device(device: Res<Device>, mut art: ResMut<Art>, mut menu: ResMut<Menu>) {
    menu.device = *device;
    if art.device != *device {
        art.device = *device;
    }
}

fn percent_of(value: f32) -> Val {
    Val::Percent(value)
}

const BACK: Color = Color::srgb(0.05, 0.058, 0.043);

/// Eight shapes that differ without their color.
fn emblem(side: Side) -> Image {
    drawn(|x, y| match side {
        Side::Blue => {
            let angle = x.atan2(-y).rem_euclid(std::f32::consts::TAU / 5.);
            let point = (angle - std::f32::consts::TAU / 10.).abs() / (std::f32::consts::TAU / 10.);
            x.hypot(y) - (0.42 + 0.53 * point.powf(1.4))
        }
        Side::Red => x.abs() + y.abs() - 0.92,
        Side::Green => x.hypot(y) - 0.8,
        Side::Purple => (x.abs() * 1.7 - (y + 0.85)).max(y - 0.72) * 0.7,
        Side::Orange => x.abs().max(y.abs()) - 0.72,
        // A cross.
        Side::Yellow => {
            let (x, y) = (x.abs(), y.abs());
            (x.max(y) - 0.86).max(x.min(y) - 0.3)
        }
        Side::Pink => {
            (x.abs().max(x.abs() * 0.5 + y.abs() * 0.87) - 0.78).max(-(x.hypot(y) - 0.34))
        }
        // A crescent.
        Side::Black => (x.hypot(y) - 0.86).max(-((x - 0.42).hypot(y + 0.12) - 0.66)),
    })
}

/// The outline of a sign on a PlayStation's button.
fn sign(shape: Shape) -> Image {
    const THICK: f32 = 0.11;
    drawn(|x, y| match shape {
        Shape::Cross => {
            let (along, across) = ((x + y).abs() / 1.4143, (x - y).abs() / 1.4143);
            along.min(across).max(along.max(across) - 0.98) - THICK
        }
        Shape::Circle => (x.hypot(y) - 0.78).abs() - THICK,
        Shape::Square => (x.abs().max(y.abs()) - 0.7).abs() - THICK,
        Shape::Triangle => {
            // Three sides, each as far from the middle.
            let y = y - 0.2;
            ((x.abs() * 0.866 - y * 0.5).max(y) - 0.48).abs() - THICK
        }
    })
}

/// A white picture of a shape. `away` is below 0 inside it, for places from -1 to 1.
fn drawn(away: impl Fn(f32, f32) -> f32) -> Image {
    const SIZE: usize = 48;
    let mut bytes = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let place = |v: usize| (v as f32 + 0.5) / SIZE as f32 * 2. - 1.;
            let (x, y) = (place(x), place(y));
            let away = away(x, y);
            let alpha = (0.5 - away * SIZE as f32 / 4.).clamp(0., 1.);
            bytes.extend([255, 255, 255, (alpha * 255.) as u8]);
        }
    }
    let size = Extent3d {
        width: SIZE as u32,
        height: SIZE as u32,
        depth_or_array_layers: 1,
    };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, bytes, format, usage)
}

/// The space left and right of the card, and how high the buttons sit.
fn beside(width: f32) -> (f32, f32, f32) {
    match width {
        1300.0.. => (320., 320., 8.),
        1000.0.. => (76., 320., 8.),
        _ => (76., 8., 200.),
    }
}

/// Room that the timeline leaves on its left and right. On narrow windows money stands with the
/// timer on the left.
fn beside_timeline(width: f32) -> (f32, f32) {
    match width {
        1300.0.. => (0., 0.),
        NARROW.. => (130., 130.),
        _ => (130., 8.),
    }
}

/// Below this width the timer's panel shows money and supply as well.
const NARROW: f32 = 1000.;

/// Keeps the card and the buttons beside it apart, whatever the window and the text size.
pub fn arrange(
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut panels: Query<(&Panel, &mut Node, &ComputedNode)>,
) {
    let width = window.width() / scale.0;
    let (left, right, corner) = beside(width);
    let timer = beside_timeline(width);
    // Where the buttons have no room beside the card, they stay above it, however high it is, and
    // the notices keep to their left.
    let above = corner > 8.;
    let high = |which: fn(&Panel) -> bool| {
        let panel = panels.iter().find(|(panel, ..)| which(panel));
        panel.map_or(0., |(.., it)| it.size().y * it.inverse_scale_factor())
    };
    let bar = high(|panel| matches!(panel, Panel::Top)) + 12.;
    let corner = if above {
        let free = window.height() / scale.0 - bar - high(|panel| matches!(panel, Panel::Corner));
        (high(|panel| matches!(panel, Panel::Card)) + 16.).min(free)
    } else {
        corner
    };
    for (panel, mut node, _) in &mut panels {
        let wanted = match panel {
            Panel::Top => (px(timer.0), px(timer.1), Val::Auto),
            Panel::Card => (px(left), px(right), px(8)),
            Panel::Corner => (Val::Auto, px(8), px(corner)),
            Panel::Notes => {
                let (right, top, most) = match above {
                    true => (
                        px(BUTTONS),
                        px(bar),
                        px((width - BUTTONS - timer.0 - 8.).clamp(120., 300.)),
                    ),
                    false => (px(8), px(112), px(300)),
                };
                if (node.right, node.top, node.max_width) != (right, top, most) {
                    (node.right, node.top, node.max_width) = (right, top, most);
                }
                continue;
            }
            _ => continue,
        };
        if (node.left, node.right, node.bottom) != wanted {
            (node.left, node.right, node.bottom) = wanted;
        }
    }
}

/// Room for the buttons beside the notices on narrow windows.
const BUTTONS: f32 = 310.;

pub fn compass(
    rig: Res<Rig>,
    desk: Res<Desk>,
    menu: Res<Menu>,
    compass: Single<(&mut UiTransform, &mut Visibility), With<Compass>>,
) {
    let (mut compass, mut visible) = compass.into_inner();
    visible.set_if_neq(match desk.screen.is_some() || menu.building() {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    });
    if rig.is_changed() {
        compass.rotation = Rot2::radians(rig.north());
    }
}

/// The line a slider moves along, with the choice of its row.
#[derive(Component)]
pub struct Bar(Choice);

/// Moves a slider with the pointer, from the press on its row until the button is let go. The page
/// is built again meanwhile, so the bar is found by what it changes.
pub fn slide(
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    rows: Query<(&Does, &Hovered)>,
    bars: Query<(&Bar, &ComputedNode, &UiGlobalTransform)>,
    mut settings: ResMut<Settings>,
    mut sounds: ResMut<Sounds>,
    mut held: Local<Option<Channel>>,
) {
    if buttons.just_pressed(MouseButton::Left) {
        *held = rows.iter().find_map(|(does, hovered)| match does.0 {
            Action::Choose(Choice::Volume(channel)) if hovered.0 => Some(channel),
            _ => None,
        });
    }
    let Some(channel) = *held else {
        return;
    };
    let bar = bars
        .iter()
        .find(|(bar, ..)| bar.0 == Choice::Volume(channel));
    if let (Some((_, node, place)), Some(at)) = (bar, window.physical_cursor_position())
        && node.size.x > 1.
    {
        let part = (at.x - place.translation.x) / node.size.x + 0.5;
        let percent = (part.clamp(0., 1.) * 20.).round() as u32 * 5;
        if settings.volume(channel) != percent {
            settings.set_volume(channel, percent);
        }
    }
    if !buttons.pressed(MouseButton::Left) {
        *held = None;
        sounds.sample(channel);
    }
}

pub fn pressed(on: On<Activate>, buttons: Query<&Does>, mut pressed: ResMut<Pressed>) {
    // A slider follows the pointer instead.
    if let Ok(does) = buttons.get(on.entity)
        && !matches!(does.0, Action::Choose(Choice::Volume(_)))
    {
        pressed.0.push(does.0);
    }
}

pub fn colors(
    mut buttons: Query<
        (&Hovered, Has<Down>, Has<Main>, &mut BackgroundColor),
        (With<Does>, With<Button>, Without<Entry>),
    >,
) {
    for (hovered, pressed, main, mut color) in &mut buttons {
        let [rest, over, down] = if main { MAIN } else { [BUTTON, OVER, DOWN] };
        let wanted = match (pressed, hovered.0) {
            (true, _) => down,
            (_, true) => over,
            _ => rest,
        };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

pub struct Pen<'a> {
    pub art: &'a Art,
    pub words: &'a Words,
}

pub type Parts<'a> = ChildSpawnerCommands<'a>;

impl Pen<'_> {
    pub fn write(&self, parts: &mut Parts, text: &str, size: f32, color: Color) {
        self.line(parts, text, size, color, &self.art.font);
    }

    pub fn bold(&self, parts: &mut Parts, text: &str, size: f32, color: Color) {
        self.line(parts, text, size, color, &self.art.bold);
    }

    fn line(&self, parts: &mut Parts, text: &str, size: f32, color: Color, font: &Handle<Font>) {
        parts.spawn((
            Text::new(text),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            Pickable::IGNORE,
        ));
    }

    pub fn emblem(&self, parts: &mut Parts, side: Option<Side>, size: f32) {
        let (index, color) = match side {
            Some(side) => (side as usize, shade(side)),
            None => (2, Color::srgb(0.6, 0.62, 0.65)),
        };
        // The light edge keeps every color apart from the ground (M4).
        parts.spawn((
            Node {
                width: px(size + 4.),
                height: px(size + 4.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(color),
            Pickable::IGNORE,
            children![(
                ImageNode::new(self.art.emblems[index].clone()),
                Node {
                    width: px(size - 2.),
                    height: px(size - 2.),
                    ..default()
                },
                Pickable::IGNORE,
            )],
        ));
    }

    pub fn stencil(&self, parts: &mut Parts, text: &str, size: f32, color: Color) {
        self.line(parts, text, size, color, &self.art.stencil);
    }

    /// The game's name in thick letters. The models around it belong to `title`.
    fn logo(&self, parts: &mut Parts, text: &str, room: f32) {
        let size = (room * 0.064).clamp(38., 150.);
        let text = text.to_uppercase();
        let thick = (size * 0.09).round();
        let node = Node {
            // Room for the soldiers on top and the cartridges below.
            margin: UiRect {
                top: px(size * 0.72),
                bottom: px(size * 0.72),
                ..default()
            },
            ..default()
        };
        parts
            .spawn((Logo, node, Pickable::IGNORE))
            .with_children(|parts| {
                let mut layer = |away: f32, color: Color| {
                    let at = Node {
                        position_type: PositionType::Absolute,
                        left: px(away * 0.55),
                        top: px(away),
                        ..default()
                    };
                    parts
                        .spawn((at, Pickable::IGNORE))
                        .with_children(|parts| self.stencil(parts, &text, size, color));
                };
                layer(thick * 1.9, Color::srgba(0., 0., 0., 0.6));
                for step in (1..=thick as u32).rev() {
                    let part = step as f32 / thick;
                    let side = Color::srgb(0.5 - 0.32 * part, 0.23 - 0.15 * part, 0.03);
                    layer(step as f32, side);
                }
                self.stencil(parts, &text, size, Color::srgb(1., 0.8, 0.36));
            });
    }

    /// The name of a page over warning stripes.
    fn heading(&self, parts: &mut Parts, text: &str, wide: f32) {
        let bar = Node {
            width: px(wide),
            max_width: percent_of(100.),
            padding: UiRect::axes(px(18), px(8)),
            border_radius: BorderRadius::top(px(ROUND)),
            justify_content: JustifyContent::Center,
            ..default()
        };
        parts
            .spawn((bar, BackgroundColor(MAIN[0])))
            .with_children(|parts| self.stencil(parts, text, 25., INK));
        let mut band = ImageNode::new(self.art.stripes.clone());
        band.image_mode = NodeImageMode::Tiled {
            tile_x: true,
            tile_y: false,
            stretch_value: 1.,
        };
        let node = Node {
            width: px(wide),
            max_width: percent_of(100.),
            height: px(12),
            ..default()
        };
        parts.spawn((band, node, Pickable::IGNORE));
    }

    /// All buttons of a page have the same size. The one that goes on is amber.
    fn menu_button(&self, parts: &mut Parts, text: &str, choice: Option<Choice>, wide: f32) {
        let node = Node {
            width: px(wide),
            max_width: percent_of(100.),
            min_height: px(42),
            padding: UiRect::axes(px(14), px(7)),
            border: UiRect::new(px(5), px(1), px(1), px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let Some(choice) = choice else {
            parts
                .spawn((node, BackgroundColor(OFF), BorderColor::all(EDGE)))
                .with_children(|parts| self.stencil(parts, text, 18., FAINT));
            return;
        };
        let main = matches!(
            choice,
            Choice::Continue
                | Choice::Start
                | Choice::Resume
                | Choice::CreateMap
                | Choice::Generate
                | Choice::SaveLeave
                | Choice::StartTest
        );
        let mut button = parts.spawn((
            node,
            Button,
            ActivateOnPress,
            Hovered::default(),
            Does(Action::Choose(choice)),
            BackgroundColor(if main { MAIN[0] } else { BUTTON }),
            BorderColor::all(if main { WHITE } else { WARM }),
        ));
        if main {
            button.insert(Main);
        }
        let color = if main { INK } else { WHITE };
        button.with_children(|parts| self.stencil(parts, text, 18., color));
    }

    fn tabs(&self, parts: &mut Parts, tabs: &[(String, Choice, bool)], wide: f32) {
        let row = Node {
            width: px(wide),
            max_width: percent_of(100.),
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(5),
            row_gap: px(5),
            margin: UiRect::bottom(px(4)),
            ..default()
        };
        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
            for (name, choice, open) in tabs {
                // Three in a row, so that no group is left alone on a line.
                let node = Node {
                    flex_grow: 1.,
                    flex_basis: percent_of(30.),
                    padding: UiRect::axes(px(8), px(6)),
                    border: UiRect::bottom(px(3)),
                    justify_content: JustifyContent::Center,
                    ..default()
                };
                let mut tab = parts.spawn((
                    node,
                    Button,
                    ActivateOnPress,
                    Hovered::default(),
                    Does(Action::Choose(*choice)),
                    BackgroundColor(if *open { MAIN[0] } else { BUTTON }),
                    BorderColor::all(if *open { WHITE } else { EDGE }),
                ));
                if *open {
                    tab.insert(Main);
                }
                let color = if *open { INK } else { WHITE };
                tab.with_children(|parts| self.bold(parts, name, 14., color));
            }
        });
    }

    fn menu_line(&self, parts: &mut Parts, line: &Line, wide: f32) {
        let mut note = |text: &str, color: Color, font: &Handle<Font>| {
            // Long notes wrap inside the panel.
            let node = Node {
                max_width: px(wide),
                ..default()
            };
            parts
                .spawn((node, Pickable::IGNORE))
                .with_children(|parts| self.line(parts, text, 15., color, font));
        };
        match line {
            Line::Map {
                picture,
                name,
                note,
                choice,
            } => self.map(parts, picture, name, note, *choice),
            Line::Title(text) => self.stencil(parts, text, 25., WHITE),
            Line::Text(text) => note(text, SOFT, &self.art.font),
            Line::Alarm(text) => note(text, ALARM, &self.art.bold),
            Line::Button(text, choice) => self.menu_button(parts, text, *choice, wide),
            Line::Step(text) => {
                let node = Node {
                    width: px(wide),
                    max_width: percent_of(100.),
                    ..default()
                };
                parts
                    .spawn((node, Pickable::IGNORE))
                    .with_children(|parts| self.write(parts, text, 15., WHITE));
            }
            Line::Control { does, how } => self.control(parts, does, how, wide),
            Line::Tabs(tabs) => self.tabs(parts, tabs, wide),
            Line::Setting {
                label,
                value,
                color,
                choice,
            } => self.setting(parts, label, value, *color, false, *choice),
            Line::Person {
                label,
                name,
                editing,
                color,
                choices,
            } => self.person(parts, label, name, *editing, *color, *choices),
            Line::Slider {
                label,
                percent,
                choice,
            } => self.slider(parts, label, *percent, *choice),
            Line::Input {
                label,
                value,
                editing,
                choice,
            } => {
                let value = if *editing {
                    format!("{value}_")
                } else {
                    value.clone()
                };
                self.setting(parts, label, &value, None, *editing, *choice);
            }
        }
    }

    /// A map with its picture, name and a note.
    fn map(
        &self,
        parts: &mut Parts,
        picture: &Picture,
        name: &str,
        note: &str,
        choice: Option<Choice>,
    ) {
        const SIZE: f32 = 72.;
        let row = Node {
            width: px(WIDE),
            max_width: percent_of(100.),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        };
        let most = picture.width.max(picture.height) as f32;
        let frame = Node {
            width: px(SIZE),
            height: px(SIZE),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let whole = Node {
            width: px(SIZE * picture.width as f32 / most),
            height: px(SIZE * picture.height as f32 / most),
            ..default()
        };
        let words = Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 1.,
            row_gap: px(3),
            ..default()
        };
        let shown = Image::new(
            Extent3d {
                width: picture.width as u32,
                height: picture.height as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            picture
                .points
                .iter()
                .flat_map(|&[r, g, b]| [r, g, b, 255])
                .collect(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let build = move |parts: &mut Parts| {
            parts
                .spawn((frame, BackgroundColor(OFF), Pickable::IGNORE))
                .with_children(|parts| {
                    parts.spawn((MapPicture(Some(shown)), whole, Pickable::IGNORE));
                });
            parts
                .spawn((words, Pickable::IGNORE))
                .with_children(|parts| {
                    self.bold(parts, name, 16., WHITE);
                    self.write(parts, note, 13., SOFT);
                });
        };
        match choice {
            Some(choice) => parts
                .spawn((
                    row,
                    Button,
                    ActivateOnPress,
                    Hovered::default(),
                    Does(Action::Choose(choice)),
                    BackgroundColor(BUTTON),
                    BorderColor::all(EDGE),
                ))
                .with_children(build),
            None => parts
                .spawn((row, BackgroundColor(OFF), BorderColor::all(EDGE)))
                .with_children(build),
        };
    }

    /// What a control does, and how.
    fn control(&self, parts: &mut Parts, does: &str, how: &str, wide: f32) {
        let row = Node {
            width: px(wide),
            max_width: percent_of(100.),
            padding: UiRect::axes(px(8), px(2)),
            border: UiRect::bottom(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: px(16),
            ..default()
        };
        let half = |grow| Node {
            flex_basis: percent_of(50.),
            flex_shrink: 1.,
            justify_content: grow,
            ..default()
        };
        parts
            .spawn((row, BorderColor::all(EDGE), Pickable::IGNORE))
            .with_children(|parts| {
                parts
                    .spawn((half(JustifyContent::FlexStart), Pickable::IGNORE))
                    .with_children(|parts| self.write(parts, does, 14., SOFT));
                parts
                    .spawn((half(JustifyContent::FlexEnd), Pickable::IGNORE))
                    .with_children(|parts| self.hint(parts, how, 14., WHITE));
            });
    }

    /// A label and its value, which a press changes.
    fn setting(
        &self,
        parts: &mut Parts,
        label: &str,
        value: &str,
        color: Option<Side>,
        editing: bool,
        choice: Choice,
    ) {
        let row = Node {
            width: px(WIDE),
            min_height: px(36),
            max_width: percent_of(100.),
            padding: UiRect::axes(px(12), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        };
        parts
            .spawn((
                row,
                Button,
                ActivateOnPress,
                Hovered::default(),
                Does(Action::Choose(choice)),
                BackgroundColor(BUTTON),
                BorderColor::all(if editing { WARM } else { EDGE }),
            ))
            .with_children(|parts| {
                self.write(parts, label, 15., SOFT);
                let right = Node {
                    column_gap: px(8),
                    align_items: AlignItems::Center,
                    ..default()
                };
                parts
                    .spawn((right, Pickable::IGNORE))
                    .with_children(|parts| {
                        if color.is_some() {
                            self.emblem(parts, color, 18.);
                        }
                        self.bold(parts, value, 15., WHITE);
                    });
            });
    }

    /// A player's name, and beside it their color, which another press changes.
    fn person(
        &self,
        parts: &mut Parts,
        label: &str,
        name: &str,
        editing: bool,
        color: Side,
        [rename, repaint]: [Choice; 2],
    ) {
        let row = Node {
            width: px(WIDE),
            max_width: percent_of(100.),
            column_gap: px(5),
            ..default()
        };
        let part = |grows: f32, editing: bool, choice: Choice| {
            let node = Node {
                flex_grow: grows,
                min_height: px(36),
                padding: UiRect::axes(px(12), px(6)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(ROUND)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(12),
                ..default()
            };
            (
                node,
                Button,
                ActivateOnPress,
                Hovered::default(),
                Does(Action::Choose(choice)),
                BackgroundColor(BUTTON),
                BorderColor::all(if editing { WARM } else { EDGE }),
            )
        };
        let name = match editing {
            true => format!("{name}_"),
            false => name.to_owned(),
        };
        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
            parts
                .spawn(part(1., editing, rename))
                .with_children(|parts| {
                    self.write(parts, label, 15., SOFT);
                    self.bold(parts, &name, 15., WHITE);
                });
            parts
                .spawn(part(0., false, repaint))
                .with_children(|parts| self.emblem(parts, Some(color), 20.));
        });
    }

    fn slider(&self, parts: &mut Parts, label: &str, percent: u32, choice: Choice) {
        let row = Node {
            width: px(WIDE),
            min_height: px(36),
            max_width: percent_of(100.),
            padding: UiRect::axes(px(12), px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        };
        // Wide enough to grab, with a thin line in the middle.
        let bar = Node {
            flex_grow: 1.,
            height: px(24),
            align_items: AlignItems::Center,
            ..default()
        };
        let part = |wide: Val, color: Color| {
            let node = Node {
                position_type: PositionType::Absolute,
                width: wide,
                height: px(6),
                border_radius: BorderRadius::all(px(ROUND)),
                ..default()
            };
            (node, BackgroundColor(color), Pickable::IGNORE)
        };
        let knob = Node {
            position_type: PositionType::Absolute,
            left: percent_of(percent as f32),
            margin: UiRect::left(px(-5)),
            width: px(10),
            height: px(20),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            ..default()
        };
        let small = |wide: f32| Node {
            width: px(wide),
            flex_shrink: 0.,
            ..default()
        };
        parts
            .spawn((
                row,
                Button,
                ActivateOnPress,
                Hovered::default(),
                Does(Action::Choose(choice)),
                BackgroundColor(BUTTON),
                BorderColor::all(EDGE),
            ))
            .with_children(|parts| {
                parts
                    .spawn((small(110.), Pickable::IGNORE))
                    .with_children(|parts| self.write(parts, label, 15., SOFT));
                parts
                    .spawn((bar, Bar(choice), Pickable::IGNORE))
                    .with_children(|parts| {
                        parts.spawn(part(percent_of(100.), OFF));
                        parts.spawn(part(percent_of(percent as f32), WARM));
                        let look = (BackgroundColor(WHITE), BorderColor::all(INK));
                        parts.spawn((knob, look, Pickable::IGNORE));
                    });
                parts
                    .spawn((small(46.), Pickable::IGNORE))
                    .with_children(|parts| self.bold(parts, &format!("{percent}%"), 15., WHITE));
            });
    }

    /// The key of a button, with the signs of a PlayStation drawn in the line.
    pub fn hint(&self, parts: &mut Parts, hint: &str, size: f32, color: Color) {
        let sign_at = |letter: char| Shape::ALL.iter().position(|it| it.sign() == letter);
        if !hint.contains(|letter| sign_at(letter).is_some()) {
            self.write(parts, hint, size, color);
            return;
        }
        let row = Node {
            align_items: AlignItems::Center,
            column_gap: px(2),
            ..default()
        };
        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
            for piece in hint.split_inclusive(|letter| sign_at(letter).is_some()) {
                let last = piece.chars().next_back().and_then(sign_at);
                let words = match last {
                    Some(index) => piece.trim_end_matches(Shape::ALL[index].sign()),
                    None => piece,
                };
                if !words.is_empty() {
                    self.write(parts, words, size, color);
                }
                if let Some(index) = last {
                    let node = Node {
                        width: px(size),
                        height: px(size),
                        ..default()
                    };
                    let picture = ImageNode::new(self.art.signs[index].clone()).with_color(color);
                    parts.spawn((picture, node, Pickable::IGNORE));
                }
            }
        });
    }

    pub fn button(&self, parts: &mut Parts, text: &str, action: Option<Action>, strong: bool) {
        let size = if strong { 18. } else { 14. };
        let node = Node {
            padding: UiRect::axes(px(size * 0.7), px(size * 0.42)),
            border: UiRect::new(px(4), px(1), px(1), px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            column_gap: px(8),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let (color, soft) = match (&action, strong) {
            (None, _) => (FAINT, FAINT),
            (_, true) => (INK, Color::srgb(0.3, 0.21, 0.05)),
            _ => (WHITE, SOFT),
        };
        let hint = action.and_then(|action| key(action, self.art.device));
        let label = |parts: &mut Parts| {
            self.stencil(parts, text, size, color);
            if let Some(hint) = hint {
                let hint = fill(&self.words.words.key_note, &[&hint]);
                self.hint(parts, &hint, size - 2., soft);
            }
        };
        match action {
            Some(action) => {
                let mut button = parts.spawn((
                    node,
                    Button,
                    ActivateOnPress,
                    Hovered::default(),
                    Does(action),
                    BackgroundColor(if strong { MAIN[0] } else { BUTTON }),
                    BorderColor::all(if strong { WHITE } else { WARM }),
                ));
                if strong {
                    button.insert(Main);
                }
                button.with_children(label);
            }
            None => {
                let still = (node, BackgroundColor(OFF), BorderColor::all(EDGE));
                parts.spawn(still).with_children(label);
            }
        }
    }

    /// A picture on its team's color.
    pub fn portrait(
        &self,
        parts: &mut Parts,
        picture: &Option<Handle<Image>>,
        side: Option<Side>,
        size: f32,
    ) {
        let color = side.map_or(Color::srgb(0.45, 0.46, 0.46), shade);
        let back = LinearGradient::to_bottom(vec![
            ColorStop::auto(color.mix(&Color::BLACK, 0.4)),
            ColorStop::auto(color.mix(&Color::BLACK, 0.05)),
        ]);
        let node = Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.,
            border_radius: BorderRadius::all(px(ROUND)),
            overflow: Overflow::clip(),
            ..default()
        };
        parts
            .spawn((node, BackgroundGradient::from(back), Pickable::IGNORE))
            .with_children(|parts| {
                if let Some(picture) = picture {
                    let whole = Node {
                        width: percent_of(100.),
                        height: percent_of(100.),
                        ..default()
                    };
                    let picture = ImageNode::new(picture.clone());
                    parts.spawn((picture, whole, Pickable::IGNORE));
                }
            });
    }

    /// A name with its value.
    fn pair(&self, parts: &mut Parts, name: &str, value: &str, size: f32) {
        let row = Node {
            column_gap: px(8),
            align_items: AlignItems::Baseline,
            ..default()
        };
        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
            self.write(parts, name, 13., SOFT);
            self.stencil(parts, value, size, WHITE);
        });
    }

    /// One thing that a unit or building can do, with a picture if there is one.
    fn offer(&self, parts: &mut Parts, offer: &Offer, tight: bool) {
        let sure = offer.asked;
        let node = Node {
            padding: UiRect::axes(px(7), px(if tight { 2 } else { 4 })),
            border: UiRect::new(px(4), px(1), px(1), px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            column_gap: px(7),
            align_items: AlignItems::Center,
            ..default()
        };
        let color = match (offer.fine, sure) {
            (false, _) => FAINT,
            (_, true) => INK,
            _ => WHITE,
        };
        let soft = match (offer.fine, sure) {
            (false, _) => FAINT,
            (_, true) => Color::srgb(0.3, 0.21, 0.05),
            _ => SOFT,
        };
        let mut button = parts.spawn((
            node,
            Button,
            ActivateOnPress,
            Hovered::default(),
            Does(Action::Do(offer.deed)),
            BackgroundColor(if sure { MAIN[0] } else { BUTTON }),
            BorderColor::all(match (offer.fine, sure) {
                (false, _) => FAINT,
                (_, true) => WHITE,
                _ => WARM,
            }),
        ));
        if sure {
            button.insert(Main);
        }
        button.with_children(|parts| {
            if let Some((picture, side)) = offer.picture.as_ref().filter(|_| !tight) {
                self.portrait(parts, picture, *side, 34.);
            }
            let column = Node {
                flex_direction: if tight {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: px(6),
                ..default()
            };
            parts
                .spawn((column, Pickable::IGNORE))
                .with_children(|parts| {
                    self.bold(parts, &offer.name, 14., color);
                    if !offer.note.is_empty() {
                        self.write(parts, &offer.note, 13., soft);
                    }
                });
            if let Some(key) = offer.key.filter(|_| !self.art.device.is_pad()) {
                let hint = fill(&self.words.words.key_note, &[&key]);
                self.write(parts, &hint, 12., soft);
            }
        });
    }

    /// How much health is left of the whole width.
    fn health_bar(&self, parts: &mut Parts, percent: u32, wide: Val, high: f32) {
        let frame = Node {
            width: wide,
            height: px(high),
            padding: UiRect::all(px(1)),
            ..default()
        };
        let back = BackgroundColor(Color::srgb(0.03, 0.035, 0.025));
        let fill = Node {
            width: percent_of(percent as f32),
            height: percent_of(100.),
            ..default()
        };
        parts.spawn((
            frame,
            back,
            Pickable::IGNORE,
            children![(
                fill,
                BackgroundColor(health_color(percent)),
                Pickable::IGNORE
            )],
        ));
    }

    /// One field of the table on a unit card.
    fn stat(&self, parts: &mut Parts, stat: &Stat, tight: bool) {
        let cell = Node {
            min_width: px(if tight { 60 } else { 96 }),
            flex_grow: 1.,
            flex_direction: if tight {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            align_items: if tight {
                AlignItems::Center
            } else {
                AlignItems::Start
            },
            column_gap: px(6),
            padding: UiRect::axes(px(if tight { 6 } else { 9 }), px(if tight { 0 } else { 3 })),
            border: UiRect::left(px(2)),
            ..default()
        };
        let edge = BorderColor::all(EDGE);
        parts
            .spawn((cell, BackgroundColor(BUTTON), edge, Pickable::IGNORE))
            .with_children(|parts| {
                self.write(parts, &stat.name, 12., SOFT);
                let row = Node {
                    column_gap: px(7),
                    align_items: AlignItems::Center,
                    ..default()
                };
                parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
                    self.bold(parts, &stat.value, if tight { 13. } else { 16. }, WHITE);
                    for index in 0..stat.pips.1.min(6) {
                        let left = index < stat.pips.0;
                        let pip = Node {
                            width: px(9),
                            height: px(9),
                            border: UiRect::all(px(1)),
                            ..default()
                        };
                        let color = if left { WARM } else { Color::NONE };
                        let edge = BorderColor::all(if left { WARM } else { FAINT });
                        parts.spawn((pip, BackgroundColor(color), edge, Pickable::IGNORE));
                    }
                });
            });
    }
}

/// A field with its name and value. AP also shows as marks, left and in all.
#[derive(Clone, Default, PartialEq)]
struct Stat {
    name: String,
    value: String,
    pips: (u32, u32),
}

/// A deed as the card shows it.
#[derive(Clone, PartialEq)]
struct Offer {
    deed: Deed,
    name: String,
    /// Its price, or what an order still needs.
    note: String,
    picture: Option<(Option<Handle<Image>>, Option<Side>)>,
    fine: bool,
    asked: bool,
    key: Option<usize>,
    /// What it does, in one sentence.
    about: String,
}

/// Warning stripes along the top and the bottom of a covered screen. They are the same for
/// everyone, so they say nothing about the match.
fn bands(parts: &mut Parts, art: &Art) {
    for top in [true, false] {
        let mut band = ImageNode::new(art.stripes.clone());
        band.image_mode = NodeImageMode::Tiled {
            tile_x: true,
            tile_y: false,
            stretch_value: 1.,
        };
        let node = Node {
            position_type: PositionType::Absolute,
            top: if top { px(0) } else { Val::Auto },
            bottom: if top { Val::Auto } else { px(0) },
            width: percent_of(100.),
            height: px(12),
            ..default()
        };
        parts.spawn((band, node, Pickable::IGNORE));
    }
}

fn stripes() -> Image {
    let side = 24;
    let paint = |index: usize| {
        let (x, y) = (index % side, index / side);
        let light = (x + y) % side < side / 2;
        if light {
            [236, 158, 33, 255]
        } else {
            [22, 20, 14, 255]
        }
    };
    Image::new(
        Extent3d {
            width: side as u32,
            height: side as u32 / 2,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        (0..side * side / 2).flat_map(paint).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Amber along the top, as on the menus.
fn trim() -> BorderColor {
    BorderColor {
        top: WARM,
        ..BorderColor::all(EDGE)
    }
}

/// Shorter and warmer as health falls. The number beside it says the same.
fn health_color(percent: u32) -> Color {
    match percent {
        61.. => Color::srgb(0.45, 0.78, 0.27),
        31..=60 => WARM,
        _ => Color::srgb(0.93, 0.27, 0.18),
    }
}

/// Whether little fits on the screen, such as with large text in a small window.
pub fn tight(window: &Window, scale: &UiScale) -> bool {
    window.height() / scale.0 < 480.
}

pub fn panel(column: bool) -> (Node, BackgroundColor, BorderColor) {
    (
        Node {
            padding: UiRect::axes(px(12), px(8)),
            border: UiRect::new(px(1), px(1), px(3), px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            flex_direction: if column {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            column_gap: px(8),
            row_gap: px(4),
            align_items: if column {
                AlignItems::FlexStart
            } else {
                AlignItems::Center
            },
            ..default()
        },
        BackgroundColor(PANEL),
        trim(),
    )
}

/// What a panel shows, and the device that its buttons name.
pub type Last<T> = Option<(T, Device)>;

/// Builds a panel again if what it shows has changed.
pub fn rebuild<T: PartialEq>(
    art: &Art,
    panels: &Query<(Entity, &Panel)>,
    commands: &mut Commands,
    which: Panel,
    last: &mut Last<T>,
    now: T,
    build: impl FnOnce(&mut Parts, &T),
) {
    let now = (now, art.device);
    if last.as_ref() == Some(&now) {
        return;
    }
    let Some((entity, _)) = panels.iter().find(|(_, panel)| **panel == which) else {
        return;
    };
    let mut panel = commands.entity(entity);
    panel.despawn_related::<Children>();
    panel.with_children(|parts| build(parts, &now.0));
    *last = Some(now);
}

fn side(info: &Match, player: Option<PlayerId>) -> Option<Side> {
    player.map(|player| info.players[player.index()].color)
}

#[derive(Clone, PartialEq)]
pub struct Stack {
    side: Option<Side>,
    first: Name,
    open: bool,
    members: Vec<Member>,
}

#[derive(Clone, PartialEq)]
struct Member {
    actor: Name,
    kind: Kind,
    chosen: bool,
    picture: Option<Handle<Image>>,
}

/// The timeline, from next to later (12.10).
pub fn top(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    settings: Res<Settings>,
    portraits: Res<Portraits>,
    mut last: Local<Last<(Vec<Stack>, f32, bool)>>,
) {
    let mut stacks = Vec::new();
    if let (Some(screen), Some(info)) = (&desk.screen, &desk.info) {
        let kind = |actor| {
            let own = screen.known.own.iter().map(|it| (it.actor, it.kind));
            let others = screen.known.others.iter().map(|it| (it.actor, it.kind));
            let next = screen
                .play
                .pieces
                .iter()
                .map(|(actor, it)| (*actor, it.kind));
            let mut all = own.chain(others).chain(next);
            all.find(|(it, _)| *it == actor).map(|(_, kind)| kind)
        };
        for (index, entries) in screen.forecast.stacks().enumerate() {
            let first = entries[0].actor;
            let playing = index == 0 && screen.known.turn.is_some() && !screen.watching();
            stacks.push(Stack {
                side: side(info, Some(entries[0].owner)),
                first,
                open: playing || screen.stack == Some(first),
                members: entries
                    .iter()
                    .filter_map(|entry| {
                        let chosen = screen.hand.selected == Some(entry.actor);
                        let kind = kind(entry.actor)?;
                        let side = side(info, Some(entry.owner));
                        Some(Member {
                            actor: entry.actor,
                            kind,
                            chosen,
                            picture: portraits.of(
                                kind,
                                side,
                                land_under(screen, entry.actor),
                                &info.data,
                            ),
                        })
                    })
                    .collect(),
            });
        }
    }
    let pen = Pen {
        art: &art,
        words: &words,
    };
    let width = window.width() / scale.0;
    let (left, right) = beside_timeline(width);
    let room = (width - left - right - 16.).min(width * 0.75);
    let now = (stacks, room, settings.portraits && !tight(&window, &scale));
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Top,
        &mut last,
        now,
        |parts, (stacks, room, pictures)| {
            if stacks.is_empty() {
                return;
            }
            let (mut node, back, edge) = panel(false);
            node.max_width = px(*room);
            node.flex_wrap = FlexWrap::Wrap;
            node.row_gap = px(6);
            parts.spawn((node, back, edge)).with_children(|parts| {
                for stack in stacks {
                    let color = stack.side.map_or(EDGE, shade);
                    parts
                        .spawn((
                            Node {
                                padding: UiRect::all(px(3)),
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(ROUND)),
                                column_gap: px(4),
                                align_items: AlignItems::Center,
                                row_gap: px(3),
                                flex_wrap: FlexWrap::Wrap,
                                max_width: px(*room - 26.),
                                ..default()
                            },
                            BorderColor::all(color),
                            BackgroundColor(OFF),
                        ))
                        .with_children(|parts| {
                            parts
                                .spawn((
                                    Button,
                                    ActivateOnPress,
                                    Hovered::default(),
                                    Does(Action::OpenStack(stack.first)),
                                    Node {
                                        column_gap: px(5),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(BUTTON),
                                ))
                                .with_children(|parts| {
                                    pen.emblem(parts, stack.side, 18.);
                                    let count = stack.members.len().to_string();
                                    pen.bold(parts, &count, 15., WHITE);
                                });
                            if !stack.open && *pictures {
                                for member in stack.members.iter().take(3) {
                                    pen.portrait(parts, &member.picture, stack.side, 26.);
                                }
                            }
                            for member in stack.members.iter().filter(|_| stack.open) {
                                let node = Node {
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: px(2),
                                    min_width: px(if *pictures { 58 } else { 0 }),
                                    padding: UiRect::axes(px(4), px(3)),
                                    border: UiRect::all(px(2)),
                                    border_radius: BorderRadius::all(px(ROUND)),
                                    ..default()
                                };
                                let entry = (
                                    node,
                                    Button,
                                    ActivateOnPress,
                                    Hovered::default(),
                                    Entry(member.actor),
                                    Does(Action::Select(member.actor)),
                                    BorderColor::all(if member.chosen { WARM } else { EDGE }),
                                    BackgroundColor(if member.chosen { OVER } else { BUTTON }),
                                );
                                parts.spawn(entry).with_children(|parts| {
                                    if *pictures {
                                        pen.portrait(parts, &member.picture, stack.side, 38.);
                                    }
                                    let name = kind_name(&words, member.kind);
                                    pen.write(
                                        parts,
                                        name,
                                        if *pictures { 12. } else { 14. },
                                        WHITE,
                                    );
                                });
                            }
                        });
                }
            });
        },
    );
}

#[derive(Clone, PartialEq)]
pub struct TimerPanel {
    state: String,
    time: String,
    running: bool,
    low: bool,
    ticks: Option<String>,
    alarm: Option<String>,
    /// Only where the window is too narrow for a panel of its own.
    purse: Option<[(String, String); 2]>,
}

pub fn timer(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut last: Local<Last<Option<TimerPanel>>>,
) {
    let text = &words.words;
    let narrow = window.width() / scale.0 < NARROW;
    let now = desk.screen.as_ref().map(|screen| {
        let mine = screen.known.turn.is_some() && !screen.watching();
        let seconds = desk.seconds();
        TimerPanel {
            state: match (mine, screen.catching_up()) {
                (true, _) => text.your_turn.clone(),
                (_, true) => text.since_title.clone(),
                _ => text.waiting.clone(),
            },
            time: match (mine, seconds) {
                (true, Some(left)) => format!("{}:{:02}", left / 60, left % 60),
                (true, None) => text.no_timer.clone(),
                (false, _) => String::new(),
            },
            running: desk.clock.is_some_and(|clock| clock.running),
            low: seconds.is_some_and(|left| left < 10),
            ticks: screen
                .forecast
                .ticks_left
                .map(|left| fill(&text.ticks_left, &[&left])),
            alarm: match (desk.lost, desk.away) {
                (true, _) => Some(text.host_lost.clone()),
                (_, true) => Some(text.connection_lost.clone()),
                _ => None,
            },
            purse: narrow.then(|| purse_of(&desk, &words)).flatten(),
        }
    });
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Timer,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            parts.spawn(panel(true)).with_children(|parts| {
                pen.stencil(parts, &now.state, 17., WARM);
                if !now.time.is_empty() {
                    let color = match (now.low, now.running) {
                        (true, _) => ALARM,
                        (_, true) => WHITE,
                        _ => SOFT,
                    };
                    pen.stencil(parts, &now.time, 26., color);
                }
                if let Some(ticks) = &now.ticks {
                    pen.write(parts, ticks, 14., SOFT);
                }
                for (name, value) in now.purse.iter().flatten() {
                    pen.pair(parts, name, value, 14.);
                }
                if let Some(alarm) = &now.alarm {
                    pen.bold(parts, alarm, 15., ALARM);
                }
                pen.button(parts, &text.menu, Some(Action::Menu), false);
                if art.device.is_pad() {
                    pen.button(parts, &text.to_buttons, Some(Action::Panels), false);
                }
            });
        },
    );
}

/// The player's answer to an open offer, whether the notices of the last turn are open, and all
/// notices with their place and alarm.
type Notices = (Option<bool>, bool, Vec<(String, Option<(f32, f32)>, bool)>);

/// The player's own money and supply, never anybody else's (12.27).
fn purse_of(desk: &Desk, words: &Words) -> Option<[(String, String); 2]> {
    let text = &words.words;
    let (screen, info) = (desk.screen.as_ref()?, desk.info.as_ref()?);
    let Supply {
        living,
        reserved,
        limit,
    } = supply(&info.data, &screen.known);
    let supply = match reserved {
        0 => fill(&text.supply_value, &[&living, &limit]),
        _ => fill(&text.supply_ordered, &[&living, &reserved, &limit]),
    };
    let money = screen.known.money.to_string();
    Some([(text.money.clone(), money), (text.supply.clone(), supply)])
}

pub fn purse(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut commands: Commands,
    mut last: Local<Last<Option<[(String, String); 2]>>>,
) {
    let wide = window.width() / scale.0 >= NARROW;
    let now = wide.then(|| purse_of(&desk, &words)).flatten();
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Purse,
        &mut last,
        now,
        |parts, now| {
            let Some(pairs) = now else {
                return;
            };
            parts.spawn(panel(true)).with_children(|parts| {
                for (name, value) in pairs {
                    pen.pair(parts, name, value, 18.);
                }
            });
        },
    );
}

pub fn notes(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Notices>>,
) {
    let screen = desk.screen.as_ref();
    let since = screen.is_some_and(|screen| screen.since_open);
    let notes: Vec<&Note> = match (screen, since) {
        (Some(screen), true) => screen.since.iter().collect(),
        (Some(screen), false) => screen.notes.iter().collect(),
        _ => Vec::new(),
    };
    let notes = notes.into_iter();
    let vote = screen.and_then(|screen| screen.known.draw.open);
    let now = (
        vote,
        since,
        notes
            .map(|note| (note.text.clone(), note.at, note.alarm))
            .collect(),
    );
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Notes,
        &mut last,
        now,
        |parts, (vote, since, notes)| {
            if let Some(agreed) = *vote {
                let text = &words.words;
                parts.spawn(panel(true)).with_children(|parts| {
                    pen.stencil(parts, &text.vote_title, 15., WARM);
                    let row = Node {
                        column_gap: px(6),
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
                        if agreed {
                            pen.bold(parts, &text.vote_agreed, 14., WHITE);
                            let back = Some(Action::Vote(false));
                            pen.button(parts, &text.vote_take_back, back, false);
                        } else {
                            let yes = Some(Action::Vote(true));
                            pen.button(parts, &text.vote_yes, yes, false);
                            let no = Some(Action::Vote(false));
                            pen.button(parts, &text.vote_no, no, false);
                        }
                    });
                });
            }
            if *since {
                let (mut head, back, edge) = panel(false);
                head.column_gap = px(12);
                parts.spawn((head, back, edge)).with_children(|parts| {
                    pen.stencil(parts, &words.words.since_title, 15., WARM);
                    let close = Some(Action::CloseSince);
                    pen.button(parts, &words.words.close, close, false);
                });
            }
            for (said, at, alarm) in notes {
                let (mut node, back, _) = panel(false);
                node.padding = UiRect::axes(px(10), px(5));
                node.border = UiRect::new(px(4), px(1), px(1), px(1));
                let edge = BorderColor::all(if *alarm { ALARM } else { EDGE });
                let mut note = parts.spawn((node, back, edge));
                if let Some((x, y)) = at {
                    note.insert((
                        Button,
                        ActivateOnPress,
                        Hovered::default(),
                        Does(Action::Look(*x, *y)),
                    ));
                }
                let color = if *alarm { ALARM } else { WHITE };
                note.with_children(|parts| pen.write(parts, said, 14., color));
            }
        },
    );
}

#[derive(Clone, Default, PartialEq)]
pub struct Card {
    side: Option<Side>,
    title: String,
    owner: String,
    picture: Option<Handle<Image>>,
    /// In percent.
    health: Option<u32>,
    stats: Vec<Stat>,
    /// What the land does for whoever stands on it.
    land: Vec<Stat>,
    /// What is special about it now.
    lines: Vec<String>,
    /// The preview, with whether each line needs attention.
    preview: Vec<(String, bool)>,
    /// Width there is for it, and whether it has to stay low.
    room: f32,
    tight: bool,
    /// What it can do besides moving and attacking, and a producer's orders.
    offers: Vec<Offer>,
    makes: bool,
    queue: Vec<Offer>,
    /// Where new units come out.
    exit: Option<String>,
    /// Whether the pointed tile allows something else as well.
    turn: bool,
    /// About the offer in question, and whether it waits for a second press.
    about: Option<(String, bool)>,
    rest: Option<bool>,
    /// Continue or Skip, and whether it can be pressed yet.
    go_on: Option<(bool, bool)>,
    /// How fast it is watched.
    speed: Option<Speed>,
    /// Only for a gamepad, where the tile cursor stays while the button is reached.
    waypoint: bool,
}

fn points(value: Quarters) -> String {
    let (whole, part) = (value.quarters() / 4, value.quarters() % 4);
    match part {
        0 => whole.to_string(),
        2 => format!("{whole}.5"),
        part => format!("{whole}.{}", part * 25),
    }
}

/// Health in percent of a unit in sight now. Fog hides it, also what it was when last seen (12.26).
fn seen_health(screen: &Screen, data: &Data, actor: Name) -> Option<u32> {
    let mut own = screen.known.own.iter();
    let mut others = screen.known.others.iter();
    let (kind, health) = match own.find(|it| it.actor == actor) {
        Some(own) => (own.kind, own.health),
        None => {
            let other = others.find(|it| it.actor == actor && it.in_sight)?;
            (other.kind, other.health)
        }
    };
    Some(percent(health?, full_health(data, kind)?))
}

/// Cost to enter for this class and its cover there, or nothing for whatever flies or swims.
fn land_values(
    class: MovementClass,
    values: &TerrainValues,
) -> Option<(Option<Quarters>, Shelter)> {
    match class {
        MovementClass::Foot => Some((values.foot, values.foot_cover)),
        MovementClass::Wheeled => Some((values.wheeled, values.other_cover)),
        MovementClass::Tracked => Some((values.tracked, values.other_cover)),
        MovementClass::Air | MovementClass::Sea => None,
    }
}

/// The land under a unit and what it does for it, all of it from the rules' own values.
fn land_stats(class: MovementClass, values: &TerrainValues, words: &Words) -> Vec<Stat> {
    let text = &words.words;
    let Some((cost, cover)) = land_values(class, values) else {
        return Vec::new();
    };
    let stat = |name: &str, value: String| Stat {
        name: name.to_owned(),
        value,
        ..Stat::default()
    };
    let land = words.names.terrain[values.terrain as usize].clone();
    let shares = fill(&text.cover_value, &[&cover.direct, &cover.indirect]);
    let mut stats = vec![stat(&text.land, land), stat(&text.cover, shares)];
    stats.extend(cost.map(|cost| stat(&text.entry, points(cost))));
    stats
}

fn card_of(
    screen: &Screen,
    info: &Match,
    words: &Words,
    portraits: &Portraits,
    pointed: Option<Name>,
) -> Card {
    let text = &words.words;
    let data = &info.data;
    let view = &screen.known;
    let mut card = Card {
        go_on: match screen.play.pause() {
            Some(left) => Some((true, left <= PAUSE - PAUSE_BUTTON)),
            None if screen.watching() && !screen.play.done() => Some((false, true)),
            None => None,
        },
        ..Card::default()
    };
    // The mouse still rests on the entry that was just pressed.
    let pointed = pointed.filter(|actor| Some(*actor) != screen.hand.selected);
    let Some(actor) = pointed.or(screen.hand.selected) else {
        return card;
    };
    let entry = screen
        .forecast
        .entries
        .iter()
        .find(|entry| entry.actor == actor);
    let stat = |name: &str, value: String| Stat {
        name: name.to_owned(),
        value,
        ..Stat::default()
    };
    let (mut lines, mut stats) = (Vec::new(), Vec::new());
    let (kind, owner);
    if let Some(own) = view.own.iter().find(|own| own.actor == actor) {
        (kind, owner) = (own.kind, Some(view.you));
        if let (Some(member), Kind::Unit(unit)) = (own.activation, own.kind) {
            let unit = data.unit_values(unit);
            stats.push(Stat {
                pips: (member.ap, unit.ap),
                ..stat(&text.ap, fill(&text.of, &[&member.ap, &unit.ap]))
            });
            let left = unit
                .movement
                .quarters()
                .saturating_sub(member.used.quarters());
            let left = points(Quarters::from_quarters(left));
            let left = fill(&text.of, &[&left, &points(unit.movement)]);
            stats.push(stat(&text.points, left));
            let state = if member.opening == Opening::Skipped {
                Some(&text.skipped)
            } else if member.attacked {
                Some(&text.attacked)
            } else if member.ap == 0 {
                Some(&text.out_of_ap)
            } else {
                None
            };
            lines.extend(state.cloned());
        }
        if own.rest {
            lines.push(text.resting.clone());
        }
        let half = match own.job {
            Some(Job::Capture(_)) => Some(&text.capture_half),
            Some(_) => Some(&text.half_done),
            None => None,
        };
        // Once the second half is ordered, this no longer applies.
        if let Some(half) = half
            && own.activation.is_none_or(|member| member.ap > 0)
        {
            lines.push(half.clone());
        }
        if !own.aboard.is_empty() {
            let names = own.aboard.iter().map(|it| {
                let full = data.unit_values(it.unit).health;
                let name = &words.names.units[it.unit.0];
                format!("{name} {}%", percent(it.health, full))
            });
            let names: Vec<String> = names.collect();
            lines.push(fill(&text.aboard, &[&names.join(", ")]));
        }
        lines.extend(place_line(data, own.placed(), text).cloned());
        lines.extend(own.landed.then(|| text.just_landed.clone()));
        lines.extend(own.claims.then(|| text.claims_well.clone()));
        lines.extend(own.advanced.then(|| text.advanced.clone()));
        lines.extend(is_former_hq(view, own).then(|| text.former_hq.clone()));
        let mut frozen = screen.forecast.frozen.iter();
        if let Some((_, left)) = frozen.find(|(it, _)| *it == actor) {
            lines.push(fill(&text.frozen, &[left]));
        } else if own.suspended {
            lines.push(text.occupied.clone());
        }
        if screen.ready() && own.activation.is_some() && own.kind.is_unit() {
            card.rest = Some(own.rest);
        }
        if screen.ready() && pointed.is_none() {
            offer(&mut card, own, screen, info, words, portraits);
        }
        // Everyone else's orders stay unknown.
        if card.queue.is_empty() {
            for (index, order) in own.orders.iter().enumerate() {
                let name = &words.names.units[order.unit.0];
                lines.push(format!("{name}: {}", order_state(index, order, words)));
            }
        }
    } else if let Some(other) = view.others.iter().find(|other| other.actor == actor) {
        (kind, owner) = (other.kind, other.owner);
        if !other.in_sight {
            lines.push(text.last_seen.clone());
        }
        lines.extend(place_line(data, other.placed(), text).cloned());
        lines.extend(other.working.then(|| text.at_work.clone()));
        lines.extend(other.claims.then(|| text.claims_well.clone()));
        lines.extend(other.advanced.then(|| text.advanced.clone()));
    } else {
        return card;
    }
    if let Some(entry) = entry {
        stats.push(stat(&text.speed, entry.speed.to_string()));
        stats.push(stat(&text.remaining, entry.remaining.to_string()));
    }
    if let Kind::Unit(unit) = kind {
        let unit = data.unit_values(unit);
        stats.push(stat(&text.sight, unit.sight.to_string()));
        for &weapon in &unit.weapons {
            let weapon = data.weapon(weapon);
            let name = &words.names.damage_types[weapon.damage_type.0];
            let range = fill(&text.span, &[&weapon.range.min, &weapon.range.max]);
            stats.push(stat(&fill(&text.weapon_range, &[name]), range));
        }
    }
    let own = view.own.iter().find(|own| own.actor == actor);
    let other = view.others.iter().find(|other| other.actor == actor);
    let tile = own.map(|own| own.tile).or(other.map(|other| other.tile));
    let ground = tile.and_then(|tile| view.board.terrain(tile));
    if let (Kind::Unit(unit), Some(ground)) = (kind, ground) {
        let (class, values) = (data.unit_values(unit).class, data.terrain(ground));
        card.land = land_stats(class, values, words);
        if values.conceals && !card.land.is_empty() {
            lines.push(text.hidden.clone());
        }
    }
    card.health = seen_health(screen, data, actor);
    card.picture = portraits.of(kind, side(info, owner), land_under(screen, actor), data);
    card.side = side(info, owner);
    card.title = kind_name(words, kind).to_owned();
    card.owner = owner.map_or(text.neutral.clone(), |owner| {
        info.players[owner.index()].name.clone()
    });
    (card.lines, card.stats) = (lines, stats);
    if screen.ready() && pointed.is_none() {
        card.preview = preview_lines(screen, data, words);
        card.turn = screen.hand.options(data, view).len() > 1;
        let found = screen.hand.preview(data, view);
        card.waypoint = matches!(found, Some(Preview::Move(_)));
    }
    card
}

/// What is special about where a unit is.
fn place_line<'a>(data: &Data, it: Placed, text: &'a crate::text::Words) -> Option<&'a String> {
    let class = data.unit_values(it.kind.unit()?).class;
    Some(match (it.spot.layer, class) {
        (Layer::Submerged, _) => &text.state_submerged,
        (Layer::Aboard, _) => &text.state_aboard,
        (Layer::Ground, MovementClass::Air) => &text.state_parked,
        (Layer::Ground, MovementClass::Sea) => &text.state_beached,
        _ => return None,
    })
}

/// What an order waits for.
fn order_state(index: usize, order: &Undelivered, words: &Words) -> String {
    let text = &words.words;
    match (index, order.left) {
        (0, 0) => text.order_done.clone(),
        (0, left) => fill(&text.order_left, &[&left]),
        _ => text.order_waits.clone(),
    }
}

/// Puts everything the actor can do on its card.
fn offer(
    card: &mut Card,
    own: &Own,
    screen: &Screen,
    info: &Match,
    words: &Words,
    portraits: &Portraits,
) {
    let text = &words.words;
    let (view, data) = (&screen.known, &info.data);
    let mine = side(info, Some(view.you));
    let picture = |kind| {
        let picture = portraits.of(kind, mine, Terrain::Plains, data);
        Some((picture, mine))
    };
    let name_of = |actor: Name| {
        let mut own = view.own.iter();
        let mut others = view.others.iter();
        let kind = own.find(|it| it.actor == actor).map(|it| it.kind);
        kind.or_else(|| others.find(|it| it.actor == actor).map(|it| it.kind))
            .map_or("", |kind| kind_name(words, kind))
    };
    for (index, (deed, block)) in deeds(data, view, own).into_iter().enumerate() {
        let (mut note, mut shot) = (String::new(), None);
        let (name, about) = match deed {
            Deed::Work(job) => {
                let paid = finishes(view, own, job);
                let (name, about) = match job {
                    Job::Capture(_) => (text.capture.clone(), text.about_capture.clone()),
                    Job::Build(building) => {
                        let kind = Kind::Building(building);
                        shot = picture(kind);
                        let name = kind_name(words, kind);
                        let price = data.building(building).price.unwrap_or(0);
                        if !paid {
                            note = price.to_string();
                        }
                        let about = fill(&text.about_build, &[&name, &price]);
                        (fill(&text.deed_build, &[&name]), about)
                    }
                    Job::Clear => (text.deed_clear.clone(), text.about_clear.clone()),
                    Job::Demolish(building) => (
                        fill(&text.deed_demolish, &[&name_of(building)]),
                        text.about_demolish.clone(),
                    ),
                };
                match paid {
                    true => {
                        note = text.deed_finish.clone();
                        (name, text.about_paid.clone())
                    }
                    false => (name, about),
                }
            }
            Deed::Claim => {
                let pay = data.match_values.oil_well_income;
                (text.deed_claim.clone(), fill(&text.about_claim, &[&pay]))
            }
            Deed::Repair(target) => {
                let name = name_of(target);
                let mut all = view.own.iter();
                let hurt = all.find(|it| it.actor == target);
                let missing = hurt.and_then(|it| Some(full_health(data, it.kind)? - it.health?));
                let ap = own.activation.map_or(0, |member| member.ap);
                let gain = repair_amount(data, ap).min(missing.unwrap_or(0));
                note = format!("+{gain}");
                (
                    fill(&text.deed_repair, &[&name]),
                    fill(&text.about_repair, &[&gain, &name]),
                )
            }
            Deed::Make(unit) => {
                let values = data.unit_values(unit);
                let name = &words.names.units[unit.0];
                let building = own.kind.building().expect("only buildings make units");
                let ticks = build_ticks(data, building, unit);
                shot = picture(Kind::Unit(unit));
                note = values.price.to_string();
                let said: [&dyn std::fmt::Display; 4] =
                    [name, &values.price, &values.supply, &ticks];
                (name.clone(), fill(&text.about_make, &said))
            }
            Deed::Cancel(number) => {
                let place = own.orders.iter().position(|order| order.number == number);
                let place = place.expect("only its own orders");
                let order = &own.orders[place];
                note = order_state(place, order, words);
                shot = picture(Kind::Unit(order.unit));
                let name = &words.names.units[order.unit.0];
                let price = data.unit_values(order.unit).price;
                (
                    fill(&text.deed_cancel, &[name]),
                    fill(&text.about_cancel, &[&price]),
                )
            }
            Deed::Upgrade => {
                let price = data.match_values.upgrade_price;
                note = price.to_string();
                (
                    text.deed_upgrade.clone(),
                    fill(&text.about_upgrade, &[&price]),
                )
            }
            Deed::Board { passenger, craft } => {
                let gets_on = passenger == own.actor;
                let name = name_of(if gets_on { craft } else { passenger });
                let said = if gets_on {
                    &text.deed_board
                } else {
                    &text.deed_pick_up
                };
                let other = if gets_on { craft } else { passenger };
                let mut all = view.own.iter();
                shot = all
                    .find(|it| it.actor == other)
                    .and_then(|it| picture(it.kind));
                (fill(said, &[&name]), text.about_board.clone())
            }
            Deed::Unload(passenger, _) => {
                let mut aboard = own.aboard.iter();
                let rider = aboard.find(|it| it.actor == passenger);
                let rider = rider.expect("only its own passengers");
                let name = &words.names.units[rider.unit.0];
                shot = picture(Kind::Unit(rider.unit));
                let left = rider.left;
                (
                    fill(&text.deed_unload, &[name]),
                    fill(&text.about_unload, &[&left]),
                )
            }
            Deed::Land(at) => {
                let mut all = view.own.iter().filter(|it| it.tile == at);
                let place = all.find(|it| {
                    let ship = it.kind.unit().map(|unit| data.unit_values(unit).hangar());
                    it.kind.is_building() || ship.is_some_and(|room| room > 0)
                });
                let name = place.map_or("", |it| kind_name(words, it.kind));
                shot = place.and_then(|it| picture(it.kind));
                (fill(&text.deed_land, &[&name]), text.about_land.clone())
            }
            Deed::Dive => {
                let cost = data.match_values.dive_ap;
                (text.deed_dive.clone(), fill(&text.about_dive, &[&cost]))
            }
            Deed::Surface => {
                let cost = data.match_values.surface_ap;
                (
                    text.deed_surface.clone(),
                    fill(&text.about_surface, &[&cost]),
                )
            }
            Deed::Scan if own.kind.is_unit() => {
                let values = &data.match_values;
                let said: [&dyn std::fmt::Display; 2] = [&values.sonar_ap, &values.sonar_radius];
                (text.deed_sonar.clone(), fill(&text.about_sonar, &said))
            }
            Deed::Scan => {
                let radius = data.match_values.radar_radius;
                (text.deed_scan.clone(), fill(&text.about_scan, &[&radius]))
            }
        };
        let about = match block.and_then(|why| crate::desk::why(words, why)) {
            Some(why) => format!("{about} ({why})"),
            None => about,
        };
        let offer = Offer {
            deed,
            name,
            note,
            picture: shot,
            fine: block.is_none(),
            asked: screen.hand.asked == Some(deed),
            key: (index < 9).then_some(index + 1),
            about,
        };
        match deed {
            Deed::Cancel(_) => card.queue.push(offer),
            _ => card.offers.push(offer),
        }
    }
    card.makes = card
        .offers
        .iter()
        .any(|it| matches!(it.deed, Deed::Make(_)));
    if card.makes {
        card.exit = Some(match screen.hand.exit {
            None => text.exit_any.clone(),
            Some(side) => {
                let name = match side {
                    Direction::North => &text.edit_north,
                    Direction::East => &text.edit_east,
                    Direction::South => &text.edit_south,
                    Direction::West => &text.edit_west,
                };
                fill(&text.exit_to, &[name])
            }
        });
    }
}

/// How many hits of one blast are listed.
const BLAST_LINES: usize = 4;

fn preview_lines(screen: &Screen, data: &Data, words: &Words) -> Vec<(String, bool)> {
    let text = &words.words;
    let view = &screen.known;
    let Some(preview) = screen.hand.preview(data, view) else {
        return Vec::new();
    };
    let refused = |reason: &str| vec![(fill(&text.cannot_attack, &[&reason]), true)];
    match preview {
        Preview::Move(found) => {
            let left = points(found.points_left);
            let values: [&dyn std::fmt::Display; 4] =
                [&found.ap_cost, &found.ap_left, &left, &found.delay];
            let mut lines = vec![(fill(&text.move_preview, &values), false)];
            let class = screen.hand.own(view).and_then(|own| match own.kind {
                Kind::Unit(unit) => Some(data.unit_values(unit).class),
                Kind::Building(_) => None,
            });
            let end = found.route.last().and_then(|&end| view.board.terrain(end));
            if let (Some(class), Some(end)) = (class, end) {
                let values = data.terrain(end);
                if let Some((_, cover)) = land_values(class, values) {
                    let name = &words.names.terrain[end as usize];
                    let said: [&dyn std::fmt::Display; 3] = [name, &cover.direct, &cover.indirect];
                    let none = cover.direct == 0 && cover.indirect == 0;
                    let line = if none {
                        fill(&text.move_open, &[name])
                    } else {
                        fill(&text.move_land, &said)
                    };
                    lines.push((line, false));
                    if values.conceals {
                        lines.push((text.move_hidden.clone(), false));
                    }
                }
            }
            if !found.in_range.is_empty() {
                let names: Vec<&str> = found
                    .in_range
                    .iter()
                    .filter_map(|actor| view.others.iter().find(|it| it.actor == *actor))
                    .map(|other| kind_name(words, other.kind))
                    .collect();
                lines.push((fill(&text.move_targets, &[&names.join(", ")]), false));
            }
            if found.old_information {
                lines.push((text.old_information.clone(), true));
            }
            lines
        }
        Preview::NoMove(why) => {
            let why = match why {
                RouteError::TooFar => &text.route_far,
                RouteError::StopTaken => &text.route_taken,
                _ => &text.route_blocked,
            };
            vec![(why.clone(), true)]
        }
        Preview::Attack(target, found) => {
            let best = found;
            let mut lines = Vec::new();
            if let Some(own) = screen.hand.own(view)
                && let Kind::Unit(unit) = own.kind
            {
                let weapon = data.weapon(data.unit_values(unit).weapons[best.weapon]);
                let name = &words.names.damage_types[weapon.damage_type.0];
                let (before, after) = (
                    percent(best.before, best.full),
                    percent(best.after, best.full),
                );
                let values: [&dyn std::fmt::Display; 4] = [name, &before, &after, &best.damage];
                lines.push((fill(&text.attack_preview, &values), false));
            }
            if best.after == 0 {
                lines.push((text.destroys.clone(), true));
            }
            if screen.hand.held == Some(Aim::At(target, best.weapon)) {
                lines.push((text.press_again.clone(), true));
            }
            lines
        }
        Preview::Blast { weapon, at, hits } => {
            let mut lines = Vec::new();
            let kind = screen.hand.own(view).map(|own| own.kind);
            if let Some(Kind::Unit(unit)) = kind {
                let values = data.weapon(data.unit_values(unit).weapons[weapon]);
                let name = &words.names.damage_types[values.damage_type.0];
                lines.push((
                    match values.blast {
                        Some(radius @ 1..) => fill(&text.blast_area, &[name, &radius]),
                        _ => fill(&text.blast_point, &[name]),
                    },
                    false,
                ));
            }
            if screen.hand.held == Some(Aim::Ground(at, weapon)) {
                lines.push((text.press_again.clone(), true));
            }
            // Harm to your own side comes first and stands out.
            let mut hits = hits;
            hits.sort_by_key(|hit| (!hit.own, std::cmp::Reverse(hit.damage)));
            for hit in hits.iter().take(BLAST_LINES) {
                let mine = view.own.iter().map(|own| (own.actor, own.kind));
                let others = view.others.iter().map(|other| (other.actor, other.kind));
                let Some((_, kind)) = mine.chain(others).find(|it| it.0 == hit.target) else {
                    continue;
                };
                let (before, after) = (percent(hit.before, hit.full), percent(hit.after, hit.full));
                let said = if hit.own {
                    &text.blast_own
                } else {
                    &text.blast_hit
                };
                let line = fill(said, &[&kind_name(words, kind), &before, &after]);
                lines.push((line, hit.own));
            }
            if hits.len() > BLAST_LINES {
                lines.push((
                    fill(&text.blast_more, &[&(hits.len() - BLAST_LINES)]),
                    false,
                ));
            }
            if hits.is_empty() {
                lines.push((text.blast_nobody.clone(), false));
            }
            lines
        }
        Preview::Unload(passenger, at) => {
            let mut aboard = view.own.iter().flat_map(|own| &own.aboard);
            let unit = aboard.find(|it| it.actor == passenger).map(|it| it.unit);
            let name = unit.map_or("", |unit| &words.names.units[unit.0]);
            let mut lines = vec![(fill(&text.unload_preview, &[&name]), false)];
            if screen.hand.held == Some(Aim::Off(at, passenger)) {
                lines.push((text.press_again_here.clone(), true));
            }
            lines
        }
        Preview::Land(at) => {
            let mut all = view.own.iter().filter(|it| it.tile == at);
            let place = all.find(|it| {
                let ship = it.kind.unit().map(|unit| data.unit_values(unit).hangar());
                it.kind.is_building() || ship.is_some_and(|room| room > 0)
            });
            let name = place.map_or("", |it| kind_name(words, it.kind));
            let mut lines = vec![(fill(&text.land_preview, &[&name]), false)];
            if screen.hand.held == Some(Aim::Land(at)) {
                lines.push((text.press_again_here.clone(), true));
            }
            lines
        }
        Preview::Select(actor) => {
            // Alone it goes without saying.
            if screen.hand.options(data, view).len() < 2 {
                return Vec::new();
            }
            let mut all = view.own.iter();
            let name = all.find(|it| it.actor == actor);
            let name = name.map_or("", |it| kind_name(words, it.kind));
            vec![(fill(&text.select_preview, &[&name]), false)]
        }
        Preview::NoAttack(_, why) => refused(match why {
            NoAttack::Unarmed => &text.limit_unarmed,
            NoAttack::Indestructible => &text.limit_hq,
            NoAttack::NotInSight => &text.limit_sight,
            NoAttack::Limit(AttackLimit::OutOfRange) => &text.limit_range,
            NoAttack::Limit(AttackLimit::Blocked) => &text.limit_blocked,
            NoAttack::Limit(AttackLimit::WrongTarget | AttackLimit::Area | AttackLimit::NoArea) => {
                &text.limit_target
            }
            NoAttack::Limit(AttackLimit::Immune) => &text.limit_immune,
            NoAttack::Limit(AttackLimit::Parked) => &text.limit_parked,
        }),
        // The card says so already.
        Preview::Finished => Vec::new(),
    }
}

pub fn card(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    entries: Query<(&Entry, &Hovered)>,
    buttons: Query<(&Does, &Hovered)>,
    focus: Res<Focus>,
    settings: Res<Settings>,
    portraits: Res<Portraits>,
    mut commands: Commands,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut last: Local<Last<Card>>,
) {
    // Whatever a mouse shows by pointing, the focus shows as well.
    let focused = match focus.at {
        Some(Action::Select(actor)) => Some(actor),
        _ => None,
    };
    let hovered = entries.iter().find(|(_, hovered)| hovered.0);
    let pointed = hovered.map(|(entry, _)| entry.0).or(focused);
    let mut now = match (&desk.screen, &desk.info) {
        (Some(screen), Some(info)) => card_of(screen, info, &words, &portraits, pointed),
        _ => Card::default(),
    };
    let width = window.width() / scale.0;
    let (left, right, _) = beside(width);
    now.room = width - left - right;
    now.tight = tight(&window, &scale);
    now.speed = matches!(now.go_on, Some((false, _))).then_some(settings.speed);
    now.waypoint &= art.device.is_pad();
    // The land gives way to what can be done.
    if now.tight && !(now.preview.is_empty() && now.offers.is_empty()) {
        now.land.clear();
        now.stats.truncate(3);
    }
    let over = buttons.iter().find(|(does, hovered)| {
        // Whatever a mouse shows by pointing, the focus shows as well.
        hovered.0 || focus.at == Some(does.0)
    });
    let over = over.map(|(does, _)| does.0);
    let offers = now.offers.iter().chain(&now.queue);
    let asked = offers.clone().find(|offer| offer.asked);
    let read = offers.clone().find(|it| over == Some(Action::Do(it.deed)));
    now.about = match (asked, read) {
        (Some(asked), _) => Some((fill(&words.words.press_sure, &[&asked.about]), true)),
        (None, Some(read)) => Some((read.about.clone(), false)),
        _ => None,
    };
    let text = &words.words;
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Card,
        &mut last,
        now,
        |parts, now| {
            let column = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                max_width: px(now.room),
                ..default()
            };
            parts
                .spawn((column, Pickable::IGNORE))
                .with_children(|parts| {
                    if let Some((paused, can)) = now.go_on {
                        let label = if paused { &text.go_on } else { &text.skip };
                        let row = Node {
                            column_gap: px(8),
                            align_items: AlignItems::Center,
                            ..default()
                        };
                        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
                            pen.button(parts, label, can.then_some(Action::GoOn), true);
                            if let Some(speed) = now.speed {
                                let label = fill(&text.speed_button, &[&speed_name(speed, &words)]);
                                pen.button(parts, &label, Some(Action::Speed), false);
                            }
                        });
                    }
                    if now.title.is_empty() {
                        return;
                    }
                    if !now.preview.is_empty() {
                        parts.spawn(panel(true)).with_children(|parts| {
                            for (line, strong) in &now.preview {
                                pen.bold(parts, line, 15., if *strong { WARM } else { WHITE });
                            }
                        });
                    }
                    if !now.offers.is_empty() || !now.queue.is_empty() {
                        parts.spawn(panel(true)).with_children(|parts| {
                            let row = Node {
                                column_gap: px(6),
                                row_gap: px(5),
                                flex_wrap: FlexWrap::Wrap,
                                align_items: AlignItems::Center,
                                ..default()
                            };
                            if let Some((about, sure)) = &now.about {
                                pen.bold(parts, about, 14., if *sure { WARM } else { WHITE });
                            }
                            let title = if now.makes {
                                &text.deeds_make
                            } else {
                                &text.deeds_work
                            };
                            for (title, offers) in [(title, &now.offers), (&text.queue, &now.queue)]
                            {
                                if offers.is_empty() {
                                    continue;
                                }
                                let line = parts.spawn((row.clone(), Pickable::IGNORE));
                                { line }.with_children(|parts| {
                                    pen.stencil(parts, title, 14., SOFT);
                                    for offer in offers {
                                        pen.offer(parts, offer, now.tight);
                                    }
                                    if let Some(exit) =
                                        now.exit.as_ref().filter(|_| title == &text.deeds_make)
                                    {
                                        let next = Some(Action::Waypoint);
                                        pen.button(parts, exit, next, false);
                                    }
                                });
                            }
                        });
                    }
                    let (mut node, back, edge) = panel(false);
                    node.column_gap = px(14);
                    parts.spawn((node, back, edge)).with_children(|parts| {
                        // Narrow windows need the room for the numbers.
                        let wide = now.room > 620. && !now.tight;
                        if wide {
                            pen.portrait(parts, &now.picture, now.side, 92.);
                        }
                        let middle = Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(5),
                            // The picture, the buttons and the gaps need the rest.
                            width: px((now.room - if wide { 290. } else { 170. }).clamp(200., 440.)),
                            ..default()
                        };
                        parts.spawn((middle, Pickable::IGNORE)).with_children(|parts| {
                            let row = Node {
                                column_gap: px(8),
                                align_items: AlignItems::Center,
                                ..default()
                            };
                            let head = Node {
                                flex_wrap: FlexWrap::Wrap,
                                ..row.clone()
                            };
                            parts.spawn((head, Pickable::IGNORE)).with_children(|parts| {
                                pen.emblem(parts, now.side, 20.);
                                pen.stencil(parts, &now.title, 20., WHITE);
                                pen.write(parts, &now.owner, 13., SOFT);
                                for line in &now.lines {
                                    pen.bold(parts, line, 14., WARM);
                                }
                            });
                            if let Some(health) = now.health {
                                parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
                                    pen.write(parts, &text.health, 13., SOFT);
                                    let rest = Node {
                                        flex_grow: 1.,
                                        ..default()
                                    };
                                    parts.spawn((rest, Pickable::IGNORE)).with_children(|parts| {
                                        pen.health_bar(parts, health, percent_of(100.), 12.);
                                    });
                                    pen.bold(parts, &format!("{health}%"), 15., WHITE);
                                });
                            }
                            let table = Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: px(3),
                                row_gap: px(3),
                                ..default()
                            };
                            parts.spawn((table, Pickable::IGNORE)).with_children(|parts| {
                                for stat in &now.stats {
                                    pen.stat(parts, stat, now.tight);
                                }
                            });
                            if !now.land.is_empty() {
                                let strip = Node {
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: px(3),
                                    row_gap: px(1),
                                    border: UiRect::top(px(1)),
                                    padding: UiRect::top(px(3)),
                                    ..default()
                                };
                                let edge = BorderColor::all(WARM);
                                let mut strip = parts.spawn((strip, edge, Pickable::IGNORE));
                                strip.with_children(|parts| {
                                    for stat in &now.land {
                                        pen.stat(parts, stat, true);
                                    }
                                });
                            }
                        });
                        if now.waypoint {
                            pen.button(parts, &text.waypoint, Some(Action::Waypoint), false);
                        }
                        if now.turn {
                            pen.button(parts, &text.turn_target, Some(Action::Turn), false);
                        }
                        if let Some(rests) = now.rest {
                            let label = if rests { &text.wake } else { &text.rest };
                            pen.button(parts, label, Some(Action::Rest), false);
                        }
                    });
                });
        },
    );
}

#[derive(Clone, PartialEq)]
pub struct Corner {
    /// Whether anything can be undone, whether there are actions, and the opened list.
    undo: bool,
    any: bool,
    list: Vec<(rules::command::ActionNumber, String, bool)>,
    next: bool,
    end: String,
}

pub fn corner(
    desk: Res<Desk>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<Corner>>>,
) {
    let text = &words.words;
    let now = match (&desk.screen, &desk.info) {
        (Some(screen), Some(info)) if screen.known.turn.is_some() && !screen.watching() => {
            Some(corner_of(screen, &info.data, &words))
        }
        _ => None,
    };
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Corner,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            if !now.list.is_empty() {
                parts.spawn(panel(true)).with_children(|parts| {
                    pen.stencil(parts, &text.undo_list, 15., WARM);
                    for (number, line, free) in &now.list {
                        let action = free.then_some(Action::UndoOne(*number));
                        pen.button(parts, line, action, false);
                    }
                });
            }
            let row = Node {
                column_gap: px(6),
                ..default()
            };
            parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
                pen.button(
                    parts,
                    &text.undo_list,
                    now.any.then_some(Action::UndoList),
                    false,
                );
                pen.button(parts, &text.undo, now.undo.then_some(Action::Undo), false);
                pen.button(parts, &text.next, now.next.then_some(Action::Next), false);
            });
            pen.button(parts, &now.end, Some(Action::End), true);
        },
    );
}

fn corner_of(screen: &Screen, data: &Data, words: &Words) -> Corner {
    let text = &words.words;
    let view = &screen.known;
    let actions = view.turn.as_ref().map_or(&[][..], |turn| &turn.actions);
    let mut list = Vec::new();
    for standing in actions.iter().rev().filter(|_| screen.undo_open) {
        let mut own = view.own.iter();
        let kind = own
            .find(|own| own.actor == standing.actor)
            .map(|own| own.kind);
        let name = kind.map_or("", |kind| kind_name(words, kind));
        let reason = standing.blocked.map(|reason| match reason {
            rules::command::Reason::NeededBy(other) => fill(&text.needed_by, &[&other.0]),
            other => why(words, other).unwrap_or(&text.refused).to_owned(),
        });
        let line = match &reason {
            Some(reason) => fill(
                &text.undo_line_blocked,
                &[&standing.action.0, &name, reason],
            ),
            None => fill(&text.undo_line, &[&standing.action.0, &name]),
        };
        list.push((standing.action, line, reason.is_none()));
    }
    let count = unused(data, view);
    let others = view::orders::ready(view)
        .any(|own| Some(own.actor) != screen.hand.selected && has_use(data, view, own));
    Corner {
        undo: actions.iter().any(|standing| standing.blocked.is_none()),
        any: !actions.is_empty(),
        list,
        next: others,
        end: match count {
            0 => text.end.clone(),
            count => fill(&text.end_unused, &[&count]),
        },
    }
}

#[derive(Clone, PartialEq)]
pub enum Cover {
    Nothing,
    Wait,
    Ready(String, Side),
    Over(Option<(String, Side)>, String),
}

/// Hides the whole board between players, and shows the result at the end.
pub fn cover(
    desk: Res<Desk>,
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Cover>>,
) {
    let text = &words.words;
    let who = |player: PlayerId| {
        let info = desk.info.as_ref()?;
        let person = &info.players[player.index()];
        Some((person.name.clone(), person.color))
    };
    let testing = menu.testing();
    // A menu that covers the board has its own view, far from it.
    let now = if menu.covers() || menu.building() {
        Cover::Nothing
    } else if let Some(outcome) = desk.result() {
        let (winner, reason) = match outcome {
            Outcome::Won { winner, by } => (
                who(winner),
                match by {
                    Defeat::HqCaptured => &text.over_hq,
                    Defeat::NoUnits => &text.over_units,
                    Defeat::Surrendered => &text.over_surrender,
                },
            ),
            Outcome::NobodyLeft => (None, &text.over_nobody),
            Outcome::Agreed => (None, &text.over_agreed),
            Outcome::TickLimit => (None, &text.over_limit),
            Outcome::Stalemate => (None, &text.over_stalemate),
        };
        Cover::Over(winner, reason.clone())
    } else if desk.screen.is_some() {
        Cover::Nothing
    } else if let Some((name, side)) = desk.cover.flatten().and_then(who) {
        Cover::Ready(name, side)
    } else {
        Cover::Wait
    };
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::Cover,
        &mut last,
        now,
        |parts, now| {
            if *now == Cover::Nothing {
                return;
            }
            let full = Node {
                width: percent_of(100.),
                height: percent_of(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(18),
                ..default()
            };
            parts
                .spawn((full, BackgroundColor(BACK)))
                .with_children(|parts| {
                    self::bands(parts, &art);
                    match now {
                        Cover::Nothing => {}
                        Cover::Wait => pen.stencil(parts, &text.wait_title, 30., SOFT),
                        Cover::Ready(name, side) => {
                            pen.emblem(parts, Some(*side), 60.);
                            pen.bold(parts, &fill(&text.ready_title, &[name]), 34., WHITE);
                            pen.write(parts, &text.ready_note, 17., SOFT);
                            pen.button(parts, &text.ready, Some(Action::Ready), true);
                            pen.button(parts, &text.menu, Some(Action::Menu), false);
                        }
                        Cover::Over(winner, reason) => {
                            if let Some((name, side)) = winner {
                                pen.emblem(parts, Some(*side), 60.);
                                pen.bold(parts, &fill(&text.over_won, &[name]), 38., WHITE);
                            }
                            pen.write(parts, reason, 20., SOFT);
                            let leave = Some(Action::Choose(Choice::Leave));
                            let to = match testing {
                                true => &text.menu_test_leave,
                                false => &text.menu_leave,
                            };
                            pen.button(parts, to, leave, true);
                        }
                    }
                });
        },
    );
}

#[derive(Clone, PartialEq)]
pub struct Mark {
    /// In percent, as a bar.
    health: Option<u32>,
    side: Option<Side>,
    lines: Vec<String>,
    marker: bool,
}

/// A small mark above every unit and building: the owner's emblem, and health if it is damaged
/// (12.8, 12.26).
pub fn labels(
    desk: Res<Desk>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    art: Res<Art>,
    words: Res<Words>,
    scale: Res<UiScale>,
    land: Res<Land>,
    camera: Single<(&Camera, &GlobalTransform), With<Gliding>>,
    mut labels: Query<(Entity, &Label, &mut Node)>,
    mut commands: Commands,
    mut last: Local<BTreeMap<Name, Mark>>,
) {
    let (camera, transform) = *camera;
    let text = &words.words;
    let mut wanted = BTreeMap::new();
    // Out of focus with the board behind a menu.
    let blurred = menu.page.is_some() && settings.blur;
    let shown = (desk.screen.is_some() || menu.building()) && !blurred;
    if let Some(scene) = scene(&desk, &menu).filter(|_| shown) {
        for (&actor, piece) in scene.pieces {
            let mut lines = Vec::new();
            // A unit in the fog hides its health, also what it was when last seen (12.26).
            let health = piece.health.filter(|_| !piece.marker);
            let health = health.zip(full_health(scene.data, piece.kind));
            let health = health.map(|(health, full)| percent(health, full));
            if let Some(health) = health.filter(|&health| health < 100) {
                lines.push(format!("{health}%"));
            }
            if piece.marker && piece.kind.is_unit() {
                lines.push(kind_name(&words, piece.kind).to_owned());
                lines.push(text.last_seen.clone());
            }
            if piece.rest {
                lines.push(text.resting.clone());
            }
            if piece.suspended {
                lines.push(text.occupied.clone());
            }
            if piece.layer == Layer::Aboard && lines.is_empty() {
                continue;
            }
            let height = match piece.kind {
                Kind::Building(_) => 1.15,
                _ if piece.layer == Layer::Air && !piece.marker => 0.6 + ALTITUDE,
                _ if piece.marker => 0.1,
                _ => 0.78,
            };
            // Above the bunker, clear of a unit on the same tile.
            let aside = if piece.kind.is_building() { 0.35 } else { 0. };
            let ground = spot(&land, scene.board, piece.at);
            let top = ground + Vec3::new(-aside, height, -aside);
            if let Ok(place) = camera.world_to_viewport(transform, top) {
                let mark = Mark {
                    side: scene.side(piece.owner),
                    lines,
                    marker: piece.marker,
                    health,
                };
                wanted.insert(actor, (mark, place / scale.0));
            }
        }
    }
    for (entity, label, mut node) in &mut labels {
        match wanted.get(&label.0) {
            Some((mark, place)) if last.get(&label.0) == Some(mark) => {
                (node.left, node.top) = (px(place.x - 100.), px(place.y - 100.));
                wanted.remove(&label.0);
            }
            _ => {
                commands.entity(entity).despawn();
                last.remove(&label.0);
            }
        }
    }
    let pen = Pen {
        art: &art,
        words: &words,
    };
    for (actor, (mark, place)) in wanted {
        let around = Node {
            position_type: PositionType::Absolute,
            left: px(place.x - 100.),
            top: px(place.y - 100.),
            width: px(200),
            // The mark ends just above its place, however many lines it has.
            height: px(92),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let pill = Node {
            align_items: AlignItems::Center,
            column_gap: px(4),
            padding: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        };
        let back = if mark.lines.is_empty() && mark.health.is_none() {
            Color::NONE
        } else {
            PANEL.with_alpha(0.7)
        };
        commands
            .spawn((Label(actor), around, Pickable::IGNORE, GlobalZIndex(-1)))
            .with_children(|parts| {
                parts
                    .spawn((pill, BackgroundColor(back), Pickable::IGNORE))
                    .with_children(|parts| {
                        pen.emblem(parts, mark.side, 13.);
                        if let Some(health) = mark.health {
                            pen.health_bar(parts, health, px(40), 8.);
                        }
                        if !mark.lines.is_empty() {
                            let color = if mark.marker { SOFT } else { WHITE };
                            pen.bold(parts, &mark.lines.join("\n"), 12., color);
                        }
                    });
            });
        last.insert(actor, mark);
    }
}

#[cfg(test)]
mod tests {
    use rules::data::{BUILT_IN, Terrain};

    use super::*;

    fn told(class: MovementClass, terrain: Terrain) -> Vec<String> {
        let data = Data::load(&BUILT_IN).expect("the built-in data is correct");
        let stats = land_stats(class, data.terrain(terrain), &Words::load());
        stats.into_iter().map(|stat| stat.value).collect()
    }

    #[test]
    fn the_card_tells_what_the_land_does() {
        use MovementClass::{Air, Foot, Tracked, Wheeled};
        assert_eq!(told(Foot, Terrain::Forest), ["Forest", "25% / 25%", "1.5"]);
        assert_eq!(told(Foot, Terrain::Urban), ["Urban", "50% / 50%", "1"]);
        assert_eq!(told(Tracked, Terrain::Urban), ["Urban", "25% / 25%", "1"]);
        assert_eq!(told(Wheeled, Terrain::Swamp), ["Swamp", "10% / 0%", "4"]);
        assert_eq!(told(Tracked, Terrain::Beach), ["Beach", "0% / 0%", "1"]);
        // The land does nothing for whatever flies over it.
        assert!(told(Air, Terrain::Forest).is_empty());
    }
}
