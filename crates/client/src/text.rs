//! Every word on the screen comes from the text file (13.44).

use std::{collections::BTreeMap, fmt};

use bevy::prelude::Resource;
use rules::data::{BUILT_IN, Data, Names};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};

macro_rules! words {
    ($($name:ident)*) => {
        /// One field for every entry, so a missing or misspelled one stops the build's tests.
        #[derive(Debug, Default)]
        pub struct Words { $(pub $name: String,)* }

        impl Words {
            fn entries(&mut self) -> BTreeMap<&'static str, &mut String> {
                BTreeMap::from([$((stringify!($name), &mut self.$name),)*])
            }
        }
    };
}

/// Reads the entries in a loop. The compiler needs minutes for a derived reader with this many
/// fields, since it is a single function.
impl<'de> Deserialize<'de> for Words {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Name(String);
        struct NameVisitor;
        struct WordsVisitor;

        impl<'de> Deserialize<'de> for Name {
            fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                from.deserialize_identifier(NameVisitor)
            }
        }

        impl Visitor<'_> for NameVisitor {
            type Value = Name;

            fn expecting(&self, to: &mut fmt::Formatter) -> fmt::Result {
                to.write_str("the name of an entry")
            }

            fn visit_str<E: Error>(self, name: &str) -> Result<Name, E> {
                Ok(Name(name.to_owned()))
            }
        }

        impl<'de> Visitor<'de> for WordsVisitor {
            type Value = Words;

            fn expecting(&self, to: &mut fmt::Formatter) -> fmt::Result {
                to.write_str("the words of the game")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Words, A::Error> {
                let mut words = Words::default();
                let mut open = words.entries();
                while let Some(Name(name)) = map.next_key()? {
                    let entry = open.remove(name.as_str());
                    let error = || A::Error::custom(format!("{name} is unknown or comes twice"));
                    *entry.ok_or_else(error)? = map.next_value()?;
                }
                if let Some(name) = open.keys().next() {
                    return Err(A::Error::custom(format!("{name} is missing")));
                }
                Ok(words)
            }
        }

        from.deserialize_struct("Words", &[], WordsVisitor)
    }
}

words! {
    title north neutral ready_title ready_note ready wait_title
    end end_unused undo undo_list undo_nothing redo_nothing next capture rest wake skip go_on
    your_turn waiting connection_lost no_timer ticks_left
    health ap points remaining frozen speed sight weapon_range of span land cover cover_value entry hidden move_land move_open move_hidden last_seen resting skipped attacked
    out_of_ap capture_half occupied
    move_preview move_targets old_information attack_preview destroys blast_point
    blast_area blast_hit blast_own blast_more blast_nobody press_again cannot_attack
    menu_your_color menu_players menu_players_of menu_player menu_seats menu_seats_drawn menu_seats_in_order menu_people_of menu_people menu_too_many
    color_orange color_yellow color_pink color_black edit_seats edit_seats_most
    deed_land about_land deed_dive about_dive deed_surface about_surface deed_sonar about_sonar land_preview select_preview
    state_submerged state_parked state_aboard state_beached limit_parked block_land block_dive note_sonar_found
    wrong_no_water wrong_cut_off warn_no_land menu_water
    limit_unarmed limit_hq limit_sight limit_range limit_blocked limit_target limit_immune limit_ap lock_repair lock_scan note_woke_orders
    route_far route_blocked route_taken
    lock_sighting lock_contact lock_attack lock_needed lock_ended needed_by
    undo_line undo_line_blocked refused refused_waiting save_failed
    note_your_hit note_your_loss note_hit note_blast_nobody note_blast_seen note_kill note_sighted note_contact
    note_capture_ordered note_capture_started note_capture_warning note_captured note_lost_building
    note_occupied note_occupying note_released note_woke_hit note_woke_seen note_skipped
    note_eliminated note_timer
    over_agreed over_surrender over_won over_hq over_units over_nobody over_limit over_stalemate quit key_note
    menu_continue menu_shared menu_network menu_saves menu_back menu_map
    menu_timer
    menu_pace menu_base menu_bonus menu_seconds menu_limit menu_ticks
    menu_off menu_names menu_start menu_save menu_save_bad menu_network_note
    menu_name menu_host menu_address menu_join menu_host_note menu_guest_checks
    menu_joining menu_joined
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
    menu_random menu_forest menu_hills menu_with_buildings menu_with_units menu_seed menu_other_seed menu_generate
    menu_random_note menu_random_replaces menu_random_none amount_none amount_little amount_some amount_much
    tool_land tool_building tool_unit tool_owner tool_erase tool_pick
    form_brush form_line form_rectangle form_fill edit_tools edit_shape
    edit_brush edit_side edit_saved edit_not_saved edit_errors_first edit_outside
    edit_ground edit_not_ready edit_taken edit_seat edit_size edit_name
    edit_nothing edit_undo edit_redo edit_save edit_play edit_unsaved
    edit_version edit_never edit_fine edit_errors edit_warnings edit_more
    edit_removed edit_keep edit_take_back edit_map edit_tile edit_size_now
    edit_size_value edit_units edit_units_value edit_maker edit_give edit_remove
    edit_west edit_north edit_east edit_south edit_wheel_form edit_wheel_size
    edit_wheel seat wrong_no_hq wrong_extra_hq wrong_hq_seat wrong_building_ground
    wrong_well_ground wrong_well_seat wrong_shut wrong_supply warn_one_exit oil_well wrong_unit_ground wrong_unit_building wrong_unknown
    warn_threatened warn_uneven wrong_at menu_editor menu_new_map menu_map_name
    menu_wide menu_high menu_tiles menu_create menu_own_maps menu_built_in
    menu_no_maps menu_map_line menu_map_version menu_map_bad menu_map_errors menu_recovered
    menu_open_map menu_recover menu_forget menu_copy_map menu_copy_open menu_delete_map
    menu_delete_sure menu_delete_yes menu_copy_name menu_map_name_new menu_map_failed menu_editing
    menu_go_on_editing menu_save_map menu_leave_editor menu_unsaved menu_save_leave menu_drop_leave
    menu_choose_map menu_change_map menu_test menu_test_note menu_test_start menu_test_leave
    menu_test_open start_standard start_hq start_coastal start_developed edit_room
    money supply supply_value supply_ordered deed_build deed_clear deed_demolish deed_claim
    deed_board deed_pick_up deed_unload about_board about_unload aboard just_landed unload_preview
    press_again_here block_unload block_board block_room block_landed lock_transfer note_boarded
    note_unloaded note_unload_blocked note_cargo_lost deed_repair deed_upgrade deed_scan deed_cancel deed_finish about_make about_build about_paid
    about_clear about_demolish about_capture about_claim about_repair about_upgrade about_scan
    about_cancel press_sure block_money block_supply block_upgrade block_slots block_ap
    block_exit block_offer deeds_make deeds_work queue order_left order_waits order_done
    exit_any exit_to turn_target at_work half_done claims_well advanced former_hq vote_title
    vote_yes vote_no vote_agreed vote_take_back note_received note_work_ordered
    note_work_started note_work_lost note_work_refund note_built note_cleared note_demolished
    note_claim_ordered note_claimed note_repaired note_ordered note_order_canceled
    note_orders_lost note_deployed note_upgraded note_scan_nothing note_scan_found
    note_draw_offered note_draw_closed note_surrendered menu_money menu_money_low
    menu_money_standard menu_money_high menu_offer_draw menu_surrender menu_surrender_note
    menu_surrender_yes edit_wheel_seat
    help help_match help_menus to_buttons help_editor_1 help_editor_2 help_editor_3 help_editor_4 help_editor_5 help_match_1 help_match_2 help_match_3 help_match_4 help_two help_then help_click_or help_pad_move help_keys_move help_cursor help_paint help_tools help_digits_tools help_kind help_take help_act help_units help_deeds help_deeds_pad help_digits_deeds help_inspect help_undo help_skip help_move help_press help_slider help_slider_how help_type help_type_how help_spell help_scroll help_wheel help_pad_camera help_camera help_drag_right help_drag_left help_turn help_zoom help_wheel_zoom help_panels help_every help_this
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

    #[test]
    fn missing_unknown_and_double_entries_are_refused() {
        let file = include_str!("../text/en.ron");
        let read = |file: &str| ron::from_str::<Words>(file).map_err(|error| error.to_string());
        let line = "    title: \"Field General\",\n";
        assert!(read(file).is_ok() && file.contains(line));
        let error = read(&file.replace(line, "")).unwrap_err();
        assert!(error.contains("title is missing"), "{error}");
        for (more, name) in [(line, "title"), ("    nonsense: \"\",\n", "nonsense")] {
            let error = read(&file.replace(line, &format!("{line}{more}"))).unwrap_err();
            assert!(error.contains(&format!("{name} is unknown")), "{error}");
        }
    }
}
