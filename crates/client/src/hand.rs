//! What the player in control has selected and points at, and the order a press gives
//! (12.13–12.19). Every judgment comes from the shared previews.

use rules::{
    board::Tile,
    command::{GroupOrder, Handle},
    data::Data,
    route::RouteError,
};
use view::{
    Other, Own, View,
    orders::{moves, ready},
    preview::{self, AttackPreview, MovePreview, NoAttack},
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub selected: Option<Handle>,
    pub pointed: Option<Tile>,
    /// Tiles the next move goes through first.
    pub waypoints: Vec<Tile>,
    /// The target of an attack that waits for a second press.
    pub held: Option<Handle>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Preview {
    Move(MovePreview),
    NoMove(RouteError),
    Attack(Handle, Vec<AttackPreview>),
    NoAttack(Handle, NoAttack),
    /// The selected unit has nothing left to do with this target.
    Finished,
}

impl Hand {
    pub fn own<'a>(&self, view: &'a View) -> Option<&'a Own> {
        let selected = self.selected?;
        view.own.iter().find(|own| own.actor == selected)
    }

    /// The selected unit if it can take orders now.
    pub fn able<'a>(&self, view: &'a View) -> Option<&'a Own> {
        view.turn.as_ref()?;
        let selected = self.selected?;
        ready(view).find(|own| own.actor == selected)
    }

    /// Selects the first member in timeline order that can still act (12.16).
    pub fn begin(&mut self, data: &Data, view: &View) {
        *self = Self {
            pointed: self.pointed,
            ..Self::default()
        };
        self.step(data, view, true);
    }

    /// The next or previous member that can still act.
    pub fn step(&mut self, data: &Data, view: &View, forward: bool) {
        let able: Vec<Handle> = ready(view)
            .filter(|own| {
                !moves(data, view, own).is_empty()
                    || !preview::targets(data, view, own).is_empty()
                    || view::orders::capture(data, view, own).is_some()
            })
            .map(|own| own.actor)
            .collect();
        let entries = view.forecast.entries.iter().map(|entry| entry.actor);
        let order: Vec<Handle> = entries.filter(|actor| able.contains(actor)).collect();
        if order.is_empty() {
            return;
        }
        let at = order.iter().position(|&actor| Some(actor) == self.selected);
        let next = match (at, forward) {
            (None, _) => 0,
            (Some(at), true) => (at + 1) % order.len(),
            (Some(at), false) => (at + order.len() - 1) % order.len(),
        };
        self.select(Some(order[next]));
    }

    pub fn select(&mut self, actor: Option<Handle>) {
        self.selected = actor;
        self.waypoints.clear();
        self.held = None;
    }

    pub fn point(&mut self, tile: Option<Tile>) {
        self.pointed = tile;
    }

    /// Forgets whatever no longer exists.
    pub fn refresh(&mut self, view: &View) {
        let exists = |actor: &Handle| {
            view.own.iter().any(|own| own.actor == *actor)
                || view.others.iter().any(|other| other.actor == *actor)
        };
        self.selected = self.selected.filter(exists);
        self.held = self.held.filter(exists);
    }

    /// What pressing the pointed tile is about.
    pub fn preview(&self, data: &Data, view: &View) -> Option<Preview> {
        let tile = self.pointed?;
        let own = self.own(view)?;
        if own.tile == tile || view.turn.is_none() || own.kind.is_building() {
            return None;
        }
        let able = self.able(view);
        if let Some(enemy) = enemy_at(view, tile) {
            if able.is_none() {
                return Some(Preview::Finished);
            }
            return Some(match preview::attack(data, view, own, enemy) {
                Ok(found) => Preview::Attack(enemy.actor, found),
                Err(why) => Preview::NoAttack(enemy.actor, why),
            });
        }
        able?;
        let mut through = self.waypoints.clone();
        through.push(tile);
        match preview::route(data, view, own, &through) {
            Some(found) => Some(Preview::Move(found)),
            None => preview::blocked(data, view, own, tile).map(Preview::NoMove),
        }
    }

    /// Carries out what the preview shows, holds an attack for a second press, or selects.
    pub fn press(&mut self, data: &Data, view: &View) -> Option<GroupOrder<Handle>> {
        let tile = self.pointed?;
        if let Some(actor) = self.pick(view, tile) {
            self.select(Some(actor));
            return None;
        }
        match self.preview(data, view) {
            Some(Preview::Attack(target, found)) => {
                if self.held.replace(target) != Some(target) {
                    return None;
                }
                self.held = None;
                Some(GroupOrder::Attack {
                    actor: self.selected?,
                    weapon: found[0].weapon,
                    target,
                })
            }
            Some(Preview::Move(found)) => {
                self.waypoints.clear();
                self.held = None;
                Some(GroupOrder::Move {
                    actor: self.selected?,
                    route: found.route,
                })
            }
            _ => {
                self.held = None;
                // Nothing to order here, so look at what stands there instead.
                if let Some(other) = view.others.iter().find(|other| other.tile == tile) {
                    self.select(Some(other.actor));
                }
                None
            }
        }
    }

    /// An own unit or building to select at this tile. Pressing again picks what else is there.
    fn pick(&self, view: &View, tile: Tile) -> Option<Handle> {
        let mut here: Vec<&Own> = view.own.iter().filter(|own| own.tile == tile).collect();
        here.sort_by_key(|own| own.kind.is_building());
        let at = here.iter().position(|own| Some(own.actor) == self.selected);
        match at {
            Some(at) => here.get(at + 1).or(here.first()).map(|own| own.actor),
            None => {
                // An own HQ alone does not stop a selected unit from moving onto it.
                let first = here.first()?;
                let onto = first.kind.is_building() && self.able(view).is_some();
                (!onto).then_some(first.actor)
            }
        }
    }

    /// Selects whatever is at the pointed tile, to read its card.
    pub fn inspect(&mut self, view: &View) {
        let Some(tile) = self.pointed else {
            return;
        };
        let own = view.own.iter().filter(|own| own.tile == tile);
        let others = view.others.iter().filter(|other| other.tile == tile);
        let mut here: Vec<(bool, Handle)> = own
            .map(|own| (own.kind.is_building(), own.actor))
            .chain(others.map(|other| (other.kind.is_building(), other.actor)))
            .collect();
        here.sort();
        let at = here
            .iter()
            .position(|(_, actor)| Some(*actor) == self.selected);
        let next = at.map_or(0, |at| (at + 1) % here.len().max(1));
        self.select(here.get(next).map(|(_, actor)| *actor));
    }

    pub fn add_waypoint(&mut self, data: &Data, view: &View) {
        if let Some(Preview::Move(_)) = self.preview(data, view)
            && let Some(tile) = self.pointed
        {
            self.waypoints.push(tile);
        }
    }

    /// Steps back one level. False if there was nothing to cancel (12.19).
    pub fn cancel(&mut self) -> bool {
        self.held.take().is_some()
            || self.waypoints.pop().is_some()
            || self.selected.take().is_some()
    }
}

pub fn enemy_at(view: &View, tile: Tile) -> Option<&Other> {
    let mut others = view.others.iter();
    others.find(|other| other.tile == tile && other.in_sight && other.kind.is_unit())
}

#[cfg(test)]
mod tests {
    use rules::{
        actor::{Kind, Opening},
        command::{GroupNumber, PlayerId},
        data::{BUILT_IN, Terrain},
        numbers::Quarters,
    };
    use view::{Activation, Entry, Forecast, Turn};

    use super::*;

    fn unit(data: &Data, id: &str) -> Kind {
        Kind::Unit(data.unit_id(id).unwrap())
    }

    /// An own Infantry at 1 and Tank at 2, an enemy Tank at 4 and an enemy HQ at 0 in one row.
    fn table() -> (Data, View) {
        let data = Data::load(&BUILT_IN).unwrap();
        let own = |actor, id, x| Own {
            actor: Handle(actor),
            kind: unit(&data, id),
            tile: Tile::new(x, 0),
            health: Some(100),
            rest: false,
            suspended: false,
            job: None,
            claims: false,
            advanced: false,
            orders: vec![],
            activation: Some(Activation {
                opening: Opening::CanAct,
                ap: 2,
                used: Quarters::default(),
                attacked: false,
            }),
        };
        let other = |actor, kind, x, health| Other {
            actor: Handle(actor),
            owner: Some(PlayerId(1)),
            kind,
            tile: Tile::new(x, 0),
            health,
            in_sight: true,
            claims: false,
            working: false,
            advanced: false,
        };
        let entry = |actor| Entry {
            actor: Handle(actor),
            owner: PlayerId(0),
            remaining: 0,
            speed: 100,
        };
        let view = View {
            you: PlayerId(0),
            board: rules::board::Board::filled(9, 2, Terrain::Plains),
            own: vec![own(0, "infantry", 1), own(1, "tank", 2)],
            others: vec![
                other(2, unit(&data, "tank"), 4, Some(100)),
                other(3, Kind::Building(rules::data::Building::Hq), 0, None),
            ],
            forecast: Forecast {
                entries: vec![entry(1), entry(0)],
                ..Forecast::default()
            },
            turn: Some(Turn {
                group: GroupNumber(1),
                actions: vec![],
                scanned: vec![],
            }),
            next_command: 0,
            hq: Handle(9),
            money: 0,
            draw: view::DrawOffer::default(),
            eliminated: vec![],
            outcome: None,
        };
        (data, view)
    }

    fn press(
        hand: &mut Hand,
        data: &Data,
        view: &View,
        x: u8,
        y: u8,
    ) -> Option<GroupOrder<Handle>> {
        hand.point(Some(Tile::new(x, y)));
        hand.press(data, view)
    }

    #[test]
    fn a_turn_begins_with_the_first_member_on_the_timeline() {
        let (data, view) = table();
        let mut hand = Hand::default();
        hand.begin(&data, &view);
        assert_eq!(hand.selected, Some(Handle(1)));
        hand.step(&data, &view, true);
        assert_eq!(hand.selected, Some(Handle(0)));
        hand.step(&data, &view, true);
        assert_eq!(hand.selected, Some(Handle(1)));
    }

    #[test]
    fn one_press_moves_and_two_attack() {
        let (data, view) = table();
        let mut hand = Hand::default();
        assert_eq!(press(&mut hand, &data, &view, 2, 0), None);
        assert_eq!(hand.selected, Some(Handle(1)));
        let order = press(&mut hand, &data, &view, 3, 1);
        assert!(matches!(order, Some(GroupOrder::Move { route, .. }) if route.len() == 2));
        assert_eq!(press(&mut hand, &data, &view, 4, 0), None);
        assert_eq!(hand.held, Some(Handle(2)));
        let order = press(&mut hand, &data, &view, 4, 0);
        assert!(matches!(
            order,
            Some(GroupOrder::Attack {
                target: Handle(2),
                ..
            })
        ));
    }

    #[test]
    fn another_target_lets_go_of_the_held_attack() {
        let (data, mut view) = table();
        let mut second = view.others[0].clone();
        (second.actor, second.tile) = (Handle(4), Tile::new(3, 1));
        view.others.push(second);
        let mut hand = Hand::default();
        hand.select(Some(Handle(1)));
        assert_eq!(press(&mut hand, &data, &view, 4, 0), None);
        assert_eq!(press(&mut hand, &data, &view, 3, 1), None);
        assert_eq!(hand.held, Some(Handle(4)));
        assert_eq!(press(&mut hand, &data, &view, 4, 0), None);
    }

    #[test]
    fn cancel_steps_back_one_level() {
        let (data, view) = table();
        let mut hand = Hand::default();
        hand.select(Some(Handle(1)));
        hand.point(Some(Tile::new(2, 1)));
        hand.add_waypoint(&data, &view);
        press(&mut hand, &data, &view, 4, 0);
        assert!(hand.cancel() && hand.held.is_none() && hand.waypoints.len() == 1);
        assert!(hand.cancel() && hand.waypoints.is_empty() && hand.selected.is_some());
        assert!(hand.cancel() && hand.selected.is_none());
        assert!(!hand.cancel());
    }

    #[test]
    fn an_enemy_hq_is_entered_and_never_attacked() {
        let (data, view) = table();
        let mut hand = Hand::default();
        hand.select(Some(Handle(0)));
        let order = press(&mut hand, &data, &view, 0, 0);
        assert!(matches!(order, Some(GroupOrder::Move { .. })));
    }

    #[test]
    fn while_waiting_a_press_only_selects() {
        let (data, mut view) = table();
        view.turn = None;
        let mut hand = Hand::default();
        assert_eq!(press(&mut hand, &data, &view, 2, 0), None);
        assert_eq!(press(&mut hand, &data, &view, 3, 0), None);
        assert_eq!(press(&mut hand, &data, &view, 4, 0), None);
        assert_eq!(
            hand.selected,
            Some(Handle(2)),
            "enemies can be read at any time"
        );
    }
}
