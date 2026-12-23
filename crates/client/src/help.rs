//! How to control the game, called up at any time. The keys come from the one list in `input`, so
//! the guide always names what really works, for the device in the player's hand.

use crate::{
    bench::Tap,
    input::{Action, Device, key},
    menu::Line,
    text::{Text, fill},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Editor,
    Match,
    Menus,
}

impl Topic {
    pub const ALL: [Self; 3] = [Self::Editor, Self::Match, Self::Menus];

    pub fn name(self, text: &Text) -> &str {
        let words = &text.words;
        match self {
            Self::Editor => &words.menu_editor,
            Self::Match => &words.help_match,
            Self::Menus => &words.help_menus,
        }
    }
}

/// The steps first, then every control with its keys.
pub fn lines(topic: Topic, device: Device, text: &Text) -> Vec<Line> {
    let words = &text.words;
    let pad = device.is_pad();
    let one = |action| key(action, device).unwrap_or_default().to_owned();
    let two = |a, b| fill(&words.help_two, &[&one(a), &one(b)]);
    let by_wheel = |what: &str| fill(&words.help_then, &[&one(Action::Edit(Tap::Wheel)), &what]);
    let steps: &[&String] = match topic {
        Topic::Editor => &[
            &words.help_editor_1,
            &words.help_editor_2,
            &words.help_editor_3,
            &words.help_editor_4,
            &words.help_editor_5,
        ],
        Topic::Match => &[
            &words.help_match_1,
            &words.help_match_2,
            &words.help_match_3,
            &words.help_match_4,
        ],
        Topic::Menus => &[],
    };
    let mut lines: Vec<Line> = steps.iter().map(|it| Line::Step((*it).clone())).collect();
    let mut add = |does: &str, how: String| {
        lines.push(Line::Control {
            does: does.to_owned(),
            how,
        });
    };
    let choose = |device_free: &str| match pad {
        true => one(Action::Confirm),
        false => fill(device_free, &[&one(Action::Confirm)]),
    };
    let moving = match pad {
        true => words.help_pad_move.clone(),
        false => words.help_keys_move.clone(),
    };
    // First, since the page itself is longer than the screen.
    let scroll = match pad {
        true => &words.help_pad_camera,
        false => &words.help_wheel,
    };
    add(&words.help_scroll, scroll.clone());
    match topic {
        Topic::Editor => {
            add(&words.help_cursor, moving);
            add(&words.help_paint, choose(&words.help_click_or));
            let tools = match pad {
                true => one(Action::Edit(Tap::Wheel)),
                false => words.help_digits_tools.clone(),
            };
            add(&words.help_tools, tools);
            add(&words.help_kind, two(Action::Previous, Action::Next));
            let form = |action, name: &String| match pad {
                true => by_wheel(name),
                false => one(action),
            };
            add(&words.edit_shape, form(Action::Waypoint, &words.edit_shape));
            add(&words.edit_brush, form(Action::Rest, &words.edit_brush));
            add(&words.edit_side, form(Action::Capture, &words.edit_side));
            add(&words.help_take, one(Action::Inspect));
            add(&words.undo, one(Action::Edit(Tap::Undo)));
            add(&words.edit_redo, one(Action::Edit(Tap::Redo)));
            let save = match pad {
                true => fill(
                    &words.help_then,
                    &[&one(Action::Menu), &words.menu_save_map],
                ),
                false => one(Action::Edit(Tap::Save)),
            };
            add(&words.edit_save, save);
            add(
                &words.edit_play,
                match pad {
                    true => by_wheel(&words.edit_play),
                    false => one(Action::Edit(Tap::Play)),
                },
            );
        }
        Topic::Match => {
            add(&words.help_cursor, moving);
            add(&words.help_act, choose(&words.help_click_or));
            add(&words.help_units, two(Action::Previous, Action::Next));
            let deeds = match pad {
                true => fill(
                    &words.help_deeds_pad,
                    &[&one(Action::Panels), &one(Action::Confirm)],
                ),
                false => words.help_digits_deeds.clone(),
            };
            add(&words.help_deeds, deeds);
            if !pad {
                add(&words.rest, one(Action::Rest));
                add(&words.waypoint, one(Action::Waypoint));
                add(&words.turn_target, one(Action::Turn));
            }
            add(&words.help_inspect, one(Action::Inspect));
            add(&words.help_undo, one(Action::Undo));
            add(&words.end, one(Action::End));
            add(&words.help_skip, one(Action::GoOn));
        }
        Topic::Menus => {
            add(&words.help_move, moving);
            add(&words.help_press, choose(&words.help_click_or));
            add(&words.help_slider, words.help_slider_how.clone());
            add(
                &words.help_type,
                match pad {
                    true => fill(&words.help_spell, &[&one(Action::Confirm)]),
                    false => words.help_type_how.clone(),
                },
            );
        }
    }
    if topic != Topic::Menus {
        add(
            &words.help_camera,
            match (pad, topic) {
                (true, _) => words.help_pad_camera.clone(),
                (_, Topic::Editor) => words.help_drag_right.clone(),
                _ => words.help_drag_left.clone(),
            },
        );
        let turn = match pad {
            true => one(Action::TurnRight),
            false => two(Action::TurnLeft, Action::TurnRight),
        };
        add(&words.help_turn, turn);
        let zoom = match pad {
            true => {
                let (out, into) = device.triggers();
                fill(&words.help_two, &[&out, &into])
            }
            false => words.help_wheel_zoom.clone(),
        };
        add(&words.help_zoom, zoom);
        add(&words.help_panels, one(Action::Panels));
    }
    add(&words.help_every, two(Action::Previous, Action::Next));
    add(&words.menu_back, one(Action::Cancel));
    if topic != Topic::Menus {
        add(&words.menu, one(Action::Menu));
    }
    add(&words.help_this, one(Action::Help));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_control_names_its_keys_on_every_device() {
        let text = Text::load();
        for device in [
            Device::Keys,
            Device::Xbox,
            Device::DualShock,
            Device::DualSense,
        ] {
            for topic in Topic::ALL {
                for line in lines(topic, device, &text) {
                    if let Line::Control { does, how } = line {
                        let words = how.split([' ', ',']).filter(|it| !it.is_empty());
                        assert!(
                            words.count() > 0 && !how.starts_with(' '),
                            "{does}: {how:?}"
                        );
                        assert!(!how.ends_with(' '), "{does}: {how:?}");
                    }
                }
            }
        }
    }
}
