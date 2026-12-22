//! In a program of its own. Starting a process copies this one's file locks for a moment, which
//! other tests that open saves would notice.
use tools::{each, kill, screens::Folder};

#[test]
fn killing_the_program_never_takes_back_what_was_shown() {
    let results = each(0, 60, |seed| {
        let folder = Folder::new();
        let words = ["play-until-killed"];
        kill::check(env!("CARGO_BIN_EXE_tools"), &words, folder.path(), seed)
            .map_err(|error| format!("seed {seed}: {error}"))
    });
    let steps: Result<Vec<usize>, String> = results.into_iter().collect();
    let steps = steps.unwrap_or_else(|error| panic!("{error}"));
    let during = steps.iter().filter(|&&steps| steps > 0).count();
    assert!(during > 20, "only {during} were killed while playing");
}
