//! Random matches, replays and comparisons (13.47). The command line and the tests share them.

pub mod choose;
pub mod kill;
pub mod land;
pub mod matches;
pub mod random;
pub mod screens;
pub mod twin;

use std::{
    sync::atomic::{AtomicU64, Ordering},
    thread,
};

/// Runs one check for every seed on up to half the processors, and returns the results in order of
/// seed. Every match is independent, so the number of threads changes nothing.
pub fn each<T: Send>(first: u64, count: u64, check: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let threads = thread::available_parallelism().map_or(1, |count| count.get().div_ceil(2));
    let next = AtomicU64::new(first);
    let mut found: Vec<(u64, T)> = thread::scope(|scope| {
        let work = || {
            let mut found = Vec::new();
            loop {
                let seed = next.fetch_add(1, Ordering::Relaxed);
                if seed >= first + count {
                    return found;
                }
                found.push((seed, check(seed)));
            }
        };
        let running: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let results = running
            .into_iter()
            .map(|thread| thread.join().expect("no check stops"));
        results.flatten().collect()
    });
    found.sort_by_key(|(seed, _)| *seed);
    found.into_iter().map(|(_, result)| result).collect()
}
