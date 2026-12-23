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
    title north hq neutral ready_title ready_note ready wait_title
    end end_unused undo undo_list undo_nothing next capture rest wake skip go_on
    your_turn waiting connection_lost no_timer ticks_left
    health ap points remaining frozen speed sight weapon_range of span land cover cover_value entry hidden move_land move_open move_hidden last_seen resting skipped attacked
    out_of_ap capture_half occupied
    move_preview move_targets old_information attack_preview destroys press_again cannot_attack
    limit_unarmed limit_hq limit_sight limit_range limit_blocked limit_target limit_immune limit_ap
    route_far route_blocked route_taken
    lock_sighting lock_contact lock_attack lock_needed lock_ended needed_by
    undo_line undo_line_blocked refused refused_waiting save_failed
    note_your_hit note_your_loss note_hit note_kill note_sighted note_contact
    note_capture_ordered note_capture_started note_capture_warning note_captured note_lost_hq
    note_occupied note_occupying note_released note_woke_hit note_woke_seen note_skipped
    note_eliminated note_timer
    over_won over_hq over_units over_nobody over_limit over_stalemate quit key_note
    menu_continue menu_shared menu_network menu_saves menu_back menu_map
    menu_west menu_east menu_color menu_your_color menu_their_color menu_timer
    menu_pace menu_base menu_bonus menu_seconds menu_limit menu_ticks
    menu_off menu_names menu_start menu_save menu_save_bad menu_network_note
    menu_name menu_host menu_address menu_join menu_host_note menu_guest_here menu_guest_checks
    menu_guest_away menu_side menu_side_west menu_side_east menu_joining menu_joined
    menu_paused menu_open menu_saved menu_leave_host menu_leave_guest menu_leave
    menu_not_saved menu_not_opened menu_speed menu_text_size menu refusal_version
    refusal_name refusal_full refusal_started failed_address failed_answer failed_port failed_map
    speed_normal speed_fast speed_instant speed_button color_blue color_red
    color_green color_purple pace_fast pace_standard pace_slow pace_custom
    ago_now ago_minutes ago_hours ago_days since_title close
    waypoint host_lost
    menu_settings menu_on group_player group_display group_camera group_accessibility
    menu_portraits menu_fullscreen menu_moving menu_edge menu_shake menu_blur menu_player_note menu_speed_note
    group_sound menu_headphones menu_headphones_note menu_sound_note
    sound_all sound_music sound_environment sound_effects sound_voices sound_alerts sound_menus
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
