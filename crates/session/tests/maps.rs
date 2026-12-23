//! Matches from map files, and saves that keep their map (13.28, 10.29).
use std::{env, fs, process};

use maps::{Map, crossroads, read, write};
use rules::command::PlayerId;
use session::{Session, resume, skirmish};
use view::message::{Color, Person};

fn lobby() -> skirmish::Lobby {
    let person = |name: &str, color| Person {
        name: name.into(),
        color,
    };
    skirmish::Lobby {
        players: vec![person("One", Color::Blue), person("Two", Color::Red)],
        timer: None,
        tick_limit: None,
        money: 800,
        devices: vec![vec![PlayerId(0), PlayerId(1)]],
    }
}

fn changed(from: &str, to: &str) -> Map {
    read(&write(&crossroads()).replacen(from, to, 1)).unwrap()
}

#[test]
fn a_save_keeps_the_exact_map_it_started_with() {
    let folder = env::temp_dir().join(format!("field-general-map-{}", process::id()));
    let map = changed("............", "ff^^uuhhss::");
    let start = skirmish::start(&map, lobby()).unwrap();
    let board = start.setup.board.clone();
    assert_ne!(
        board,
        skirmish::start(&crossroads(), lobby()).unwrap().setup.board
    );
    let mut session = Session::start(start).unwrap();
    session.save_in(&folder, "match").unwrap();
    // The map itself changes and goes. The save has no link to it.
    drop((map, session));
    let session = resume(&folder, "match").unwrap();
    assert_eq!(*session.state().board(), board);
    drop(session);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_map_with_errors_starts_no_match() {
    let map = changed("(kind: \"hq\", seat: Some(1), x: 1, y: 5),", "");
    let errors = skirmish::start(&map, lobby()).unwrap_err();
    assert_eq!(errors.len(), 1);
}
