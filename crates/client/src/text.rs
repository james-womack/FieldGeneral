//! Every word on the screen comes from the text file (13.44).

use bevy::prelude::Resource;
use rules::data::{BUILT_IN, Data, Names};
use serde::Deserialize;

macro_rules! words {
    ($($name:ident)*) => {
        /// One field for every entry, so a missing or misspelled one stops the build's tests.
        #[derive(Debug, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct Words { $(pub $name: String,)* }
    };
}

words! {
    title north player hq neutral ready_title ready_note ready wait_title
    end end_unused undo undo_list undo_nothing next capture rest wake skip go_on
    your_turn waiting connection_lost no_timer ticks_left
    health ap points remaining frozen speed sight weapon last_seen resting skipped attacked
    out_of_ap capture_half occupied
    move_preview move_targets old_information attack_preview destroys press_again cannot_attack
    limit_unarmed limit_hq limit_sight limit_range limit_target limit_immune limit_ap
    route_far route_blocked route_taken
    lock_sighting lock_contact lock_attack lock_needed lock_ended needed_by
    undo_line undo_line_blocked refused refused_waiting save_failed
    note_your_hit note_your_loss note_hit note_kill note_sighted note_contact
    note_capture_ordered note_capture_started note_capture_warning note_captured note_lost_hq
    note_occupied note_occupying note_released note_woke_hit note_woke_seen note_skipped
    note_eliminated note_timer
    over_won over_hq over_units over_nobody over_limit quit key_note
}

#[derive(Debug, Resource)]
pub struct Text {
    pub words: Words,
    pub names: Names,
}

impl Text {
    pub fn load() -> Self {
        let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
        Self {
            words: ron::from_str(include_str!("../text/en.ron")).expect("en.ron is correct"),
            names: Names::load(&BUILT_IN, &data).expect("the built-in names are correct"),
        }
    }
}

/// Puts values where the text has `{}`.
pub fn fill(text: &str, values: &[&dyn std::fmt::Display]) -> String {
    let mut parts = text.split("{}");
    let mut found = parts.next().unwrap_or_default().to_owned();
    let mut values = values.iter();
    for part in parts {
        if let Some(value) = values.next() {
            found.push_str(&value.to_string());
        }
        found.push_str(part);
    }
    debug_assert!(values.next().is_none(), "{text:?} has too few places");
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_file_has_every_entry() {
        Text::load();
        assert_eq!(fill("{} of {}", &[&1, &"two"]), "1 of two");
    }
}
