//! Random matches through a session on one and two devices, with saves and sudden stops (13.47).
use tools::{each, screens};

fn all(count: u64, second: bool) -> Vec<screens::Played> {
    let results = each(0, count, |seed| {
        screens::play(seed, second).map_err(|error| format!("seed {seed}: {error}"))
    });
    let results: Result<Vec<_>, String> = results.into_iter().collect();
    results.unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn stopping_a_match_on_one_device_never_takes_anything_back() {
    let played = all(60, false);
    let stops: usize = played.iter().map(|played| played.stops).sum();
    let timeouts: usize = played.iter().map(|played| played.timeouts).sum();
    assert!(
        stops > 300 && timeouts > 100,
        "{stops} stops, {timeouts} timeouts"
    );
}

#[test]
fn a_second_computer_sees_the_same_match_and_can_come_back() {
    let played = all(200, true);
    let stops: usize = played.iter().map(|played| played.stops).sum();
    assert!(stops > 1_000, "{stops} lost connections");
}
