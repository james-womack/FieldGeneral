//! Saves survive a stop at any byte and never offer an older state.
use std::{fs, path::PathBuf};

use store::{Header, Save, SaveError, list};

/// A folder of its own for each test, empty at the start and removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("match.save")
    }

    fn create(&self) -> Save {
        Save::create(&self.0, "match", &header(), b"start", b"state 0").unwrap()
    }

    fn state(&self) -> Result<String, SaveError> {
        let (_, contents) = Save::open(&self.0, "match")?;
        assert_eq!(
            (contents.header, &contents.start[..]),
            (header(), &b"start"[..])
        );
        Ok(String::from_utf8(contents.state).unwrap())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn header() -> Header {
    Header {
        game_version: "0.1.0".into(),
        rules_version: 1,
        map: "Test".into(),
        players: vec!["Ann".into(), "Bo".into()],
    }
}

#[test]
fn the_newest_state_comes_back() {
    let folder = Folder::new("newest");
    let mut save = folder.create();
    for number in 1..=120 {
        save.add(format!("state {number}").as_bytes()).unwrap();
        if number % 17 == 0 {
            drop(save);
            assert_eq!(folder.state().unwrap(), format!("state {number}"));
            save = Save::open(&folder.0, "match").unwrap().0;
        }
    }
    drop(save);
    assert_eq!(folder.state().unwrap(), "state 120");
}

#[test]
fn a_stop_at_any_byte_loses_only_the_record_being_written() {
    let folder = Folder::new("any-byte");
    let mut save = folder.create();
    save.add(b"state 1").unwrap();
    let before = fs::read(folder.file()).unwrap().len();
    save.add(b"state 2").unwrap();
    drop(save);
    let whole = fs::read(folder.file()).unwrap();
    for length in before..=whole.len() {
        let expected = ["state 1", "state 2"][usize::from(length == whole.len())];
        fs::write(folder.file(), &whole[..length]).unwrap();
        assert_eq!(folder.state().unwrap(), expected, "cut at {length}");
        // A power cut can leave the full length with zeros in it.
        let mut zeros = whole[..length].to_vec();
        zeros.resize(whole.len(), 0);
        fs::write(folder.file(), &zeros).unwrap();
        assert_eq!(folder.state().unwrap(), expected, "zeros from {length}");
    }
}

#[test]
fn a_stop_while_swapping_keeps_the_old_file() {
    let folder = Folder::new("swap");
    let mut save = folder.create();
    save.add(b"state 1").unwrap();
    drop(save);
    fs::write(folder.0.join("match.new"), b"half a fi").unwrap();
    assert_eq!(folder.state().unwrap(), "state 1");
}

#[test]
fn damage_is_refused_and_never_answered_with_an_older_state() {
    let folder = Folder::new("damage");
    let mut save = folder.create();
    for number in 1..=3 {
        save.add(format!("state {number}\0").as_bytes()).unwrap();
    }
    drop(save);
    let whole = fs::read(folder.file()).unwrap();
    for index in 0..whole.len() {
        let mut bytes = whole.clone();
        bytes[index] ^= 0x10;
        fs::write(folder.file(), &bytes).unwrap();
        assert!(folder.state().is_err(), "byte {index}");
        // Refusing changes nothing, so the file can still be looked into.
        assert_eq!(fs::read(folder.file()).unwrap(), bytes);
    }
}

#[test]
fn only_one_game_can_have_a_match_open() {
    let folder = Folder::new("lock");
    let save = folder.create();
    assert!(matches!(folder.state(), Err(SaveError::InUse)));
    drop(save);
    assert_eq!(folder.state().unwrap(), "state 0");
    assert!(Save::create(&folder.0, "match", &header(), b"", b"").is_err());
}

#[test]
fn the_list_shows_every_save_and_deleting_leaves_nothing() {
    let folder = Folder::new("list");
    assert!(list(&folder.0.join("missing")).unwrap().is_empty());
    let save = folder.create();
    fs::write(folder.0.join("broken.save"), b"?").unwrap();
    let mut found = list(&folder.0).unwrap();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(matches!(found[0].header, Err(SaveError::Damaged)));
    assert_eq!(found[1].header.as_ref().unwrap(), &header());
    fs::remove_file(folder.0.join("broken.save")).unwrap();
    save.delete().unwrap();
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 0);
}

#[test]
fn names_cannot_leave_the_folder() {
    let folder = Folder::new("names");
    for name in ["", "../out", "a/b", "a.b"] {
        assert!(Save::create(&folder.0, name, &header(), b"", b"").is_err());
    }
}
