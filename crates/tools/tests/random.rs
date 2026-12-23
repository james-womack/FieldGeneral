//! Random play, repeat and hidden twin tests over many seeds (13.47).
use sim::Fingerprint;
use tools::{each, matches, twin};

#[test]
fn a_thousand_random_matches_end_and_repeat_exactly() {
    let results = each(0, 1000, |seed| {
        let record = matches::play(seed).map_err(|error| format!("seed {seed}: {error}"))?;
        matches::replay(&record).map_err(|error| format!("seed {seed}, replay: {error}"))?;
        let limit = record.setup.tick_limit.expect("random matches have one");
        assert!(record.end.outcome().is_some() && record.end.tick() <= limit);
        Ok((record.undos, record.captures))
    });
    let counts: Result<Vec<(usize, usize)>, String> = results.into_iter().collect();
    let counts = counts.unwrap_or_else(|error| panic!("{error}"));
    let undos: usize = counts.iter().map(|(undos, _)| undos).sum();
    let captures: usize = counts.iter().map(|(_, captures)| captures).sum();
    assert!(captures > 200, "capture was hardly tested: {captures}");
    assert!(undos > 10_000, "undo was hardly tested: {undos}");
}

#[test]
fn hidden_twins_look_the_same_to_the_player_who_cannot_see() {
    let results = each(0, 500, |seed| {
        twin::compare(seed, 30).map_err(|error| format!("seed {seed}: {error}"))
    });
    let different: Result<Vec<bool>, String> = results.into_iter().collect();
    let different = different.unwrap_or_else(|error| panic!("{error}"));
    let hidden = different.iter().filter(|&&differs| differs).count();
    assert!(hidden > 450, "too few pairs hid anything: {hidden}");
}

#[test]
fn enemies_in_the_woods_look_the_same_as_empty_woods() {
    let results = each(0, 500, |seed| {
        twin::compare_woods(seed, 30).map_err(|error| format!("seed {seed}: {error}"))
    });
    let different: Result<Vec<bool>, String> = results.into_iter().collect();
    let different = different.unwrap_or_else(|error| panic!("{error}"));
    let hidden = different.iter().filter(|&&differs| differs).count();
    assert!(hidden > 450, "too few pairs hid anything: {hidden}");
}

#[test]
fn submarines_under_water_look_the_same_as_an_empty_sea() {
    let results = each(0, 500, |seed| {
        twin::compare_sea(seed, 30).map_err(|error| format!("seed {seed}: {error}"))
    });
    let passes: Result<Vec<usize>, String> = results.into_iter().collect();
    let passes = passes.unwrap_or_else(|error| panic!("{error}"));
    let near = passes.iter().filter(|&&passes| passes > 2).count();
    assert!(near > 250, "too few came near the shore: {near}");
}

#[test]
fn a_hidden_economy_looks_the_same_as_an_idle_one() {
    let results = each(0, 500, |seed| {
        twin::compare_economy(seed, 30).map_err(|error| format!("seed {seed}: {error}"))
    });
    let different: Result<Vec<bool>, String> = results.into_iter().collect();
    let different = different.unwrap_or_else(|error| panic!("{error}"));
    let hidden = different.iter().filter(|&&differs| differs).count();
    assert!(hidden > 450, "too few pairs hid anything: {hidden}");
}

#[test]
fn hidden_captures_look_the_same_to_an_uninvolved_player() {
    let results = each(0, 800, |seed| {
        twin::compare_captures(seed, 60).map_err(|error| format!("seed {seed}: {error}"))
    });
    let more: Result<Vec<usize>, String> = results.into_iter().collect();
    let more = more.unwrap_or_else(|error| panic!("{error}"));
    let hidden = more.iter().filter(|&&more| more > 0).count();
    assert!(hidden > 150, "too few pairs hid a capture: {hidden}");
}

/// The same value on every system and in every build. Rules and state changes alter it on purpose.
/// Then check that nothing else did, and store the new one.
#[test]
fn twenty_matches_give_the_stored_fingerprint() {
    let ends = each(0, 20, |seed| {
        let record = matches::play(seed).unwrap_or_else(|error| panic!("seed {seed}: {error}"));
        (record.marks, record.logs)
    });
    let found = Fingerprint::of(&ends).to_string();
    assert_eq!(
        found,
        "1d1508a2cfb3257d6177ae09ec0f2b5888b95eeaebb06544da33f772399022cd"
    );
}
