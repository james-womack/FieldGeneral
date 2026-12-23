//! The folder with the player's maps.
use std::{env, fs, path::PathBuf, process};

use maps::{Map, MapId, crossroads, write};
use store::library::{self, MapError};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        Self(env::temp_dir().join(format!("field-general-library-{}-{name}", process::id())))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn map(number: u8) -> Map {
    let id = MapId::parse(&format!("00000000000000{number:02x}")).unwrap();
    crossroads().copy(id, "Mine", "Me").unwrap()
}

#[test]
fn every_save_is_a_version_and_ten_stay() {
    let folder = Folder::new("versions");
    let mut now = map(1);
    for version in 1..=13 {
        now = library::save(&folder.0, &now).unwrap();
        assert_eq!(now.version(), version);
    }
    let files = fs::read_dir(folder.0.join(now.id().as_str())).unwrap();
    assert_eq!(files.count(), 10);
    let found = library::list(&folder.0).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(*found[0].map.as_ref().unwrap().as_ref().unwrap(), now);
    // An older copy in memory never overwrites a newer version.
    assert_eq!(library::save(&folder.0, &map(1)).unwrap().version(), 14);
}

#[test]
fn a_backup_never_touches_the_saved_map() {
    let folder = Folder::new("backup");
    let saved = library::save(&folder.0, &map(1)).unwrap();
    let work = saved.copy(saved.id().clone(), "Changed", "Me").unwrap();
    library::back_up(&folder.0, &work).unwrap();
    library::back_up(&folder.0, &map(2)).unwrap();
    let found = library::list(&folder.0).unwrap();
    let one = found.iter().find(|entry| entry.id == *saved.id()).unwrap();
    assert_eq!(*one.map.as_ref().unwrap().as_ref().unwrap(), saved);
    assert_eq!(*one.backup.as_ref().unwrap().as_ref().unwrap(), work);
    let two = found.iter().find(|entry| entry.id != *saved.id()).unwrap();
    assert!(two.map.is_none() && two.backup.is_some());
    // Leaving without saving keeps the saved map and forgets one that never was.
    for entry in &found {
        library::drop_backup(&folder.0, &entry.id).unwrap();
    }
    let found = library::list(&folder.0).unwrap();
    assert!(found.len() == 1 && found[0].backup.is_none());
    library::back_up(&folder.0, &work).unwrap();
    library::save(&folder.0, &work).unwrap();
    assert!(library::list(&folder.0).unwrap()[0].backup.is_none());
}

#[test]
fn deleting_removes_one_map_and_no_foreign_file() {
    let folder = Folder::new("delete");
    let [one, two] = [1, 2].map(|number| library::save(&folder.0, &map(number)).unwrap());
    let mine = folder.0.join(one.id().as_str()).join("notes.txt");
    fs::write(&mine, "keep").unwrap();
    library::delete(&folder.0, one.id()).unwrap();
    let found = library::list(&folder.0).unwrap();
    assert!(found.len() == 1 && found[0].id == *two.id() && mine.exists());
    library::delete(&folder.0, two.id()).unwrap();
    assert!(!folder.0.join(two.id().as_str()).exists());
}

#[test]
fn damaged_and_foreign_files_are_listed_with_their_error() {
    let folder = Folder::new("damaged");
    assert!(library::list(&folder.0).unwrap().is_empty());
    fs::create_dir_all(folder.0.join("holiday pictures")).unwrap();
    let cases = [
        ("00000000000000a1", b"\xff\xfe".to_vec()),
        ("00000000000000a2", vec![b' '; maps::LARGEST + 5]),
        ("00000000000000a3", write(&map(1)).into_bytes()),
    ];
    for (name, bytes) in &cases {
        fs::create_dir_all(folder.0.join(name)).unwrap();
        fs::write(folder.0.join(name).join("1.ron"), bytes).unwrap();
    }
    let mut found = library::list(&folder.0).unwrap();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    let errors: Vec<_> = found
        .into_iter()
        .map(|entry| entry.map.unwrap().unwrap_err())
        .collect();
    assert!(matches!(errors[0], MapError::Read(_)));
    assert!(matches!(
        errors[1],
        MapError::Read(maps::ReadError::TooLarge)
    ));
    assert!(matches!(errors[2], MapError::WrongFolder));
}
