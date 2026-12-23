//! Save files (13.28), and the player's maps in [`library`]. One save file per match: a start, one full state and a small record after every
//! change. Everything but the header is a sealed block that this crate does not read.
//!
//! A record is on the disk before anyone is shown what it holds. So whatever stops the program,
//! the newest whole record has everything a player ever saw.
#![forbid(unsafe_code)]

pub mod library;

use std::{
    ffi::OsStr,
    fmt,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

use serde::{Deserialize, Serialize};

const MAGIC: &[u8; 8] = b"FGSAVE\r\n";
/// Raise this when anything in a save changes shape. Until the first playtest an old save may then
/// be refused (13.32).
pub const FORMAT: u16 = 2;
/// Records before a new file is written.
const RECORDS: u32 = 50;
/// Length, its own check and the checksum of the contents.
const FRAME: usize = 4 + 4 + 16;
/// Ends every block. A file that ends in zeros instead was cut off by a power failure.
const END: u8 = 0xe5;

/// What the list of saves shows. Nothing in it is hidden from any player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    pub game_version: String,
    pub rules_version: u32,
    pub map: String,
    pub players: Vec<String>,
}

#[derive(Debug)]
pub enum SaveError {
    Io(io::Error),
    /// Not a save, or damaged. An older state in it is never offered instead.
    Damaged,
    /// From a version of the game with another format.
    OtherFormat(u16),
    /// Another running game has this match open.
    InUse,
}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Damaged => f.write_str("the save is damaged"),
            Self::OtherFormat(found) => {
                write!(f, "the save has format {found}, this game reads {FORMAT}")
            }
            Self::InUse => f.write_str("the match is open in another game"),
        }
    }
}

impl std::error::Error for SaveError {}

/// One saved match, open for writing.
#[derive(Debug)]
pub struct Save {
    path: PathBuf,
    file: File,
    /// Header and start, written again with every new file.
    fixed: Vec<u8>,
    records: u32,
    /// A failed write may have left part of a record, so the next one goes to a new file.
    broken: bool,
    /// Held while the match is open. The save itself is replaced, so it cannot carry the lock.
    _lock: File,
}

/// A save as read from the disk.
#[derive(Debug, PartialEq, Eq)]
pub struct Contents {
    pub header: Header,
    pub start: Vec<u8>,
    /// The newest state.
    pub state: Vec<u8>,
}

/// One line in the list of saves.
#[derive(Debug)]
pub struct Entry {
    pub name: String,
    pub header: Result<Header, SaveError>,
    pub changed: SystemTime,
}

impl Save {
    /// Starts the file of a new match. `name` becomes its file name.
    pub fn create(
        folder: &Path,
        name: &str,
        header: &Header,
        start: &[u8],
        state: &[u8],
    ) -> Result<Self, SaveError> {
        fs::create_dir_all(folder)?;
        let path = place(folder, name)?;
        let lock = lock(&path)?;
        if path.try_exists()? {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists).into());
        }
        let mut fixed = MAGIC.to_vec();
        fixed.extend(FORMAT.to_le_bytes());
        let header = postcard::to_allocvec(header).map_err(io::Error::other)?;
        frame(&mut fixed, &header)?;
        frame(&mut fixed, start)?;
        let file = write_whole(&path, &fixed, state)?;
        Ok(Self {
            path,
            file,
            fixed,
            records: 0,
            broken: false,
            _lock: lock,
        })
    }

    /// Opens a match to go on with it. Whatever an interrupted write left is dropped.
    pub fn open(folder: &Path, name: &str) -> Result<(Self, Contents), SaveError> {
        let path = place(folder, name)?;
        // Before the lock, which would leave a file behind for a save that is not there.
        fs::metadata(&path)?;
        let lock = lock(&path)?;
        let bytes = fs::read(&path)?;
        let (contents, fixed) = read(&bytes)?;
        let fixed = bytes[..fixed].to_vec();
        let file = write_whole(&path, &fixed, &contents.state)?;
        let save = Self {
            path,
            file,
            fixed,
            records: 0,
            broken: false,
            _lock: lock,
        };
        Ok((save, contents))
    }

    /// Adds the newest state. It is on the disk when this returns.
    pub fn add(&mut self, state: &[u8]) -> Result<(), SaveError> {
        if self.broken || self.records >= RECORDS {
            return self.rewrite(state);
        }
        let mut record = Vec::with_capacity(FRAME + state.len());
        frame(&mut record, state)?;
        // One call, so a stop in between leaves only a cut off end.
        let done = self.file.write_all(&record);
        if let Err(error) = done.and_then(|()| self.file.sync_data()) {
            self.broken = true;
            return Err(error.into());
        }
        self.records += 1;
        Ok(())
    }

    /// Writes a new file with only this state and swaps it in.
    pub fn rewrite(&mut self, state: &[u8]) -> Result<(), SaveError> {
        self.file = write_whole(&self.path, &self.fixed, state)?;
        self.records = 0;
        self.broken = false;
        Ok(())
    }

    /// Deletes the save of a match that is over.
    pub fn delete(self) -> Result<(), SaveError> {
        fs::remove_file(&self.path)?;
        // Without the save these mean nothing, so leaving one behind does no harm.
        let _ = fs::remove_file(self.path.with_extension("new"));
        let _ = fs::remove_file(self.path.with_extension("lock"));
        Ok(())
    }
}

/// Every save in the folder, newest first. Damaged ones are listed with their error.
pub fn list(folder: &Path) -> io::Result<Vec<Entry>> {
    let files = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        files => files?,
    };
    let mut found = Vec::new();
    for file in files {
        let file = file?;
        let path = file.path();
        if path.extension() != Some(OsStr::new("save")) {
            continue;
        }
        let Some(name) = path.file_stem().and_then(OsStr::to_str) else {
            continue;
        };
        found.push(Entry {
            name: name.to_owned(),
            header: fs::read(&path)
                .map_err(SaveError::from)
                .and_then(|bytes| Ok(read(&bytes)?.0.header)),
            changed: file.metadata()?.modified()?,
        });
    }
    found.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| a.name.cmp(&b.name)));
    Ok(found)
}

/// Names are made by the game, so anything that could leave the folder is a mistake.
fn place(folder: &Path, name: &str) -> io::Result<PathBuf> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    if name.is_empty() || !name.bytes().all(plain) {
        return Err(io::ErrorKind::InvalidFilename.into());
    }
    Ok(folder.join(name).with_extension("save"))
}

fn lock(path: &Path) -> Result<File, SaveError> {
    let mut options = OpenOptions::new();
    let options = options.create(true).truncate(false).write(true);
    let file = options.open(path.with_extension("lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(SaveError::InUse),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

/// Writes a complete file beside the old one, then replaces it in one step. Returns it for adding
/// records.
fn write_whole(path: &Path, fixed: &[u8], state: &[u8]) -> Result<File, SaveError> {
    let mut bytes = fixed.to_vec();
    frame(&mut bytes, state)?;
    replace(path, &bytes)?;
    Ok(OpenOptions::new().append(true).open(path)?)
}

/// Writes beside the old file, then takes its place in one step.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let new = path.with_extension("new");
    let mut file = File::create(&new)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&new, path)?;
    // The new name must survive a power cut too. Windows has no such call for folders.
    #[cfg(unix)]
    if let Some(folder) = path.parent() {
        File::open(folder)?.sync_all()?;
    }
    Ok(())
}

fn frame(bytes: &mut Vec<u8>, contents: &[u8]) -> io::Result<()> {
    let length = u32::try_from(contents.len()).map_err(io::Error::other)?;
    let length = length.to_le_bytes();
    bytes.extend(length);
    bytes.extend(&blake3::hash(&length).as_bytes()[..4]);
    bytes.extend(&blake3::hash(contents).as_bytes()[..16]);
    bytes.extend(contents);
    bytes.push(END);
    Ok(())
}

enum Frame<'a> {
    /// The contents and what follows them.
    Whole(&'a [u8], &'a [u8]),
    /// The end of the file is missing, as an interrupted write leaves it.
    Cut,
    Damaged,
}

fn unframe(bytes: &[u8]) -> Frame<'_> {
    // After a power cut a file can have its new length but zeros at the end.
    let broken = match bytes.last() {
        Some(0) => Frame::Cut,
        _ => Frame::Damaged,
    };
    let Some((front, rest)) = bytes.split_at_checked(FRAME) else {
        return Frame::Cut;
    };
    let (length, checks) = front.split_at(4);
    if blake3::hash(length).as_bytes()[..4] != checks[..4] {
        return broken;
    }
    let length = u32::from_le_bytes(length.try_into().expect("four bytes"));
    let Some((contents, after)) = rest.split_at_checked(length as usize) else {
        return Frame::Cut;
    };
    let Some((end, after)) = after.split_first() else {
        return Frame::Cut;
    };
    match *end == END && blake3::hash(contents).as_bytes()[..16] == checks[4..] {
        true => Frame::Whole(contents, after),
        false => broken,
    }
}

/// Reads a whole file. Also returns the length of its fixed part.
fn read(bytes: &[u8]) -> Result<(Contents, usize), SaveError> {
    let rest = bytes.strip_prefix(MAGIC).ok_or(SaveError::Damaged)?;
    let (format, rest) = rest.split_first_chunk().ok_or(SaveError::Damaged)?;
    let format = u16::from_le_bytes(*format);
    if format != FORMAT {
        return Err(SaveError::OtherFormat(format));
    }
    let whole = |bytes| match unframe(bytes) {
        Frame::Whole(contents, rest) => Ok((contents, rest)),
        // The file only got its name once these were on the disk.
        Frame::Cut | Frame::Damaged => Err(SaveError::Damaged),
    };
    let (header, rest) = whole(rest)?;
    let header = postcard::from_bytes(header).map_err(|_| SaveError::Damaged)?;
    let (start, rest) = whole(rest)?;
    let fixed = bytes.len() - rest.len();
    let (mut state, mut rest) = whole(rest)?;
    while !rest.is_empty() {
        match unframe(rest) {
            Frame::Whole(newer, after) => (state, rest) = (newer, after),
            Frame::Cut => break,
            Frame::Damaged => return Err(SaveError::Damaged),
        }
    }
    let contents = Contents {
        header,
        start: start.to_vec(),
        state: state.to_vec(),
    };
    Ok((contents, fixed))
}
