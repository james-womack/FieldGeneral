//! The game's window (13.42). It draws what the player's view says and sends orders. It holds no
//! rules and cannot name the true match state.

mod bench;
mod blast;
mod board;
mod camera;
mod cast;
mod desk;
mod focus;
mod hand;
mod help;
mod input;
mod interface;
mod land;
mod link;
mod menu;
mod overlay;
mod picture;
mod playback;
mod portrait;
mod scenery;
mod settings;
mod smoke;
mod sound;
mod text;
mod title;
mod water;
mod workshop;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use bevy::{
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowCloseRequested, WindowMode, WindowResolution},
};
use rules::{
    actor::Kind,
    board::{Board, Tile},
    command::{GroupOrder, Job, Order},
};
use view::message::FromDevice;

use crate::{
    bench::{After, Tap},
    camera::Rig,
    desk::Desk,
    focus::Focus,
    hand::Deed,
    input::{Action, Device, Pressed},
    link::{Link, News, data_folder},
    menu::{Choice, Menu},
    settings::Settings,
    sound::{Cue, Sounds},
    text::Text as Words,
};

const HELP: &str = "\
field-general [options]
  --data <folder>     keep saves and settings here instead of the usual place
  --size <w>x<h>      size of the window
  --text-size <n>     size of text and panels in percent, 80 to 200
  --map <file>        play on this map file instead of the built-in one";

struct Options {
    data: PathBuf,
    size: (u32, u32),
    text_size: Option<u32>,
    map: Option<PathBuf>,
}

fn options() -> Option<Options> {
    let mut found = Options {
        data: data_folder(),
        size: (1600, 900),
        text_size: None,
        map: None,
    };
    let mut words = env::args().skip(1);
    while let Some(word) = words.next() {
        let value = words.next()?;
        match word.as_str() {
            "--data" => found.data = value.into(),
            "--size" => {
                let (width, height) = value.split_once('x')?;
                found.size = (width.parse().ok()?, height.parse().ok()?);
            }
            "--text-size" => {
                let size = value.parse().ok().filter(|size| (80..=200).contains(size));
                found.text_size = Some(size?);
            }
            "--map" => found.map = Some(value.into()),
            _ => return None,
        }
    }
    Some(found)
}

/// Reads a map to play on, or says everything that is wrong with it.
fn open_map(path: &Path) -> Result<maps::Map, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let map = maps::read(&text).map_err(|error| error.to_string())?;
    match maps::start(&map, &session::skirmish::data()) {
        Ok(_) => Ok(map),
        Err(errors) => {
            let lines = errors.iter().map(|error| match error.tile {
                Some(tile) => format!("{:?} at {}, {}", error.what, tile.x, tile.y),
                None => format!("{:?}", error.what),
            });
            Err(lines.collect::<Vec<_>>().join("\n"))
        }
    }
}

/// The game's files are beside the program, or in the project while developing.
fn assets() -> String {
    let beside = env::current_exe().ok();
    let beside = beside.and_then(|path| Some(path.parent()?.join("assets")));
    match beside.filter(|path| path.is_dir()) {
        Some(path) => path.display().to_string(),
        None => concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").into(),
    }
}

fn main() {
    let Some(options) = options() else {
        eprintln!("{HELP}");
        std::process::exit(1);
    };
    let map = options.map.as_deref().map(open_map).transpose();
    let map = map.unwrap_or_else(|errors| {
        eprintln!("this map cannot be played:\n{errors}");
        std::process::exit(1);
    });
    let words = Words::load();
    let mut settings = Settings::load(&options.data);
    settings.text_size = options.text_size.unwrap_or(settings.text_size);

    let window = Window {
        title: words.words.title.clone(),
        resolution: WindowResolution::new(options.size.0, options.size.1),
        ..default()
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: assets(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                }),
        )
        .add_plugins(bevy_hanabi::HanabiPlugin)
        .add_plugins(MaterialPlugin::<water::WaterPaint>::default())
        .insert_resource(ClearColor(Color::srgb(0.045, 0.06, 0.085)))
        .insert_resource(words)
        .insert_resource(settings)
        .insert_resource(Menu::new(options.data.clone(), map))
        .insert_resource(Folder(options.data))
        .init_resource::<UiScale>()
        .init_resource::<Link>()
        .init_resource::<Focus>()
        .init_resource::<Device>()
        .init_resource::<Pressed>()
        .init_resource::<portrait::Portraits>()
        .init_resource::<Desk>()
        .init_resource::<Rig>()
        .init_resource::<blast::Shake>()
        .init_resource::<Sounds>()
        .add_observer(interface::pressed)
        .add_systems(
            Startup,
            (
                camera::setup,
                (smoke::setup, blast::setup, board::setup),
                interface::setup,
                (cast::setup, water::setup, title::setup).chain(),
                portrait::setup,
                land::setup,
                sound::setup,
            ),
        )
        .add_systems(
            Update,
            (
                receive,
                (input::read_keys, input::read_pad, input::read_mouse).chain(),
                (focus::steer, focus::click).chain(),
                interface::slide,
                act,
                keep,
                remember,
                play,
                (
                    camera::glide,
                    camera::blur,
                    board::terrain,
                    (board::models, board::wells),
                    board::effects,
                    overlay::draw,
                ),
                (land::gather, title::spread, water::flow).chain(),
                (title::play, title::fire, title::shell, blast::live).chain(),
                (portrait::take, portrait::frame).chain(),
                (cast::dress, cast::perform, cast::smoke).chain(),
                (
                    interface::device,
                    interface::top,
                    (interface::timer, interface::purse),
                    interface::notes,
                    interface::card,
                    interface::corner,
                    interface::cover,
                    (interface::menu, interface::scroll, focus::show).chain(),
                    (interface::compass, interface::arrange),
                    interface::map_pictures,
                    interface::colors,
                ),
                (
                    workshop::top,
                    workshop::left,
                    workshop::right,
                    workshop::problems,
                    workshop::wheel,
                    workshop::arrange,
                ),
                (
                    sound::battle,
                    sound::surroundings,
                    sound::music,
                    sound::start,
                    sound::mix,
                )
                    .chain(),
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            (interface::labels, workshop::hover)
                .chain()
                .after(TransformSystems::Propagate)
                .before(bevy::ui::UiSystems::Prepare),
        )
        .run();
}

#[derive(Resource)]
struct Folder(PathBuf);

/// Keeps the settings whenever one has changed, but not every letter while typing.
fn remember(
    settings: Res<Settings>,
    menu: Res<Menu>,
    folder: Res<Folder>,
    mut scale: ResMut<UiScale>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut last: Local<Option<Settings>>,
) {
    if menu.editing.is_some() || last.as_ref() == Some(&*settings) {
        return;
    }
    scale.0 = settings.text_size as f32 / 100.;
    let mode = match settings.fullscreen {
        true => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        false => WindowMode::Windowed,
    };
    if window.mode != mode {
        window.mode = mode;
    }
    if last.is_some()
        && let Err(error) = settings.save(&folder.0)
    {
        warn!("the settings could not be saved: {error}");
    }
    *last = Some(settings.clone());
}

/// Unsaved work of the editor is kept every few minutes and when the game closes.
fn keep(
    time: Res<Time>,
    mut menu: ResMut<Menu>,
    mut rig: ResMut<Rig>,
    mut exit: MessageReader<AppExit>,
    mut closing: MessageReader<WindowCloseRequested>,
) {
    let menu = menu.bypass_change_detection();
    if let Some(found) = menu.rig.take() {
        *rig = found;
    }
    if exit.read().next().is_some() || closing.read().next().is_some() {
        menu.back_up();
    }
    if let Some(bench) = &mut menu.bench {
        bench.pass(time.delta_secs());
    }
}

fn receive(
    words: Res<Words>,
    mut link: ResMut<Link>,
    mut menu: ResMut<Menu>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
) {
    for news in link.receive() {
        if let News::Device(message) = news {
            menu.begun();
            desk.receive(message, &words, &mut rig);
        } else {
            menu.news(news, &mut desk, &mut link, &words);
        }
    }
}

fn play(
    time: Res<Time>,
    link: Res<Link>,
    words: Res<Words>,
    settings: Res<Settings>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
) {
    desk.pass(time.delta_secs(), settings.speed, &words, &link);
    if let Some(look) = desk.screen.as_mut().and_then(|screen| screen.look.take()) {
        let shown = rig.shows(look.at, window.width() / window.height().max(1.));
        if !shown || !look.if_hidden && !rig.fits() {
            rig.look(look.at);
        }
    }
}

fn act(
    mut pressed: ResMut<Pressed>,
    mut link: ResMut<Link>,
    mut menu: ResMut<Menu>,
    mut settings: ResMut<Settings>,
    words: Res<Words>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
    mut sounds: ResMut<Sounds>,
    mut exit: MessageWriter<AppExit>,
) {
    // On a gamepad the tile cursor is always there to be moved.
    let bare = menu.editor().is_some_and(|bench| bench.pointed.is_none());
    if bare && menu.page.is_none() && menu.device.is_pad() {
        let bench = menu.bench.as_mut().expect("the editor is open");
        bench.point(Some(middle(&rig, &bench.board)), &words);
    }
    for action in std::mem::take(&mut pressed.0) {
        // Menus and choices that belong to no player come first.
        match action {
            Action::Choose(choice) => {
                match choice {
                    Choice::Louder(channel, _) | Choice::Volume(channel) => sounds.sample(channel),
                    _ => sounds.menu("menu/choose"),
                }
                if choice == Choice::StartTest
                    && let Some(bench) = &mut menu.bench
                {
                    bench.rig = Some(rig.clone());
                }
                menu.choose(choice, &mut settings, &mut desk, &mut link, &words);
                if menu.quit {
                    exit.write(AppExit::Success);
                }
                continue;
            }
            Action::Speed => {
                settings.speed = settings.speed.next();
                continue;
            }
            Action::Cancel | Action::Menu if menu.page.is_some() => {
                sounds.menu("menu/back");
                menu.back(&mut desk, &mut link, &words);
                continue;
            }
            Action::Help => {
                sounds.menu("menu/choose");
                menu.help(&mut desk, &rig, &link);
                continue;
            }
            Action::Menu => {
                sounds.menu("menu/choose");
                menu.open(&mut desk, &rig, &link);
                continue;
            }
            _ if menu.page.is_some() || desk.result().is_some() => continue,
            _ if menu.building() => {
                craft(
                    action,
                    &mut menu,
                    &mut desk,
                    &link,
                    &mut rig,
                    &mut sounds,
                    &words,
                );
                continue;
            }
            _ => {}
        }

        let Some(info) = &desk.info else {
            continue;
        };
        let data = info.data.clone();
        if let Some(Some(player)) = desk.cover {
            if action == Action::Ready {
                sounds.menu("menu/ready");
                link.send(FromDevice::Ready(player));
            }
            continue;
        }
        let Some(screen) = &mut desk.screen else {
            continue;
        };
        let view = &screen.known;
        let selected = screen.hand.selected;
        let mut order = None;
        match action {
            // Without a mouse one button both goes on and gives orders. A click on the board could
            // be meant for a tile.
            Action::Confirm if screen.play.pause().is_some() => desk.go_on_in_time(&words, &link),
            Action::Confirm | Action::Press if screen.play.must_pause() => {}
            Action::Confirm | Action::Press if screen.watching() => desk.go_on(&words, &link),
            Action::Confirm | Action::Press => order = screen.hand.press(&data, view),
            Action::Cancel => {
                if screen.since_open || screen.undo_open {
                    (screen.since_open, screen.undo_open) = (false, false);
                } else if !screen.hand.cancel() {
                    menu.open(&mut desk, &rig, &link);
                }
            }
            Action::Next | Action::Previous => {
                screen.hand.step(&data, view, action == Action::Next);
                // The tile cursor starts again from the new unit.
                screen.hand.point(None);
            }
            Action::End => order = Some(GroupOrder::End),
            Action::Undo => {
                let actions = view.turn.iter().flat_map(|turn| &turn.actions);
                let last = actions.rev().find(|it| it.blocked.is_none());
                match last.map(|it| it.action) {
                    Some(action) => order = Some(GroupOrder::Undo { action }),
                    None => desk.refuse(words.words.undo_nothing.clone()),
                }
            }
            Action::UndoList => screen.undo_open = !screen.undo_open,
            Action::UndoOne(action) => order = Some(GroupOrder::Undo { action }),
            Action::Capture => {
                if let Some(own) = screen.hand.able(view)
                    && let Some(building) = view::orders::capture(&data, view, own)
                {
                    let deed = Deed::Work(Job::Capture(building));
                    order = screen.hand.deed(&data, view, deed);
                }
            }
            Action::Do(deed) => order = screen.hand.deed(&data, view, deed),
            Action::Digit(place) => {
                let own = screen.hand.own(view);
                let offered = own.map(|own| hand::deeds(&data, view, own));
                match offered.and_then(|all| all.get(usize::from(place)).copied()) {
                    Some((deed, None)) => order = screen.hand.deed(&data, view, deed),
                    Some((_, Some(why))) => {
                        let said = desk::why(&words, why).unwrap_or(&words.words.refused);
                        desk.refuse(said.to_owned());
                    }
                    None => {}
                }
            }
            Action::Turn => screen.hand.turn(&data, view),
            Action::Vote(agree) => screen.send(Order::AnswerDraw { agree }, &link),
            Action::Rest => desk.rest(&link),
            Action::Waypoint
                if screen
                    .hand
                    .own(view)
                    .is_some_and(|own| own.kind.is_building()) =>
            {
                screen.hand.next_exit();
            }
            Action::Waypoint => {
                let view = screen.known.clone();
                screen.hand.add_waypoint(&data, &view);
            }
            Action::Inspect => screen.hand.inspect(view),
            Action::GoOn => {
                desk.go_on_in_time(&words, &link);
            }
            Action::TurnLeft => rig.turn -= 1,
            Action::TurnRight => rig.turn += 1,
            Action::Cursor(way) => {
                let at = screen.hand.pointed.or_else(|| {
                    let own = screen.hand.own(view)?;
                    Some(own.tile)
                });
                let next = walk(&mut rig, &view.board, at, way);
                screen.hand.point(Some(next));
            }
            Action::Select(actor) => {
                screen.hand.select(Some(actor));
                if let Some(at) = screen.place(actor) {
                    rig.look(at);
                }
            }
            Action::OpenStack(first) => {
                let open = screen.stack == Some(first);
                screen.stack = (!open).then_some(first);
            }
            Action::Look(x, y) => rig.look((x, y)),
            Action::CloseSince => screen.since_open = false,
            Action::Ready
            | Action::Menu
            | Action::Help
            | Action::Panels
            | Action::Speed
            | Action::Choose(_) => {}
            Action::Edit(_)
            | Action::Point(_)
            | Action::Release
            | Action::Pick
            | Action::Spoke(_) => {}
        }
        // The unit answers, as it does when it is chosen.
        if let Some(screen) = &desk.screen
            && let Some(own) = screen.hand.own(&screen.known)
            && let Kind::Unit(unit) = own.kind
        {
            let answer = match &order {
                Some(order) => Cue::order(order, unit),
                None if screen.hand.selected != selected => Some(Cue::Selected(unit)),
                None => None,
            };
            answer.into_iter().for_each(|cue| sounds.cue(cue));
        }
        if let Some(order) = order {
            desk.order(order, &words, &link);
        }
    }
}

/// The tile in the middle of the screen.
fn middle(rig: &Rig, board: &Board) -> Tile {
    let at = |value: f32, size: u8| value.round().clamp(0., f32::from(size - 1)) as u8;
    Tile::new(
        at(rig.center.x, board.width()),
        at(rig.center.y, board.height()),
    )
}

/// Moves the tile cursor by one tile, and the camera along with it. A cursor that was left out of
/// sight comes back to the middle.
fn walk(rig: &mut Rig, board: &Board, at: Option<Tile>, way: i32) -> Tile {
    let spot = |tile: Tile| (tile.x.into(), tile.y.into());
    let at = at.filter(|&at| rig.shows(spot(at), 1.6));
    let at = at.unwrap_or_else(|| middle(rig, board));
    let next = at.step(rig.direction(way));
    let next = next.filter(|&tile| board.terrain(tile).is_some());
    let next = next.unwrap_or(at);
    if !rig.shows(spot(next), 1.6) {
        rig.look(spot(next));
    }
    next
}

/// One action in the map editor. Keys that mean something else in a match have a similar sense
/// here.
fn craft(
    action: Action,
    menu: &mut Menu,
    desk: &mut Desk,
    link: &Link,
    rig: &mut Rig,
    sounds: &mut Sounds,
    words: &Words,
) {
    let Some(bench) = &mut menu.bench else {
        return;
    };
    let mut after = After::Nothing;
    match action {
        Action::Point(tile) => after = bench.point(tile, words),
        Action::Confirm if bench.wheel.is_some() => after = bench.spin(rig, words),
        // The second press on the same button takes the spoke as well.
        Action::End if bench.wheel.flatten().is_some() => after = bench.spin(rig, words),
        Action::Cursor(way) if bench.wheel.is_some() => bench.turn_wheel(way),
        // Without a mouse the first press shows where the cursor is.
        Action::Confirm if bench.pointed.is_none() => {
            let at = middle(rig, &bench.board);
            after = bench.point(Some(at), words);
        }
        Action::Confirm | Action::Press => after = bench.press(words),
        Action::Release => {
            bench.release(words);
        }
        Action::Pick | Action::Inspect => bench.pick(),
        Action::Spoke(spoke) => {
            if let Some(wheel) = &mut bench.wheel {
                *wheel = spoke;
            }
        }
        Action::Next | Action::Previous => bench.step(action == Action::Next),
        Action::Waypoint => bench.next_form(),
        Action::Rest => bench.next_size(),
        Action::Capture => bench.next_seat(),
        Action::Undo => after = bench.tap(Tap::Undo, rig, words),
        Action::UndoList => after = bench.tap(Tap::Redo, rig, words),
        Action::End => after = bench.tap(Tap::Wheel, rig, words),
        Action::Edit(tap) => {
            after = bench.tap(tap, rig, words);
            if after == After::Changed {
                sounds.menu("menu/choose");
                after = After::Nothing;
            }
        }
        Action::TurnLeft => rig.turn -= 1,
        Action::TurnRight => rig.turn += 1,
        Action::Cursor(way) => {
            let next = walk(rig, &bench.board, bench.pointed, way);
            after = bench.point(Some(next), words);
        }
        Action::Cancel if !bench.cancel() => menu.open(desk, rig, link),
        _ => {}
    }
    match after {
        After::Nothing => {}
        After::Changed => sounds.menu("menu/move"),
        After::Refused => sounds.menu("alert/error"),
        After::Saved => sounds.menu("alert/good"),
        After::Play => menu.ask_test(),
    }
}
