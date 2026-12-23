//! The game's window (13.42). It draws what the player's view says and sends orders. It holds no
//! rules and cannot name the true match state.

mod board;
mod camera;
mod desk;
mod hand;
mod input;
mod interface;
mod link;
mod overlay;
mod playback;
mod text;

use std::{env, path::PathBuf};

use bevy::{
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};
use rules::command::{GroupOrder, PlayerId};
use session::{Session, new_name, skirmish};
use view::message::{Color as Side, FromDevice, Person, Timer};

use crate::{
    camera::Rig,
    desk::Desk,
    input::Action,
    link::{Link, data_folder},
    text::{Text as Words, fill},
};

const HELP: &str = "\
field-general [options]
  --data <folder>     keep saves here instead of the usual place
  --size <w>x<h>      size of the window
  --text-size <n>     size of text and panels in percent, 80 to 200";

struct Options {
    data: PathBuf,
    size: (u32, u32),
    text_size: f32,
}

fn options() -> Option<Options> {
    let mut found = Options {
        data: data_folder(),
        size: (1600, 900),
        text_size: 100.,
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
                let size: f32 = value.parse().ok()?;
                found.text_size = Some(size).filter(|size| (80. ..=200.).contains(size))?;
            }
            _ => return None,
        }
    }
    Some(found)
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
    let words = Words::load();
    let link = Link::start(new_match(&words, &options));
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
        .insert_resource(ClearColor(Color::srgb(0.045, 0.06, 0.085)))
        .insert_resource(UiScale(options.text_size / 100.))
        .insert_resource(words)
        .insert_resource(link)
        .init_resource::<Desk>()
        .init_resource::<Rig>()
        .add_message::<Action>()
        .add_observer(interface::pressed)
        .add_systems(Startup, (camera::setup, board::setup, interface::setup))
        .add_systems(
            Update,
            (
                receive,
                (input::read_keys, input::read_mouse),
                act,
                play,
                (
                    camera::glide,
                    board::terrain,
                    board::models,
                    board::prepare,
                    board::effects,
                    overlay::draw,
                ),
                (
                    interface::top,
                    interface::timer,
                    interface::notes,
                    interface::card,
                    interface::corner,
                    interface::cover,
                    (interface::compass, interface::arrange),
                    interface::colors,
                ),
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            interface::labels
                .after(TransformSystems::Propagate)
                .before(bevy::ui::UiSystems::Prepare),
        )
        .run();
}

/// The lobby will choose all of this.
fn new_match(words: &Words, options: &Options) -> Session {
    let person = |number: u8, color| Person {
        name: fill(&words.words.player, &[&number]),
        color,
    };
    let start = skirmish::crossroads(
        [person(1, Side::Blue), person(2, Side::Red)],
        Some(Timer::STANDARD),
        None,
        vec![vec![PlayerId(0), PlayerId(1)]],
    );
    let mut session = Session::start(start).expect("the built-in match is legal");
    if let Err(error) = session.save_in(&options.data.join("saves"), &new_name()) {
        eprintln!("this match cannot be saved: {error}");
    }
    session
}

fn receive(link: Res<Link>, words: Res<Words>, mut desk: ResMut<Desk>, mut rig: ResMut<Rig>) {
    for message in link.receive() {
        desk.receive(message, &words, &mut rig);
    }
}

fn play(
    time: Res<Time>,
    link: Res<Link>,
    words: Res<Words>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
) {
    desk.pass(time.delta_secs(), 1., &words, &link);
    if let Some(look) = desk.screen.as_mut().and_then(|screen| screen.look.take()) {
        let shown = rig.shows(look.at, window.width() / window.height().max(1.));
        if !shown || !look.if_hidden && !rig.fits() {
            rig.look(look.at);
        }
    }
}

fn act(
    mut actions: MessageReader<Action>,
    link: Res<Link>,
    words: Res<Words>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
    mut exit: MessageWriter<AppExit>,
) {
    for &action in actions.read() {
        if action == Action::Quit {
            exit.write(AppExit::Success);
        }
        let Some(info) = &desk.info else {
            continue;
        };
        let data = info.data.clone();
        if let Some(Some(player)) = desk.cover {
            if action == Action::Confirm {
                link.send(FromDevice::Ready(player));
            }
            continue;
        }
        let Some(screen) = &mut desk.screen else {
            continue;
        };
        let view = &screen.known;
        let mut order = None;
        match action {
            Action::Confirm if screen.play.must_pause() => {}
            Action::Confirm if screen.watching() => desk.go_on(&words, &link),
            Action::Confirm => order = screen.hand.press(&data, view),
            Action::Cancel => {
                if screen.undo_open {
                    screen.undo_open = false;
                } else {
                    screen.hand.cancel();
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
                let last = actions.filter(|it| it.blocked.is_none()).last();
                match last.map(|it| it.action) {
                    Some(action) => order = Some(GroupOrder::Undo { action }),
                    None => desk.note(words.words.undo_nothing.clone(), None, false),
                }
            }
            Action::UndoList => screen.undo_open = !screen.undo_open,
            Action::UndoOne(action) => order = Some(GroupOrder::Undo { action }),
            Action::Capture => {
                if let Some(own) = screen.hand.able(view)
                    && view::orders::capture(&data, view, own).is_some()
                {
                    order = Some(GroupOrder::Capture { actor: own.actor });
                }
            }
            Action::Rest => desk.rest(&link),
            Action::Waypoint => {
                let view = screen.known.clone();
                screen.hand.add_waypoint(&data, &view);
            }
            Action::Inspect => screen.hand.inspect(view),
            Action::GoOn => {
                let early = |left| left > playback::PAUSE - playback::PAUSE_BUTTON;
                if !screen.play.pause().is_some_and(early) {
                    desk.go_on(&words, &link);
                }
            }
            Action::TurnLeft => rig.turn -= 1,
            Action::TurnRight => rig.turn += 1,
            Action::Cursor(way) => {
                let at = screen.hand.pointed.or_else(|| {
                    let own = screen.hand.own(view)?;
                    Some(own.tile)
                });
                let at = at.unwrap_or(rules::board::Tile::new(0, 0));
                let next = at.step(rig.direction(way));
                let next = next.filter(|&tile| view.board.terrain(tile).is_some());
                screen.hand.point(Some(next.unwrap_or(at)));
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
            Action::Quit => {}
        }
        if let Some(order) = order {
            desk.order(order, &words, &link);
        }
    }
}
