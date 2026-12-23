//! Kills a real process while it plays, then goes on with its save (9.37).

use std::{
    fs,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use rules::{
    board::{Board, Tile},
    command::PlayerId,
    data::Terrain,
};
use session::Session;
use sim::{Seat, Setup};
use view::message::Timer;

use crate::{
    matches::random_setup,
    random::Random,
    screens::{Room, start},
};

const NAME: &str = "match";

/// Plays a match with saves in `folder` and calls `shown` with the state's fingerprint after every
/// message that a player got to see.
pub fn play(folder: &Path, seed: u64, mut shown: impl FnMut(&str)) -> Result<(), String> {
    let mut random = Random::new(seed);
    let setup = random_setup(&mut random);
    let everyone = (0..setup.seats.len() as u8).map(PlayerId).collect();
    let session = Session::start(start(setup, vec![everyone], Some(Timer::FAST)));
    let mut room = Room::new(session.map_err(|error| format!("{error:?}"))?, 1);
    let saved = room.session.save_in(folder, NAME);
    saved.map_err(|error| error.to_string())?;
    room.connect_all()?;
    while room.act(&mut random)? {
        shown(&room.session.state().fingerprint().to_string());
    }
    Ok(())
}

/// Starts `program` with `words`, the folder and the seed, kills it after a random time and checks
/// its save. Returns how many steps it had shown.
pub fn check(program: &str, words: &[&str], folder: &Path, seed: u64) -> Result<usize, String> {
    let text = |error: std::io::Error| error.to_string();
    let mut marks = Vec::new();
    play(&folder.join("whole"), seed, |mark| {
        marks.push(mark.to_owned())
    })?;
    let folder = folder.join("killed");
    let mut child = Command::new(program)
        .args(words)
        .arg(&folder)
        .arg(seed.to_string())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(text)?;
    let mut random = Random::new(seed ^ 0x6b69_6c6c);
    thread::sleep(Duration::from_micros(500 + random.below(150_000) as u64));
    child.kill().map_err(text)?;
    let mut lines = String::new();
    let mut output = child.stdout.take().expect("piped above");
    output.read_to_string(&mut lines).map_err(text)?;
    child.wait().map_err(text)?;
    // The last line may be cut off, and then nobody saw it.
    let shown = lines.matches('\n').count();
    let session = match session::resume(&folder, NAME) {
        Ok(session) => session,
        Err(_) if shown == 0 => return Ok(0),
        Err(error) => return Err(format!("{shown} steps were shown, then: {error}")),
    };
    let mark = session.state().fingerprint().to_string();
    let found = marks.iter().position(|other| *other == mark);
    match found {
        Some(step) if step + 1 >= shown => Ok(shown),
        None if shown == 0 => Ok(0),
        _ => Err(format!(
            "{shown} steps were shown, but the save has {found:?}"
        )),
    }
}

/// The part that is killed.
pub fn child(folder: &Path, seed: u64) -> Result<(), String> {
    let mut output = std::io::stdout();
    play(folder, seed, |mark| {
        let line = format!("{mark}\n");
        output.write_all(line.as_bytes()).expect("the parent reads");
        output.flush().expect("the parent reads");
    })
}

/// Bytes of one record and the time to save it, with 480 units and buildings of eight players.
pub fn largest(folder: &Path) -> Result<(usize, Duration), String> {
    let mut random = Random::new(1);
    let small = random_setup(&mut random);
    let unit = small.data.unit_id("tank").expect("in the data files");
    let seats = (0..8).map(|seat| Seat {
        hq: Tile::new(0, seat * 8),
        buildings: Vec::new(),
        units: (0..59)
            .map(|unit_index| (unit, Tile::new(1 + unit_index % 60, seat * 8 + 1)))
            .collect(),
    });
    let setup = Setup {
        board: Board::filled(64, 64, Terrain::Plains),
        seats: seats.collect(),
        neutral: Vec::new(),
        ..small
    };
    let everyone = (0..8).map(PlayerId).collect();
    let session = Session::start(start(setup, vec![everyone], None));
    let mut room = Room::new(session.map_err(|error| format!("{error:?}"))?, 1);
    let saved = room.session.save_in(folder, NAME);
    saved.map_err(|error| error.to_string())?;
    room.connect_all()?;
    let file = folder.join(NAME).with_extension("save");
    let size = || fs::metadata(&file).map_or(0, |file| file.len());
    let (before, clock) = (size(), Instant::now());
    let mut steps = 0;
    while steps < 40 && room.act(&mut random)? {
        steps += 1;
    }
    let time = clock.elapsed() / steps;
    Ok(((size() - before) as usize / steps as usize, time))
}
