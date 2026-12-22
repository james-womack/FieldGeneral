//! Command line for checks that need no graphics.

use std::{env, process::ExitCode};

use rules::actor::{Defeat, Outcome};
use tools::{each, matches, twin};

const HELP: &str = "\
tools random [matches] [first seed]   play random matches, replay each and compare
tools twins [pairs] [first seed]      compare matches that differ only in hidden play";

fn main() -> ExitCode {
    let words: Vec<String> = env::args().skip(1).collect();
    let number = |index: usize, normal: u64| match words.get(index) {
        Some(word) => word
            .parse()
            .map_err(|_| format!("{word:?} is not a number")),
        None => Ok(normal),
    };
    let done = match words.first().map(String::as_str) {
        Some("random") => {
            number(1, 1000).and_then(|count| number(2, 0).and_then(|seed| random(count, seed)))
        }
        Some("twins") => {
            number(1, 200).and_then(|count| number(2, 0).and_then(|seed| twins(count, seed)))
        }
        _ => Err(HELP.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn random(count: u64, first: u64) -> Result<(), String> {
    let results = each(first, count, |seed| {
        let record = matches::play(seed).map_err(|error| format!("seed {seed}: {error}"))?;
        matches::replay(&record).map_err(|error| format!("seed {seed}, replay: {error}"))?;
        let outcome = record.end.outcome();
        let outcome = outcome.ok_or_else(|| format!("seed {seed} stopped without a result"))?;
        let turns = matches::turns(&record);
        Ok::<_, String>((
            outcome,
            record.commands.len(),
            turns,
            record.undos,
            record.captures,
        ))
    });
    let (mut hqs, mut units, mut limit, mut nobody) = (0, 0, 0, 0);
    let (mut commands, mut turns, mut undos, mut captures) = (0, 0, 0, 0);
    for result in results {
        let (outcome, more_commands, more_turns, more_undos, more_captures) = result?;
        match outcome {
            Outcome::Won {
                by: Defeat::HqCaptured,
                ..
            } => hqs += 1,
            Outcome::Won {
                by: Defeat::NoUnits,
                ..
            } => units += 1,
            Outcome::TickLimit => limit += 1,
            Outcome::NobodyLeft => nobody += 1,
        }
        commands += more_commands;
        turns += more_turns;
        undos += more_undos;
        captures += more_captures;
    }
    println!(
        "{count} matches: {hqs} won by HQ capture, {units} by destroying the last units, {limit} at the tick limit, {nobody} with nobody left"
    );
    println!(
        "{commands} commands, {turns} turns, {undos} undos, {captures} captures, every replay the same"
    );
    Ok(())
}

fn twins(count: u64, first: u64) -> Result<(), String> {
    let results = each(first, count, |seed| {
        twin::compare(seed, 30).map_err(|error| format!("seed {seed}: {error}"))
    });
    let mut different = 0;
    for differs in results {
        different += u64::from(differs?);
    }
    println!("{count} pairs looked the same, {different} of them with different hidden states");
    let results = each(first, count, |seed| {
        twin::compare_captures(seed, 30).map_err(|error| format!("seed {seed}, capture: {error}"))
    });
    let mut different = 0;
    for more in results {
        different += u64::from(more? > 0);
    }
    println!(
        "{count} pairs with hidden captures looked the same, {different} with a different number"
    );
    Ok(())
}
