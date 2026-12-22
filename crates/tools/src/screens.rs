//! Matches played through a session as devices see them, with menus, timers, lost connections and
//! sudden stops (13.47).

use std::{
    collections::BTreeMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process,
    sync::atomic::{AtomicU32, Ordering},
};

use rules::command::{Command, Order, PlayerId};
use session::{DeviceId, Session, Start};
use sim::{MatchCommand, Setup};
use view::{
    Shown, View,
    message::{Clock, Color, FromDevice, Match, Person, Timer, ToDevice},
};

use crate::{
    choose::choose,
    matches::{Table, random_setup},
    random::Random,
};

const NAME: &str = "match";

/// A new folder in the system's temporary one, removed at the end.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("field-general-test-{}-{number}", process::id());
        Self(env::temp_dir().join(name))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Default for Folder {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn start(setup: Setup, devices: Vec<Vec<PlayerId>>, timer: Option<Timer>) -> Start {
    let players = (0..setup.seats.len()).map(|index| Person {
        name: format!("Player {}", index + 1),
        color: Color::ALL[index % 4],
    });
    Start {
        info: Match {
            map: "Random".into(),
            players: players.collect(),
            timer,
            data: setup.data.clone(),
        },
        setup,
        devices,
    }
}

/// What one device holds, checked against what it may hold.
#[derive(Default)]
struct Screen {
    yours: Vec<PlayerId>,
    view: Option<View>,
    ask: Option<PlayerId>,
    clock: Option<Clock>,
    waiting: bool,
}

/// A session with a pretended person at every device.
pub(crate) struct Room {
    pub session: Session,
    screens: Vec<Screen>,
    /// Everything each player was ever shown.
    logs: Vec<Vec<Shown>>,
}

impl Room {
    pub fn new(session: Session, devices: usize) -> Self {
        let players = session.state().players().count();
        Self {
            session,
            screens: (0..devices).map(|_| Screen::default()).collect(),
            logs: vec![Vec::new(); players],
        }
    }

    pub fn connect_all(&mut self) -> Result<(), String> {
        for device in 0..self.screens.len() {
            self.screens[device] = Screen::default();
            self.session.connect(device);
        }
        self.read()
    }

    fn read(&mut self) -> Result<(), String> {
        for (device, message) in self.session.take() {
            let screen = &mut self.screens[device];
            match message {
                ToDevice::Match { yours, .. } => screen.yours = yours,
                ToDevice::Cover { next } => {
                    if next.is_some_and(|next| !screen.yours.contains(&next)) {
                        return Err("a device was asked for a player of another one".into());
                    }
                    (screen.view, screen.ask, screen.clock) = (None, next, None);
                }
                ToDevice::Show {
                    before,
                    events,
                    now,
                } => {
                    let shared = screen.yours.len() > 1;
                    let right = if shared {
                        screen.ask.take() == Some(now.you)
                    } else {
                        screen.yours == [now.you]
                    };
                    if !right || before.you != now.you || screen.view.is_some() {
                        return Err("a screen was shown to the wrong player".into());
                    }
                    log(&mut self.logs[now.you.index()], events)?;
                    screen.view = Some(*now);
                }
                ToDevice::Update { events, now } => {
                    if screen.view.as_ref().is_none_or(|view| view.you != now.you) {
                        return Err("an update reached the wrong screen".into());
                    }
                    log(&mut self.logs[now.you.index()], events)?;
                    screen.view = Some(*now);
                }
                ToDevice::Clock(clock) => {
                    if screen.view.as_ref().is_none_or(|view| view.turn.is_none()) {
                        return Err("a clock was shown to a player not in control".into());
                    }
                    screen.clock = Some(clock);
                }
                ToDevice::Waiting(waiting) => screen.waiting = waiting,
                ToDevice::Refused { number, reason } => {
                    return Err(format!("order {number} looked legal but got {reason:?}"));
                }
                ToDevice::SaveFailed => return Err("saving failed".into()),
                ToDevice::Over(_) => (screen.view, screen.ask) = (None, None),
            }
        }
        Ok(())
    }

    fn send(&mut self, device: DeviceId, message: &FromDevice) -> Result<(), String> {
        self.session.receive(device, message);
        self.read()
    }

    /// The player in control gives one random order. False once the match is over.
    pub fn act(&mut self, random: &mut Random) -> Result<bool, String> {
        let Some(device) = self.control()? else {
            return Ok(false);
        };
        let view = self.screens[device].view.as_ref().expect("in control");
        let group = view.turn.as_ref().expect("in control").group;
        let order = choose(random, self.session.state().data(), view);
        let command = Command {
            player: view.you,
            number: view.next_command,
            order: Order::InGroup { group, order },
        };
        self.send(device, &FromDevice::Order(command))?;
        Ok(true)
    }

    /// The device with the player in control at the screen, after pressing **Ready**.
    fn control(&mut self) -> Result<Option<DeviceId>, String> {
        let Some((player, _)) = self.session.state().open_group() else {
            return Ok(None);
        };
        let mut screens = self.screens.iter();
        let device = screens.position(|screen| screen.yours.contains(&player));
        let device = device.expect("every seat has a device");
        if self.screens[device].view.is_none() {
            // Nobody else can open the screen.
            let others = self
                .session
                .state()
                .players()
                .filter(|&other| other != player);
            for other in others.collect::<Vec<_>>() {
                self.send(device, &FromDevice::Ready(other))?;
            }
            if self.screens[device].view.is_some() {
                return Err("the wrong player opened the screen".into());
            }
            self.send(device, &FromDevice::Ready(player))?;
        }
        match self.screens[device].view.as_ref().map(|view| view.you) {
            Some(shown) if shown == player => Ok(Some(device)),
            _ => Err("the player in control has no screen".into()),
        }
    }
}

/// Adds shown events. After a sudden stop some come again, but only the same ones.
fn log(log: &mut Vec<Shown>, events: Vec<Shown>) -> Result<(), String> {
    for shown in events {
        match log.get(shown.number as usize) {
            Some(old) if *old == shown => {}
            None if log.len() == shown.number as usize => log.push(shown),
            _ => return Err(format!("event {} is missing or changed", shown.number)),
        }
    }
    Ok(())
}

/// What a random match went through.
#[derive(Clone, Copy, Debug, Default)]
pub struct Played {
    pub commands: usize,
    pub stops: usize,
    pub timeouts: usize,
    /// Bytes of the largest file.
    pub largest: u64,
}

/// Plays a random match on one device with saves, or with one player on a second computer. Every
/// step is compared with the simulation alone.
pub fn play(seed: u64, second: bool) -> Result<Played, String> {
    let mut random = Random::new(seed);
    let setup = random_setup(&mut random);
    let mut table = Table::new(setup.clone());
    let everyone: Vec<PlayerId> = table.state.players().collect();
    let devices = match second {
        true => vec![everyone[1..].to_vec(), vec![everyone[0]]],
        false => vec![everyone.clone()],
    };
    let count = devices.len();
    let timer = random.percent(80).then_some(Timer::FAST);
    let folder = Folder::new();
    let file = folder.path().join(NAME).with_extension("save");
    let session = Session::start(start(setup, devices, timer));
    let mut room = Room::new(session.map_err(|error| format!("{error:?}"))?, count);
    if !second {
        let saved = room.session.save_in(folder.path(), NAME);
        saved.map_err(|error| error.to_string())?;
    }
    room.connect_all()?;
    let mut played = Played::default();
    while let Some(device) = room.control()? {
        let state = room.session.state();
        if state.fingerprint() != table.state.fingerprint() {
            return Err("the session and the simulation differ".into());
        }
        let (player, group) = state.open_group().expect("somebody is in control");
        if random.percent(4) {
            room = stop(room, &mut random, folder.path(), second)?;
            played.stops += 1;
            continue;
        }
        if random.percent(4) {
            let clock = room.screens[device].clock;
            room.send(device, &FromDevice::Menu(true))?;
            room.session.pass(10_000_000);
            room.read()?;
            if !second && room.session.state().open_group() != Some((player, group)) {
                return Err("the menu did not stop the match".into());
            }
            room.send(device, &FromDevice::Menu(false))?;
            if !second {
                room.control()?;
                let now = room.screens[device].clock;
                if now.and_then(|now| now.left) != clock.and_then(|clock| clock.left) {
                    return Err("the menu changed the clock".into());
                }
            } else if room.session.state().open_group() != Some((player, group)) {
                table
                    .apply(&MatchCommand::GroupClosed { player, group })
                    .map_err(debug)?;
                played.timeouts += 1;
            }
            continue;
        }
        room.send(device, &FromDevice::Played)?;
        if random.percent(3) && timer.is_some() {
            room.session.pass(10_000_000);
            room.read()?;
            table
                .apply(&MatchCommand::GroupClosed { player, group })
                .map_err(debug)?;
            played.timeouts += 1;
            continue;
        }
        let view = room.screens[device].view.as_ref().expect("checked above");
        let order = choose(&mut random, room.session.state().data(), view);
        let command = Command {
            player,
            number: view.next_command,
            order: Order::InGroup { group, order },
        };
        let known = table.viewers[player.index()].resolve(&command);
        let known = known.ok_or("a handle was never given out")?;
        table.apply(&MatchCommand::Player(known)).map_err(debug)?;
        room.send(device, &FromDevice::Order(command))?;
        played.commands += 1;
        if !second {
            played.largest = played
                .largest
                .max(fs::metadata(&file).map_or(0, |file| file.len()));
        }
    }
    if room.session.state().fingerprint() != table.state.fingerprint() {
        return Err("the end differs".into());
    }
    for (log, expected) in room.logs.iter().zip(&table.logs) {
        let log: String = log.iter().map(|shown| format!("{shown:?}\n")).collect();
        if !expected.starts_with(&log) {
            return Err("a player was shown something else".into());
        }
    }
    room.session.quit().map_err(|error| error.to_string())?;
    if !second && file.exists() {
        return Err("a finished match kept its save".into());
    }
    Ok(played)
}

fn debug(reason: rules::command::Reason) -> String {
    format!("the simulation alone gave {reason:?}")
}

/// Stops the program without warning, or loses the connection, and goes on.
fn stop(mut room: Room, random: &mut Random, folder: &Path, second: bool) -> Result<Room, String> {
    let mark = room.session.state().fingerprint();
    if second {
        let device = random.below(2);
        room.session.disconnect(device);
        room.session.pass(10_000_000);
        room.read()?;
        if room.session.state().fingerprint() != mark || !room.screens[1 - device].waiting {
            return Err("the match went on without a player".into());
        }
        room.screens[device] = Screen::default();
        room.session.connect(device);
        room.read()?;
        return Ok(room);
    }
    let logs = room.logs;
    if random.percent(30) {
        room.session.quit().map_err(|error| error.to_string())?;
    } else {
        drop(room.session);
    }
    if random.percent(50) {
        // The write that was cut off. Nobody was shown what it held.
        let file = fs::OpenOptions::new()
            .append(true)
            .open(folder.join(NAME).with_extension("save"));
        let part = &[9, 0, 0, 0, 1, 2, 3][..random.below(4)];
        file.and_then(|mut file| file.write_all(part))
            .map_err(|error| error.to_string())?;
    }
    let session = session::resume(folder, NAME).map_err(|error| error.to_string())?;
    if session.state().fingerprint() != mark {
        return Err("the save took something back".into());
    }
    let mut room = Room::new(session, 1);
    room.logs = logs;
    room.connect_all()?;
    if room.screens[0].view.is_some() {
        return Err("a resumed match showed a screen before Ready".into());
    }
    Ok(room)
}

/// Everything a device showed one player.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Learned {
    /// Every event and clock in order.
    pub log: String,
    /// The screen after a number of events. How events are grouped into messages is left out. It
    /// only shows that an opponent took time to play, which any waiting player notices (12.35).
    pub screens: BTreeMap<u32, String>,
}

/// Everything a device shows one player while the given commands are played. With `saves` all
/// players share the device and the match is stopped and resumed before each of their turns.
pub fn shown_to(
    player: PlayerId,
    setup: &Setup,
    commands: &[MatchCommand],
    saves: bool,
) -> Result<Learned, String> {
    let everyone = (0..setup.seats.len() as u8).map(PlayerId);
    let (own, others): (Vec<_>, Vec<_>) = everyone.partition(|&seat| seat == player);
    let devices = match saves {
        true => vec![others.into_iter().chain(own).collect()],
        false => vec![others, own],
    };
    let count = devices.len();
    let start = start(setup.clone(), devices, Some(Timer::STANDARD));
    let mut session = Session::start(start).map_err(|error| format!("{error:?}"))?;
    let folder = Folder::new();
    if saves {
        let saved = session.save_in(folder.path(), NAME);
        saved.map_err(|error| error.to_string())?;
    }
    for device in 0..count {
        session.connect(device);
    }
    let mut found = Learned::default();
    let mut shown = 0;
    let mut turn = None;
    let mut commands = commands.iter();
    loop {
        let open = session.state().open_group();
        let begins = open != turn && open.is_some_and(|(seat, _)| seat == player);
        turn = open;
        if saves && begins {
            // What was sent before the stop must not matter.
            drop(session);
            session = session::resume(folder.path(), NAME).map_err(|error| error.to_string())?;
            session.connect(0);
        }
        if saves && let Some((seat, _)) = open {
            session.receive(0, &FromDevice::Ready(seat));
        }
        for (device, message) in session.take() {
            if device != count - 1 {
                continue;
            }
            let (events, now) = match message {
                ToDevice::Show { events, now, .. } | ToDevice::Update { events, now }
                    if now.you == player =>
                {
                    (events, now)
                }
                ToDevice::Clock(clock) if open.is_some_and(|(seat, _)| seat == player) => {
                    found.log.push_str(&format!("{clock:?}\n"));
                    continue;
                }
                _ => continue,
            };
            for event in &events {
                found.log.push_str(&format!("{event:?}\n"));
                shown = event.number + 1;
            }
            found.screens.insert(shown, format!("{now:?}"));
        }
        let Some(command) = commands.next() else {
            return Ok(found);
        };
        session.apply(command).map_err(debug)?;
    }
}
