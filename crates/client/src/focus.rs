//! Reaches every button without a mouse (12.3). In a menu the focus is always on. During a match
//! it comes and goes, and the tile cursor waits meanwhile.

use bevy::{prelude::*, ui::UiGlobalTransform, ui_widgets::Button};

use crate::{
    desk::Desk,
    input::{Action, Pressed},
    interface::Does,
    menu::{Choice, Menu, Page, VOLUME_STEP},
    sound::Sounds,
};

#[derive(Default, Resource)]
pub struct Focus {
    /// Asked for during a match.
    wanted: bool,
    /// Whether arrows move between buttons now.
    pub on: bool,
    /// The button, known by what it does, since panels are built again all the time.
    pub at: Option<Action>,
    place: Vec2,
}

/// The best button in a direction, 0 up, 1 right, 2 down and 3 left.
fn toward(from: Vec2, way: i32, all: &[(Action, Vec2)]) -> Option<usize> {
    let way = [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X][way.rem_euclid(4) as usize];
    let score = |to: Vec2| {
        let along = (to - from).dot(way);
        let aside = (to - from).dot(way.perp()).abs();
        (along > 2.).then_some(along + aside * 2.5)
    };
    let found = all.iter().enumerate();
    let found = found.filter_map(|(index, (_, at))| Some((index, score(*at)?)));
    found
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// Turns arrows and presses into the button's own action while the focus is on.
pub fn steer(
    menu: Res<Menu>,
    desk: Res<Desk>,
    window: Single<&Window>,
    buttons: Query<(&Does, &UiGlobalTransform), With<Button>>,
    mut focus: ResMut<Focus>,
    mut pressed: ResMut<Pressed>,
    mut page: Local<Option<Page>>,
) {
    let board = desk.screen.is_some() || menu.building();
    let menus = menu.page.is_some() || !board || desk.result().is_some();
    // Panels of the match may still be there behind a menu.
    let reachable = |does: Action| {
        !menus
            || matches!(
                (menu.page, does),
                (_, Action::Choose(_)) | (None, Action::Ready | Action::Menu)
            )
    };
    let mut all: Vec<(Action, Vec2)> = buttons
        .iter()
        .filter(|(does, _)| reachable(does.0))
        .map(|(does, place)| (does.0, place.translation))
        .collect();
    all.sort_by(|(_, a), (_, b)| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    if menus {
        focus.wanted = false;
    }
    let was = focus.on;
    let mut kept = Vec::new();
    for action in std::mem::take(&mut pressed.0) {
        // Letters go to the field that is being edited.
        let editing = menu.editing.is_some();
        match action {
            Action::Panels if !menus => focus.wanted = !focus.wanted,
            Action::Cancel if focus.wanted => focus.wanted = false,
            // Left and right belong to a slider.
            Action::Cursor(way @ (1 | 3))
                if matches!(focus.at, Some(Action::Choose(Choice::Volume(_)))) =>
            {
                if let Some(Action::Choose(Choice::Volume(channel))) = focus.at {
                    let more = VOLUME_STEP as i32 * if way == 1 { 1 } else { -1 };
                    kept.push(Action::Choose(Choice::Louder(channel, more)));
                }
            }
            Action::Cursor(way) if (menus || focus.wanted) && !editing => {
                if let Some(index) = toward(focus.place, way, &all) {
                    (focus.at, focus.place) = (Some(all[index].0), all[index].1);
                }
            }
            Action::Confirm if (menus || focus.wanted) && !editing => {
                let there = |(does, _): &&(Action, Vec2)| Some(*does) == focus.at;
                kept.extend(all.iter().find(there).map(|(does, _)| *does));
                // Choosing a unit or a place leads back to the board.
                if matches!(focus.at, Some(Action::Select(_) | Action::Look(..))) {
                    focus.wanted = false;
                }
            }
            other => {
                // The ring goes along with the mouse.
                let there = all.iter().find(|(does, _)| menus && *does == other);
                if let Some(&(does, place)) = there {
                    (focus.at, focus.place) = (Some(does), place);
                }
                kept.push(other);
            }
        }
    }
    pressed.0 = kept;
    focus.on = menus || focus.wanted;
    if !focus.on {
        focus.at = None;
        return;
    }
    // A new page starts at its top. Its buttons are only there in the next frame.
    let settings = |page: Option<Page>| matches!(page, Some(Page::Settings(_)));
    let same = *page == menu.page || settings(*page) && settings(menu.page);
    let turned = !same || (!was && menus);
    if turned && menus {
        *page = menu.page;
        (focus.at, focus.place) = (None, window.physical_size().as_vec2() * Vec2::new(0.5, 0.));
        return;
    }
    *page = menu.page;
    // The same button again, or else the one nearest to where it was.
    let again = all.iter().find(|(does, _)| Some(*does) == focus.at);
    let start = if !was && !menus {
        // The unit card, which is where most buttons of the turn are.
        Some(window.physical_size().as_vec2() * Vec2::new(0.6, 1.))
    } else {
        None
    };
    let from = start.unwrap_or(focus.place);
    let nearest = || {
        let away = |(_, at): &&(Action, Vec2)| at.distance_squared(from);
        all.iter().min_by(|a, b| away(a).total_cmp(&away(b)))
    };
    match again.or_else(nearest) {
        Some(&(does, place)) => (focus.at, focus.place) = (Some(does), place),
        None => (focus.at, focus.place) = (None, Vec2::ZERO),
    }
}

/// A tick for every step in a menu. Panels of a match stay silent (12.56).
pub fn click(
    menu: Res<Menu>,
    focus: Res<Focus>,
    mut sounds: ResMut<Sounds>,
    mut last: Local<Option<(Option<Page>, Action)>>,
) {
    let now = focus.at.filter(|_| menu.page.is_some());
    let now = now.map(|at| (menu.page, at));
    if now.is_none() || now == *last {
        return;
    }
    let same = last.is_some_and(|(page, _)| page == menu.page);
    *last = now;
    if same {
        sounds.menu("menu/move");
    }
}

pub fn show(
    focus: Res<Focus>,
    buttons: Query<(Entity, &Does, Option<&Outline>), With<Button>>,
    mut commands: Commands,
) {
    let mut first = focus.on;
    for (entity, does, outline) in &buttons {
        let here = first && focus.at == Some(does.0);
        first &= !here;
        if here && outline.is_none() {
            commands.entity(entity).insert(Outline {
                width: px(3),
                offset: px(2),
                color: Color::WHITE,
            });
        } else if !here && outline.is_some() {
            commands.entity(entity).remove::<Outline>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_to_the_next_button_in_line() {
        let at = |x, y| Vec2::new(x, y);
        let all = [
            (Action::Undo, at(100., 100.)),
            (Action::Next, at(200., 100.)),
            (Action::End, at(150., 160.)),
            (Action::Rest, at(400., 110.)),
        ];
        assert_eq!(toward(at(100., 100.), 1, &all), Some(1));
        assert_eq!(toward(at(200., 100.), 1, &all), Some(3));
        assert_eq!(toward(at(200., 100.), 2, &all), Some(2));
        assert_eq!(toward(at(150., 160.), 2, &all), None);
        assert_eq!(toward(at(400., 110.), 3, &all), Some(1));
    }
}
