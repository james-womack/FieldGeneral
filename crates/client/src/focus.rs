//! Reaches every button without a mouse (12.3). In a menu the focus is always on. During a match
//! it comes and goes, and the tile cursor waits meanwhile.

use bevy::{prelude::*, ui::UiGlobalTransform, ui_widgets::Button};

use crate::{
    bench::Tap,
    desk::Desk,
    input::{Action, Pressed},
    interface::{Does, Panel},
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
    /// Where it is, since two buttons may do the same.
    pub place: Vec2,
    /// How far the right stick scrolls a page in this frame.
    pub scroll: f32,
    /// Where the buttons of the editor were left.
    left: Option<Vec2>,
}

/// The button that does this. Of several, such as two for undo, the one nearest to a place.
fn find(all: &[(Action, Vec2)], does: Action, near: Vec2) -> Option<usize> {
    let same = all.iter().enumerate().filter(|(_, (it, _))| *it == does);
    let away = |at: Vec2| at.distance_squared(near);
    same.min_by(|(_, a), (_, b)| away(a.1).total_cmp(&away(b.1)))
        .map(|(index, _)| index)
}

/// Whether the player wants to go on with the board after this button.
fn leads_back(does: Action) -> bool {
    match does {
        Action::Select(_) | Action::Look(..) | Action::Panels => true,
        Action::Edit(tap) => matches!(
            tap,
            Tap::Land(_)
                | Tap::Unit(_)
                | Tap::Thing(_)
                | Tap::Form(_)
                | Tap::Size(_)
                | Tap::Seat(_)
                | Tap::Problem(_)
        ),
        _ => false,
    }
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
    buttons: Query<(Entity, &Does, &UiGlobalTransform), With<Button>>,
    parents: Query<&ChildOf>,
    panels: Query<&Panel>,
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
    // One panel after the other, each from its top.
    let panel = |entity| {
        let mut above = parents.iter_ancestors(entity);
        above.find_map(|it| panels.get(it).ok().copied())
    };
    let mut all: Vec<_> = buttons
        .iter()
        .filter(|(_, does, _)| reachable(does.0))
        .map(|(entity, does, place)| (panel(entity), does.0, place.translation))
        .collect();
    all.sort_by(|(p, _, a), (q, _, b)| {
        let place = a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x));
        p.cmp(q).then(place)
    });
    let card = all.iter().find(|(panel, ..)| *panel == Some(Panel::Card));
    let card = card.map(|(_, _, at)| *at);
    let all: Vec<(Action, Vec2)> = all.into_iter().map(|(_, does, at)| (does, at)).collect();
    if menus {
        focus.wanted = false;
    }
    let building = desk.screen.as_ref().is_some_and(|screen| {
        let own = screen.hand.own(&screen.known);
        own.is_some_and(|own| own.kind.is_building())
    });
    let was = focus.on;
    let mut kept = Vec::new();
    for action in std::mem::take(&mut pressed.0) {
        // Letters go to the field that is being edited.
        let editing = menu.editing.is_some();
        match action {
            Action::Panels if !menus => focus.wanted = !focus.wanted,
            Action::Cancel if focus.wanted => focus.wanted = false,
            // The wheel of tools takes the stick and the next press.
            Action::End if focus.wanted && menu.building() => {
                focus.wanted = false;
                kept.push(action);
            }
            // Whatever lies between, this reaches every button.
            Action::Next | Action::Previous if (menus || focus.wanted) && !editing => {
                let step = if action == Action::Next {
                    1
                } else {
                    all.len().max(1) - 1
                };
                let now = focus.at.and_then(|at| find(&all, at, focus.place));
                let next = now.map_or(0, |now| (now + step) % all.len());
                if let Some(&(does, place)) = all.get(next) {
                    (focus.at, focus.place) = (Some(does), place);
                }
            }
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
                let does = focus.at.filter(|at| find(&all, *at, focus.place).is_some());
                kept.extend(does);
                // A corner of a route is followed by the next tile, but the side where units
                // leave a building may be pressed on.
                let corner = does == Some(Action::Waypoint) && !building;
                if corner || does.is_some_and(leads_back) {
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
        // The ring of a menu that has just closed tells nothing about the panels.
        if was && menu.building() && page.is_none() {
            focus.left = Some(focus.place);
        }
        *page = menu.page;
        focus.at = None;
        return;
    }
    // A new page starts at its top. Its buttons are only there in the next frame.
    let settings = |page: Option<Page>| matches!(page, Some(Page::Settings(_)));
    let help = |page: Option<Page>| matches!(page, Some(Page::Help(_)));
    let same = *page == menu.page
        || settings(*page) && settings(menu.page)
        || help(*page) && help(menu.page);
    let turned = !same || (!was && menus);
    if turned && menus {
        *page = menu.page;
        // Pages with tabs start at the open one.
        let tab = menu.page.filter(|&it| settings(Some(it)) || help(Some(it)));
        focus.at = tab.map(|it| Action::Choose(Choice::Go(it)));
        focus.place = window.physical_size().as_vec2() * Vec2::new(0.5, 0.);
        return;
    }
    *page = menu.page;
    // The same button again, or else the one nearest to where it was.
    let again = focus.at.and_then(|at| find(&all, at, focus.place));
    let again = again.map(|index| &all[index]);
    let start = if !was && menu.building() && !menus {
        // The tools, or wherever the player was before.
        Some(focus.left.unwrap_or(Vec2::ZERO))
    } else if !was && !menus {
        // The first button of the unit card, or else what is near its place.
        Some(card.unwrap_or(window.physical_size().as_vec2() * Vec2::new(0.6, 1.)))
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
    buttons: Query<(Entity, &Does, &UiGlobalTransform, Option<&Outline>), With<Button>>,
    mut commands: Commands,
) {
    let away = |place: &UiGlobalTransform| place.translation.distance_squared(focus.place);
    let same = buttons.iter();
    let same = same.filter(|(_, does, ..)| focus.on && focus.at == Some(does.0));
    let chosen = same.min_by(|a, b| away(a.2).total_cmp(&away(b.2)));
    let chosen = chosen.map(|(entity, ..)| entity);
    for (entity, _, _, outline) in &buttons {
        let here = chosen == Some(entity);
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

    #[test]
    fn of_two_equal_buttons_the_nearest_counts() {
        let at = |x, y| Vec2::new(x, y);
        let all = [
            (Action::Undo, at(100., 100.)),
            (Action::Next, at(200., 100.)),
            (Action::Undo, at(300., 500.)),
        ];
        assert_eq!(find(&all, Action::Undo, at(300., 490.)), Some(2));
        assert_eq!(find(&all, Action::Undo, at(100., 90.)), Some(0));
        assert_eq!(find(&all, Action::End, at(0., 0.)), None);
    }
}
