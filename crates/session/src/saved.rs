//! What a save holds, and going on with one (9.37, 13.28).

use std::{
    fmt,
    hash::{BuildHasher, RandomState},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use filter::Viewer;
use rules::command::PlayerId;
use serde::{Deserialize, Serialize};
use sim::{Now, Setup, State};
use store::{Header, Save, SaveError};
use view::message::{Match, ToDevice};

use crate::{
    Seat, Session,
    clock::{Stage, TurnClock},
};

/// Raise this when the same commands could give another result (13.32).
const RULES_VERSION: u32 = 2;

/// The part that never changes, borrowed for writing and owned for reading.
#[derive(Serialize)]
struct FixedRef<'a> {
    info: &'a Match,
    setup: &'a Setup,
}

#[derive(Deserialize)]
struct Fixed {
    info: Match,
    setup: Setup,
}

/// Everything that changes, whole in every record. It holds results and not commands, so a later
/// version of the rules can never replay a shot into something else.
#[derive(Serialize)]
struct ChangingRef<'a> {
    now: &'a Now,
    viewers: &'a [Viewer],
    seats: &'a [Seat],
    clock: &'a Option<TurnClock>,
}

#[derive(Deserialize)]
struct Changing {
    now: Now,
    viewers: Vec<Viewer>,
    seats: Vec<Seat>,
    clock: Option<TurnClock>,
}

#[derive(Debug)]
pub enum ResumeError {
    Save(SaveError),
    /// The file is whole, but this version of the game cannot read what is inside.
    OtherVersion(String),
}

impl fmt::Display for ResumeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => error.fmt(f),
            Self::OtherVersion(version) => write!(f, "the save is from version {version}"),
        }
    }
}

impl std::error::Error for ResumeError {}

impl From<SaveError> for ResumeError {
    fn from(error: SaveError) -> Self {
        Self::Save(error)
    }
}

/// Goes on with a saved match on one device. Every seat is asked for **Ready** first.
pub fn resume(folder: &Path, name: &str) -> Result<Session, ResumeError> {
    let (save, contents) = Save::open(folder, name)?;
    let other = |_| ResumeError::OtherVersion(contents.header.game_version.clone());
    let fixed: Fixed = postcard::from_bytes(&contents.start).map_err(other)?;
    let changing: Changing = postcard::from_bytes(&contents.state).map_err(other)?;
    let state = State::restore(fixed.setup, changing.now);
    // Time already used stays used. What was on the screen may have to be played again.
    let clock = changing.clock.map(|clock| TurnClock {
        stage: match clock.stage {
            Stage::Playback(left) => Stage::Playback(left),
            Stage::Running => Stage::Playback(0),
        },
        paused: false,
        ..clock
    });
    let everyone: Vec<PlayerId> = state.players().collect();
    let mut session = Session::with(
        fixed.info,
        state,
        changing.viewers,
        changing.seats,
        clock,
        vec![everyone],
    );
    session.save = Some(save);
    Ok(session)
}

impl Session {
    /// Saves the match here from now on. Only for a match on one device: with a second computer
    /// the host keeps no file (13.29).
    pub fn save_in(&mut self, folder: &Path, name: &str) -> Result<(), SaveError> {
        assert!(self.one_device(), "only a match on one device is saved");
        let header = Header {
            game_version: env!("CARGO_PKG_VERSION").into(),
            rules_version: RULES_VERSION,
            map: self.info.map.clone(),
            players: self
                .info
                .players
                .iter()
                .map(|person| person.name.clone())
                .collect(),
        };
        let fixed = FixedRef {
            info: &self.info,
            setup: self.state.setup(),
        };
        let save = Save::create(folder, name, &header, &bytes(&fixed), &self.changing())?;
        self.save = Some(save);
        Ok(())
    }

    fn changing(&self) -> Vec<u8> {
        bytes(&ChangingRef {
            now: self.state.now(),
            viewers: &self.viewers,
            seats: &self.seats,
            clock: &self.clock,
        })
    }

    /// Writes every accepted command, so also every permanent one, before it is shown.
    pub(crate) fn write(&mut self) {
        let state = self.changing();
        let Some(save) = &mut self.save else {
            return;
        };
        let failed = save.add(&state).is_err();
        if failed && !self.save_failed {
            self.send(0, ToDevice::SaveFailed);
        }
        self.save_failed = failed;
    }

    /// The program is closing or the match is left. A match that is over needs no save.
    pub fn quit(mut self) -> Result<(), SaveError> {
        let state = self.changing();
        match self.save.take() {
            Some(save) if self.state.outcome().is_some() => save.delete(),
            Some(mut save) => save.rewrite(&state),
            None => Ok(()),
        }
    }
}

fn bytes(value: &impl Serialize) -> Vec<u8> {
    postcard::to_allocvec(value).expect("plain values can always be written")
}

/// An unpredictable seed. The standard library's map keys are its only source of randomness.
pub fn new_seed() -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    let time = SystemTime::now().duration_since(UNIX_EPOCH);
    hasher.update(&time.unwrap_or_default().as_nanos().to_le_bytes());
    for number in 0..4_u8 {
        hasher.update(&RandomState::new().hash_one(number).to_le_bytes());
    }
    *hasher.finalize().as_bytes()
}

/// A file name that no other match has.
pub fn new_name() -> String {
    new_seed()[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
