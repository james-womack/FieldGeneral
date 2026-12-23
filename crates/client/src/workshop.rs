//! The panels of the map editor around the board (12.51): tools left, properties right, the map
//! on top and what is wrong with it below. All parts are those of `interface`.

use bevy::{prelude::*, ui_widgets::ActivateOnPress, ui_widgets::Button, window::PrimaryWindow};
use maps::{HQ, OIL_WELL, edit::BRUSHES};
use rules::{
    actor::Kind,
    board::Tile,
    data::{Terrain, UnitId},
};
use view::message::Color as Side;

use bevy::picking::hover::Hovered;

use crate::{
    bench::{self, Bench, Form, LANDS, Spoke, Tap, Thing, Tool, WHEEL, colors, thing_name},
    board::spot,
    camera::Gliding,
    input::{Action, key},
    interface::{
        ALARM, Art, BUTTON, Does, EDGE, INK, Last, MAIN, Main, PANEL, Panel, Parts, Pen, ROUND,
        SOFT, WARM, WHITE, panel, rebuild, tight,
    },
    land::Land,
    menu::Menu,
    picture::tone,
    portrait::Portraits,
    text::{Text as Words, fill},
};

const LEFT: f32 = 196.;
const RIGHT: f32 = 214.;
/// Problems in sight at once.
const SHOWN: usize = 3;

#[derive(Clone, PartialEq)]
pub struct Tools {
    tool: Tool,
    form: Form,
    size: u8,
    land: Terrain,
    thing: Thing,
    unit: UnitId,
    seat: Option<u8>,
    /// Whether nobody is an owner to choose.
    neutral: bool,
    seats: u8,
    portraits: Vec<(UnitId, Option<Handle<Image>>)>,
    things: Vec<(Thing, Option<Handle<Image>>)>,
}

/// Puts the panels between each other and shows them only in the editor.
pub fn arrange(
    menu: Res<Menu>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut panels: Query<(&Panel, &mut Node)>,
    top: Query<(&Panel, &ComputedNode)>,
) {
    let small = tight(&window, &scale);
    let head = top.iter().find(|(panel, _)| **panel == Panel::BenchTop);
    let head = head.map_or(0., |(_, node)| node.size.y * node.inverse_scale_factor);
    let shown = menu.building() && menu.page.is_none();
    for (panel, mut node) in &mut panels {
        let wide = match panel {
            Panel::BenchLeft => LEFT,
            Panel::BenchRight => RIGHT,
            Panel::BenchTop | Panel::BenchLow | Panel::BenchWheel => 0.,
            _ => continue,
        };
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if wide > 0. {
            let place = (px(head + 14.), px(if small { 6. } else { 74. }));
            let place = match panel {
                Panel::BenchLeft => (place.0, px(74)),
                _ => place,
            };
            if (node.top, node.bottom) != place {
                (node.top, node.bottom) = place;
            }
        }
    }
}

/// Room of a panel whose content may be longer than the window.
pub fn column(left: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(if left { LEFT } else { RIGHT }),
        left: if left { px(8) } else { Val::Auto },
        right: if left { Val::Auto } else { px(8) },
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        ..default()
    }
}

pub fn low() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(LEFT + 16.),
        right: px(RIGHT + 16.),
        bottom: px(8),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(6),
        ..default()
    }
}

struct Craft<'a>(Pen<'a>);

impl Craft<'_> {
    /// A heading with the key that goes to the next value.
    fn head(&self, parts: &mut Parts, text: &str, action: Option<Action>) {
        let row = Node {
            column_gap: px(6),
            margin: UiRect::top(px(4)),
            align_items: AlignItems::Center,
            ..default()
        };
        let hint = action.and_then(|action| key(action, self.0.art.device));
        parts.spawn((row, Pickable::IGNORE)).with_children(|parts| {
            self.0.stencil(parts, text, 14., WARM);
            if let Some(hint) = hint {
                let hint = fill(&self.0.words.words.key_note, &[&hint]);
                self.0.hint(parts, &hint, 12., SOFT);
            }
        });
    }

    fn row(parts: &mut Parts, build: impl FnOnce(&mut Parts)) {
        let node = Node {
            width: percent(100.),
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(4),
            ..default()
        };
        parts.spawn((node, Pickable::IGNORE)).with_children(build);
    }

    /// One of several values. The chosen one is amber.
    fn choice(
        &self,
        parts: &mut Parts,
        tap: Tap,
        chosen: bool,
        basis: f32,
        build: impl FnOnce(&mut Parts, Color),
    ) {
        let node = Node {
            flex_grow: 1.,
            flex_basis: percent(basis),
            min_height: px(26),
            padding: UiRect::axes(px(6), px(3)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(ROUND)),
            column_gap: px(6),
            align_items: AlignItems::Center,
            justify_content: if basis > 60. {
                JustifyContent::FlexStart
            } else {
                JustifyContent::Center
            },
            ..default()
        };
        let mut button = parts.spawn((
            node,
            Button,
            ActivateOnPress,
            Hovered::default(),
            Does(Action::Edit(tap)),
            BackgroundColor(if chosen { MAIN[0] } else { BUTTON }),
            BorderColor::all(if chosen { WHITE } else { EDGE }),
        ));
        if chosen {
            button.insert(Main);
        }
        let color = if chosen { INK } else { WHITE };
        button.with_children(|parts| build(parts, color));
    }

    fn word(&self, parts: &mut Parts, tap: Tap, chosen: bool, basis: f32, text: &str) {
        self.choice(parts, tap, chosen, basis, |parts, color| {
            self.0.bold(parts, text, 13., color);
        });
    }

    /// The seats, and nobody if `neutral`.
    fn seats(
        &self,
        parts: &mut Parts,
        (seats, neutral): (u8, bool),
        now: Option<u8>,
        tap: impl Fn(Option<u8>) -> Tap,
    ) {
        let words = &self.0.words.words;
        Self::row(parts, |parts| {
            let all = (0..seats).map(Some).chain(neutral.then_some(None));
            // More than four fit only as numbers.
            let many = seats > 4;
            for seat in all {
                let basis = if many && seat.is_some() { 21. } else { 40. };
                self.choice(parts, tap(seat), now == seat, basis, |parts, color| {
                    let side = seat.map(|seat| colors()[usize::from(seat)]);
                    self.0.emblem(parts, side, 13.);
                    let name = match seat {
                        Some(seat) if many => (seat + 1).to_string(),
                        Some(seat) => fill(&words.seat, &[&(seat + 1)]),
                        None => words.neutral.clone(),
                    };
                    self.0.bold(parts, &name, 13., color);
                });
            }
        });
    }

    fn picture(
        &self,
        parts: &mut Parts,
        picture: &Option<Handle<Image>>,
        seat: Option<u8>,
        size: f32,
    ) {
        let side = seat.map(|seat| colors()[usize::from(seat)]);
        self.0.portrait(parts, picture, side, size);
    }
}

pub fn left(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    portraits: Res<Portraits>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<Tools>>>,
) {
    let text = &words.words;
    let now = menu.editor().map(|bench| {
        let side = bench.seat.map(|seat| colors()[usize::from(seat)]);
        let picture = |kind| portraits.of(kind, side, Terrain::Plains, bench.data());
        Tools {
            tool: bench.tool,
            form: bench.form,
            size: bench.size,
            land: bench.land,
            thing: bench.thing,
            unit: bench.unit,
            seat: bench.seat,
            neutral: bench.neutral(),
            seats: bench.map().seats(),
            portraits: match bench.tool {
                Tool::Unit => {
                    let units = bench.units().into_iter();
                    units
                        .map(|unit| (unit, picture(Kind::Unit(unit))))
                        .collect()
                }
                _ => Vec::new(),
            },
            things: match bench.tool {
                Tool::Building => {
                    let all = Thing::all().into_iter();
                    all.map(|thing| match thing {
                        Thing::Site(site) => (thing, picture(Kind::Building(site))),
                        _ => (thing, None),
                    })
                    .collect()
                }
                _ => Vec::new(),
            },
        }
    });
    let craft = Craft(Pen {
        art: &art,
        words: &words,
    });
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::BenchLeft,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            parts.spawn(body()).with_children(|parts| {
                craft.head(parts, &text.edit_tools, Some(Action::Edit(Tap::Wheel)));
                Craft::row(parts, |parts| {
                    for tool in Tool::ALL {
                        let name = tool.name(&words);
                        craft.word(parts, Tap::Tool(tool), tool == now.tool, 40., name);
                    }
                });
                if now.tool.shaped() {
                    craft.head(parts, &text.edit_shape, Some(Action::Waypoint));
                    Craft::row(parts, |parts| {
                        for form in Form::ALL {
                            let name = form.name(&words);
                            craft.word(parts, Tap::Form(form), form == now.form, 40., name);
                        }
                    });
                }
                if matches!(now.tool, Tool::Building | Tool::Unit | Tool::Owner) {
                    craft.head(parts, &text.edit_side, Some(Action::Capture));
                    craft.seats(parts, (now.seats, now.neutral), now.seat, Tap::Seat);
                }
                match now.tool {
                    Tool::Land => {
                        craft.head(parts, &text.land, Some(Action::Next));
                        for land in LANDS {
                            let tap = Tap::Land(land);
                            craft.choice(parts, tap, land == now.land, 100., |parts, color| {
                                swatch(parts, land);
                                let name = &words.names.terrain[land as usize];
                                craft.0.bold(parts, name, 13., color);
                            });
                        }
                    }
                    Tool::Unit => {
                        craft.head(parts, &text.tool_unit, Some(Action::Next));
                        craft
                            .0
                            .bold(parts, &words.names.units[now.unit.0], 14., WHITE);
                        Craft::row(parts, |parts| {
                            for (unit, picture) in &now.portraits {
                                let tap = Tap::Unit(*unit);
                                craft.choice(parts, tap, *unit == now.unit, 25., |parts, _| {
                                    craft.picture(parts, picture, now.seat, 38.);
                                });
                            }
                        });
                    }
                    Tool::Building => {
                        craft.head(parts, &text.tool_building, Some(Action::Next));
                        Craft::row(parts, |parts| {
                            for (thing, picture) in &now.things {
                                let (tap, chosen) = (Tap::Thing(*thing), *thing == now.thing);
                                let name = thing.name(&words);
                                match thing {
                                    Thing::Site(_) => {
                                        craft.choice(parts, tap, chosen, 100., |parts, color| {
                                            craft.picture(parts, picture, now.seat, 26.);
                                            craft.0.bold(parts, name, 13., color);
                                        });
                                    }
                                    _ => craft.word(parts, tap, chosen, 100., name),
                                }
                            }
                        });
                    }
                    _ => {}
                }
                // Last, so nothing moves when it goes away.
                if now.tool.shaped() && matches!(now.form, Form::Brush | Form::Line) {
                    craft.head(parts, &text.edit_brush, Some(Action::Rest));
                    Craft::row(parts, |parts| {
                        for size in BRUSHES {
                            let name = size.to_string();
                            craft.word(parts, Tap::Size(size), size == now.size, 25., &name);
                        }
                    });
                }
            });
        },
    );
}

fn body() -> (Node, BackgroundColor, BorderColor, Pickable) {
    let (mut node, back, trim) = panel(true);
    node.width = percent(100.);
    node.align_items = AlignItems::Stretch;
    node.flex_shrink = 0.;
    node.padding = UiRect::axes(px(8), px(6));
    (node, back, trim, Pickable::default())
}

fn swatch(parts: &mut Parts, land: Terrain) {
    let [r, g, b] = tone(land);
    let node = Node {
        width: px(18),
        height: px(18),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(ROUND)),
        ..default()
    };
    parts.spawn((
        node,
        BackgroundColor(Color::srgb_u8(r, g, b)),
        BorderColor::all(INK),
        Pickable::IGNORE,
    ));
}

#[derive(Clone, PartialEq)]
pub struct Head {
    name: String,
    state: String,
    saved: bool,
    undo: bool,
    redo: bool,
    play: bool,
}

pub fn top(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<Head>>>,
) {
    let text = &words.words;
    let now = menu.editor().map(|bench| {
        let saved = bench.editor.is_saved();
        let version = bench.map().version();
        Head {
            name: bench.map().name().into(),
            state: match (saved, version) {
                (true, _) => fill(&text.edit_version, &[&version]),
                (false, 0) => text.edit_never.clone(),
                (false, _) => text.edit_unsaved.clone(),
            },
            saved,
            undo: bench.editor.can_undo(),
            redo: bench.editor.can_redo(),
            play: bench.errors() == 0,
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
        Panel::BenchTop,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            let (mut node, back, trim) = panel(false);
            node.flex_wrap = FlexWrap::Wrap;
            node.justify_content = JustifyContent::Center;
            node.row_gap = px(5);
            parts.spawn((node, back, trim)).with_children(|parts| {
                pen.stencil(parts, &now.name, 17., WHITE);
                let color = if now.saved { SOFT } else { WARM };
                pen.write(parts, &now.state, 13., color);
                let mut button = |text: &str, tap: Tap, on: bool, strong: bool| {
                    let action = on.then_some(Action::Edit(tap));
                    pen.button(parts, text, action, strong);
                };
                button(&text.edit_undo, Tap::Undo, now.undo, false);
                button(&text.edit_redo, Tap::Redo, now.redo, false);
                button(&text.edit_save, Tap::Save, !now.saved, false);
                button(&text.edit_play, Tap::Play, now.play, true);
                pen.button(parts, &text.menu, Some(Action::Menu), false);
                if art.device.is_pad() {
                    pen.button(parts, &text.to_buttons, Some(Action::Panels), false);
                }
                pen.button(parts, &text.help, Some(Action::Help), false);
            });
        },
    );
}

/// The tag at the tile cursor, and what it says.
#[derive(Component)]
pub struct Under(Vec<(Option<Side>, String)>);

/// What is under the cursor: the land, then everything that stands there and whose it is.
fn under(bench: &Bench, at: Tile, words: &Words) -> Vec<(Option<Side>, String)> {
    let text = &words.words;
    let land = bench.map().terrain(at);
    let land = land.map(|land| words.names.terrain[land as usize].clone());
    let place = fill(&text.edit_tile, &[&(at.x + 1), &(at.y + 1)]);
    let mut lines = vec![(
        None,
        land.map_or(place.clone(), |it| format!("{it} · {place}")),
    )];
    lines.extend(bench.things(at).into_iter().map(|(name, seat, _)| {
        let side = seat.map(|seat| colors()[usize::from(seat)]);
        (side, thing_name(&name, bench.data(), words))
    }));
    lines
}

/// Keeps the tag just below the pointed tile, so it never covers the tile itself.
pub fn hover(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    scale: Res<UiScale>,
    land: Res<Land>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Gliding>>,
    mut tags: Query<(Entity, &Under, &mut Node)>,
    mut commands: Commands,
) {
    const WIDE: f32 = 260.;
    let bench = menu.editor();
    let bench = bench.filter(|bench| menu.page.is_none() && bench.wheel.is_none());
    let wanted = bench.and_then(|bench| {
        let at = bench.pointed?;
        let lines = under(bench, at, &words);
        let (camera, eye) = *camera;
        let corner = |x: f32, y: f32| {
            let at = (f32::from(at.x) + x, f32::from(at.y) + y);
            camera
                .world_to_viewport(eye, spot(&land, &bench.board, at))
                .ok()
        };
        let middle = corner(0., 0.)?;
        let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
        let ends = corners.into_iter().filter_map(|(x, y)| corner(x, y));
        let low = ends.map(|end| end.y).fold(middle.y, f32::max);
        // At the lower edge of the window it goes above the tile.
        let high = 24. * lines.len() as f32 + 10.;
        let mut top = low / scale.0 + 6.;
        if top + high > window.height() / scale.0 {
            top = (2. * middle.y - low) / scale.0 - 6. - high;
        }
        Some((lines, Vec2::new(middle.x / scale.0 - WIDE / 2., top)))
    });
    let mut kept = false;
    for (entity, tag, mut node) in &mut tags {
        match &wanted {
            Some((lines, place)) if *lines == tag.0 && !kept => {
                kept = true;
                let place = (px(place.x), px(place.y));
                if (node.left, node.top) != place {
                    (node.left, node.top) = place;
                }
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    let Some((lines, place)) = wanted.filter(|_| !kept) else {
        return;
    };
    let pen = Pen {
        art: &art,
        words: &words,
    };
    let around = Node {
        position_type: PositionType::Absolute,
        left: px(place.x),
        top: px(place.y),
        width: px(WIDE),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let tag = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(8), px(3)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(ROUND)),
        ..default()
    };
    let look = (BackgroundColor(PANEL), BorderColor::all(EDGE));
    // Below the panels, above the marks of units.
    commands
        .spawn((
            Under(lines.clone()),
            around,
            Pickable::IGNORE,
            GlobalZIndex(-1),
        ))
        .with_children(|parts| {
            parts
                .spawn((tag, look, Pickable::IGNORE))
                .with_children(|parts| {
                    for (side, line) in &lines {
                        Craft::row(parts, |parts| {
                            if side.is_some() {
                                pen.emblem(parts, *side, 13.);
                            }
                            pen.bold(parts, line, 13., WHITE);
                        });
                    }
                });
        });
}

#[derive(Clone, PartialEq)]
pub enum Facts {
    Tile {
        at: Tile,
        land: Option<Terrain>,
        /// What stands there, whose, and its picture.
        things: Vec<(String, Option<u8>, Option<Handle<Image>>)>,
        seats: u8,
        /// Whether it can be given away, and to nobody.
        owned: bool,
        neutral: bool,
    },
    Map {
        size: (u8, u8),
        maker: String,
        /// Units and their price for each seat.
        seats: Vec<(usize, u32)>,
    },
}

fn facts(bench: &Bench, portraits: &Portraits, words: &Words) -> Facts {
    let (map, data) = (bench.map(), bench.data());
    let Some(at) = bench.selected else {
        let army = |seat| {
            let units = map.units().values().filter(move |unit| unit.seat == seat);
            let ids = units.clone().filter_map(|unit| data.unit_id(&unit.kind));
            let price = ids.map(|id| data.unit_values(id).price).sum();
            (units.count(), price)
        };
        return Facts::Map {
            size: (map.width(), map.height()),
            maker: map.maker().into(),
            seats: (0..map.seats()).map(army).collect(),
        };
    };
    let building = map.buildings().get(&at);
    Facts::Tile {
        at,
        land: map.terrain(at),
        things: bench
            .things(at)
            .into_iter()
            .map(|(name, seat, kind)| {
                let side: Option<Side> = seat.map(|seat| colors()[usize::from(seat)]);
                let picture = kind.and_then(|kind| portraits.of(kind, side, Terrain::Plains, data));
                (thing_name(&name, data, words), seat, picture)
            })
            .collect(),
        seats: map.seats(),
        owned: map.units().contains_key(&at) || building.is_some_and(|it| it.kind != OIL_WELL),
        neutral: !map.units().contains_key(&at) && building.is_some_and(|it| it.kind != HQ),
    }
}

pub fn right(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    portraits: Res<Portraits>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<Facts>>>,
) {
    let text = &words.words;
    let now = menu.editor().map(|bench| facts(bench, &portraits, &words));
    let craft = Craft(Pen {
        art: &art,
        words: &words,
    });
    let pen = &craft.0;
    let pair = |parts: &mut Parts, label: &str, value: &str| {
        let node = Node {
            width: percent(100.),
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(8),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        };
        parts
            .spawn((node, Pickable::IGNORE))
            .with_children(|parts| {
                pen.write(parts, label, 13., SOFT);
                pen.bold(parts, value, 13., WHITE);
            });
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::BenchRight,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            parts.spawn(body()).with_children(|parts| match now {
                Facts::Tile {
                    at,
                    land,
                    things,
                    seats,
                    owned,
                    neutral,
                } => {
                    let name = fill(&text.edit_tile, &[&(at.x + 1), &(at.y + 1)]);
                    pen.stencil(parts, &name, 15., WARM);
                    if let Some(land) = land {
                        pair(parts, &text.land, &words.names.terrain[*land as usize]);
                    }
                    for (name, seat, picture) in things {
                        Craft::row(parts, |parts| {
                            let side = seat.map(|seat| colors()[usize::from(seat)]);
                            pen.portrait(parts, picture, side, 56.);
                            pen.bold(parts, name, 14., WHITE);
                        });
                    }
                    if let Some((_, seat, _)) = things.first() {
                        if *owned {
                            craft.head(parts, &text.edit_give, None);
                            craft.seats(parts, (*seats, *neutral), *seat, Tap::Own);
                        }
                        let remove = Some(Action::Edit(Tap::Remove));
                        pen.button(parts, &text.edit_remove, remove, false);
                    }
                }
                Facts::Map { size, maker, seats } => {
                    pen.stencil(parts, &text.edit_map, 15., WARM);
                    let value = fill(&text.edit_size_value, &[&size.0, &size.1]);
                    pair(parts, &text.edit_size_now, &value);
                    let node = Node {
                        width: percent(100.),
                        align_items: AlignItems::Center,
                        column_gap: px(4),
                        ..default()
                    };
                    parts
                        .spawn((node, Pickable::IGNORE))
                        .with_children(|parts| {
                            let label = Node {
                                width: percent(34.),
                                ..default()
                            };
                            let name = fill(&text.edit_seats, &[&seats.len()]);
                            parts
                                .spawn((label, Pickable::IGNORE))
                                .with_children(|parts| pen.write(parts, &name, 13., SOFT));
                            for (sign, more) in [("−", -1), ("+", 1)] {
                                craft.word(parts, Tap::Seats(more), false, 20., sign);
                            }
                        });
                    let sides = [
                        &text.edit_west,
                        &text.edit_north,
                        &text.edit_east,
                        &text.edit_south,
                    ];
                    for (side, name) in sides.into_iter().enumerate() {
                        let node = Node {
                            width: percent(100.),
                            align_items: AlignItems::Center,
                            column_gap: px(4),
                            ..default()
                        };
                        parts
                            .spawn((node, Pickable::IGNORE))
                            .with_children(|parts| {
                                let label = Node {
                                    width: percent(34.),
                                    ..default()
                                };
                                parts
                                    .spawn((label, Pickable::IGNORE))
                                    .with_children(|parts| pen.write(parts, name, 13., SOFT));
                                for (sign, more) in [("−", -1), ("+", 1)] {
                                    let tap = Tap::Grow(side as u8, more);
                                    craft.word(parts, tap, false, 20., sign);
                                }
                            });
                    }
                    craft.head(parts, &text.edit_units, None);
                    for (seat, (count, price)) in seats.iter().enumerate() {
                        let value = fill(&text.edit_units_value, &[count, price]);
                        pair(parts, &fill(&text.seat, &[&(seat + 1)]), &value);
                    }
                    pair(parts, &text.edit_maker, maker);
                }
            });
        },
    );
}

#[derive(Clone, PartialEq)]
pub struct Low {
    said: Option<String>,
    removed: Option<String>,
    errors: usize,
    warnings: usize,
    /// Its place in the list, whether it is an error and whether it leads somewhere.
    shown: Vec<(usize, String, bool, bool)>,
    more: usize,
}

pub fn problems(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<Low>>>,
) {
    let text = &words.words;
    let small = tight(&window, &scale);
    let now = menu.editor().map(|bench| {
        let count = if small { 1 } else { SHOWN };
        let errors = bench.errors();
        let shown = bench.problems.iter().enumerate().skip(bench.first);
        let shown = shown.take(count).map(|(index, problem)| {
            let said = bench::problem(problem, bench.data(), &words);
            (index, said, problem.is_error(), problem.tile.is_some())
        });
        let gone = bench.removed.iter().map(|gone| {
            let name = thing_name(&gone.kind, bench.data(), &words);
            match gone.seat {
                Some(seat) => format!("{name} ({})", fill(&text.seat, &[&(seat + 1)])),
                None => name,
            }
        });
        let gone = gone.collect::<Vec<_>>().join(", ");
        let shown: Vec<_> = shown.collect();
        Low {
            said: bench.said().map(str::to_owned),
            removed: (!gone.is_empty()).then(|| fill(&text.edit_removed, &[&gone])),
            errors,
            warnings: bench.problems.len() - errors,
            more: bench.problems.len() - shown.len(),
            shown,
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
        Panel::BenchLow,
        &mut last,
        now,
        |parts, now| {
            let Some(now) = now else {
                return;
            };
            if let Some(said) = &now.said {
                parts
                    .spawn(panel(true))
                    .with_children(|parts| pen.bold(parts, said, 15., WARM));
            }
            if let Some(removed) = &now.removed {
                parts.spawn(panel(true)).with_children(|parts| {
                    pen.bold(parts, removed, 15., ALARM);
                    Craft::row(parts, |parts| {
                        let back = Some(Action::Edit(Tap::Undo));
                        pen.button(parts, &text.edit_take_back, back, false);
                        let keep = Some(Action::Edit(Tap::Dismiss));
                        pen.button(parts, &text.edit_keep, keep, false);
                    });
                });
            }
            parts.spawn(panel(true)).with_children(|parts| {
                Craft::row(parts, |parts| {
                    if now.errors > 0 {
                        let count = fill(&text.edit_errors, &[&now.errors]);
                        pen.stencil(parts, &count, 14., ALARM);
                    } else {
                        pen.stencil(parts, &text.edit_fine, 14., WHITE);
                    }
                    if now.warnings > 0 {
                        let count = fill(&text.edit_warnings, &[&now.warnings]);
                        pen.stencil(parts, &count, 14., SOFT);
                    }
                });
                for (index, said, error, leads) in &now.shown {
                    if *leads {
                        let go = Some(Action::Edit(Tap::Problem(*index)));
                        pen.button(parts, said, go, false);
                    } else {
                        let color = if *error { ALARM } else { SOFT };
                        pen.write(parts, said, 14., color);
                    }
                }
                if now.more > 0 {
                    let more = fill(&text.edit_more, &[&now.more]);
                    pen.button(parts, &more, Some(Action::Edit(Tap::More)), false);
                }
            });
        },
    );
}

/// The wheel of tools around the middle of the screen, for a stick.
pub fn wheel(
    menu: Res<Menu>,
    art: Res<Art>,
    words: Res<Words>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
    mut last: Local<Last<Option<(Option<usize>, Form, u8, Option<u8>)>>>,
) {
    let text = &words.words;
    let now = menu.editor();
    let now = now.and_then(|bench| Some((bench.wheel?, bench.form, bench.size, bench.seat)));
    let pen = Pen {
        art: &art,
        words: &words,
    };
    rebuild(
        &art,
        &panels,
        &mut commands,
        Panel::BenchWheel,
        &mut last,
        now,
        |parts, now| {
            let Some((at, form, size, seat)) = now else {
                return;
            };
            // Wider than high, so names side by side have room.
            const FAR: Vec2 = Vec2::new(196., 128.);
            const WIDE: f32 = 104.;
            const HIGH: f32 = 34.;
            let circle = Node {
                width: px(FAR.x * 2. + WIDE + 24.),
                height: px(FAR.y * 2. + HIGH + 24.),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(200)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            };
            let look = (BackgroundColor(PANEL), BorderColor::all(WARM));
            parts.spawn((circle, look)).with_children(|parts| {
                pen.stencil(parts, &text.edit_wheel, 17., SOFT);
                for (index, spoke) in WHEEL.into_iter().enumerate() {
                    let chosen = *at == Some(index);
                    let angle = index as f32 / WHEEL.len() as f32 * std::f32::consts::TAU;
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(FAR.x + 12. + angle.sin() * FAR.x),
                        top: px(FAR.y + 12. - angle.cos() * FAR.y),
                        width: px(WIDE),
                        height: px(HIGH),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(ROUND)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    };
                    let name = match spoke {
                        Spoke::Tool(tool) => tool.name(&words).to_owned(),
                        Spoke::Form => fill(&text.edit_wheel_form, &[&form.name(&words)]),
                        Spoke::Size => fill(&text.edit_wheel_size, &[size]),
                        Spoke::Seat => {
                            let nobody = || text.neutral.clone();
                            let name = seat.map_or_else(nobody, |seat| (seat + 1).to_string());
                            fill(&text.edit_wheel_seat, &[&name])
                        }
                        Spoke::Play => text.edit_play.clone(),
                    };
                    let back = if chosen { MAIN[0] } else { BUTTON };
                    let edge = if chosen { WHITE } else { EDGE };
                    parts
                        .spawn((node, BackgroundColor(back), BorderColor::all(edge)))
                        .with_children(|parts| {
                            pen.bold(parts, &name, 13., if chosen { INK } else { WHITE });
                        });
                }
            });
        },
    );
}
