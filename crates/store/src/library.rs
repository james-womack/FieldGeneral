//! The player's own maps (13.31): one folder for each, named by its ID, with a file for every
//! version it keeps and at most one backup of unsaved work.
//!
//! Every file is written beside the old one and swapped in, so a crash leaves the old or the new
//! one whole. Only [`save`] changes the map. The backup never becomes a version by itself (10.24).

use std::{
    ffi::OsStr,
    fmt,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};

use maps::{LARGEST, Map, MapId, ReadError, read, write};

use crate::replace;

/// Saved versions that are kept (10.29).
const VERSIONS: usize = 10;
const BACKUP: &str = "backup.ron";

#[derive(Debug)]
pub enum MapError {
    Io(io::Error),
    Read(ReadError),
    /// The file holds another map than its folder says.
    WrongFolder,
}

impl From<io::Error> for MapError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ReadError> for MapError {
    fn from(error: ReadError) -> Self {
        Self::Read(error)
    }
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Read(error) => error.fmt(f),
            Self::WrongFolder => f.write_str("the file belongs to another map"),
        }
    }
}

impl std::error::Error for MapError {}

/// One map in the list.
#[derive(Debug)]
pub struct MapEntry {
    pub id: MapId,
    /// The newest version. `None` if it was never saved and only a backup is left.
    pub map: Option<Result<Map, MapError>>,
    /// Unsaved work that a crash left behind.
    pub backup: Option<Result<Map, MapError>>,
    pub changed: SystemTime,
}

/// Every map in the folder, the last changed first.
pub fn list(folder: &Path) -> io::Result<Vec<MapEntry>> {
    let files = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        files => files?,
    };
    let mut found = Vec::new();
    for file in files {
        let name = file?.file_name();
        // Anything else in the folder is none of the game's business.
        let Some(id) = name.to_str().and_then(MapId::parse) else {
            continue;
        };
        let home = home(folder, &id);
        let newest = versions(&home)?.pop().map(|(_, path)| path);
        let backup = home.join(BACKUP);
        let backup = backup.try_exists()?.then_some(backup);
        let times = [&newest, &backup].into_iter().flatten();
        let times = times.filter_map(|path| fs::metadata(path).ok()?.modified().ok());
        let Some(changed) = times.max() else {
            continue;
        };
        found.push(MapEntry {
            map: newest.map(|path| open(&path, &id)),
            backup: backup.map(|path| open(&path, &id)),
            id,
            changed,
        });
    }
    found.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| a.id.cmp(&b.id)));
    Ok(found)
}

/// Writes the next version and drops the backup and versions that are too old. Returns the map
/// with its new number.
pub fn save(folder: &Path, map: &Map) -> Result<Map, MapError> {
    let home = home(folder, map.id());
    fs::create_dir_all(&home)?;
    let mut old = versions(&home)?;
    let last = old.last().map_or(0, |(number, _)| *number);
    let next = last.max(map.version()).checked_add(1);
    let next = next.ok_or_else(|| io::Error::other("no version number is left"))?;
    let map = map.clone().with_version(next);
    replace(&home.join(format!("{next}.ron")), write(&map).as_bytes())?;
    // The new version is safe now. What is left behind does no harm.
    let _ = fs::remove_file(home.join(BACKUP));
    let extra = (old.len() + 1).saturating_sub(VERSIONS);
    for (_, path) in old.drain(..extra) {
        let _ = fs::remove_file(path);
    }
    Ok(map)
}

/// Keeps unsaved work for after a crash.
pub fn back_up(folder: &Path, map: &Map) -> Result<(), MapError> {
    let home = home(folder, map.id());
    fs::create_dir_all(&home)?;
    Ok(replace(&home.join(BACKUP), write(map).as_bytes())?)
}

/// The player left the editor and wants none of the unsaved work.
pub fn drop_backup(folder: &Path, id: &MapId) -> io::Result<()> {
    let home = home(folder, id);
    match fs::remove_file(home.join(BACKUP)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        done => done?,
    }
    // Only an empty folder goes, so a saved map stays.
    let _ = fs::remove_dir(home);
    Ok(())
}

/// Removes a map with all its versions, and nothing the game did not write.
pub fn delete(folder: &Path, id: &MapId) -> io::Result<()> {
    let home = home(folder, id);
    for (_, path) in versions(&home)? {
        fs::remove_file(path)?;
    }
    drop_backup(folder, id)
}

/// An ID has only letters and digits, so this never leaves the folder.
fn home(folder: &Path, id: &MapId) -> PathBuf {
    folder.join(id.as_str())
}

/// Every version on the disk, the oldest first.
fn versions(home: &Path) -> io::Result<Vec<(u32, PathBuf)>> {
    let files = match fs::read_dir(home) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        files => files?,
    };
    let mut found = Vec::new();
    for file in files {
        let path = file?.path();
        let number = path.file_stem().and_then(OsStr::to_str);
        let number = number.and_then(|name| name.parse().ok());
        if let Some(number) = number.filter(|_| path.extension() == Some(OsStr::new("ron"))) {
            found.push((number, path));
        }
    }
    found.sort();
    Ok(found)
}

fn open(path: &Path, id: &MapId) -> Result<Map, MapError> {
    let mut bytes = Vec::new();
    // One byte more than allowed is enough to notice.
    File::open(path)?
        .take(LARGEST as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > LARGEST {
        return Err(ReadError::TooLarge.into());
    }
    let text = String::from_utf8(bytes);
    let text = text.map_err(|_| ReadError::NotAMap("it is not text".into()))?;
    let map = read(&text)?;
    match map.id() == id {
        true => Ok(map),
        false => Err(MapError::WrongFolder),
    }
}
