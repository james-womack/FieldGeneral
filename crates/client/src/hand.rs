//! What the player in control has selected and points at, and the order a press gives
//! (12.13–12.19). Every judgment comes from the shared previews.

use rules::{
    actor::{Kind, Opening},
    board::{Direction, Layer, Tile},
    combat::aim,
    command::{GroupOrder, Handle, Job, OrderNumber, Reason},
    data::{Ability, Building, Data, UnitId},
    economy::{ground_fits, makes},
    route::RouteError,
};
use view::{
    Other, Own, View,
    orders::{self, ready},
    preview::{self, AttackPreview, BlastHit, MovePreview, NoAttack, has_use, visible_tiles},
};

/// Something the selected unit or building can do besides moving and attacking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Work(Job<Handle>),
    Claim,
    Repair(Handle),
    Make(UnitId),
    Cancel(OrderNumber),
    Upgrade,
    Scan,
    Board {
        passenger: Handle,
        craft: Handle,
    },
    /// Lets a passenger off on this tile.
    Unload(Handle, Tile),
    /// Flies to this Airfield or Carrier and touches down.
    Land(Tile),
    Dive,
    Surface,
}

impl Deed {
    /// Whether it can never be undone, so it takes a second press (12.14).
    fn is_final(self, view: &View) -> bool {
        match self {
            Self::Work(_) | Self::Claim | Self::Land(_) | Self::Dive | Self::Surface => false,
            Self::Repair(target) => {
                let mut own = view.own.iter();
                own.any(|it| it.actor == target && it.kind.is_unit())
            }
            Self::Make(_)
            | Self::Cancel(_)
            | Self::Upgrade
            | Self::Scan
            | Self::Board { .. }
            | Self::Unload(..) => true,
        }
    }

    /// `None` if a landing is no longer possible.
    fn order(
        self,
        data: &Data,
        view: &View,
        own: &Own,
        exit: Option<Direction>,
    ) -> Option<GroupOrder<Handle>> {
        let actor = own.actor;
        Some(match self {
            Self::Land(tile) => return landing(data, view, own, tile),
            Self::Dive => GroupOrder::Dive { actor },
            Self::Surface => GroupOrder::Surface { actor },
            Self::Work(job) => GroupOrder::Work { actor, job },
            Self::Claim => GroupOrder::Claim { actor },
            Self::Repair(target) => GroupOrder::Repair { actor, target },
            Self::Make(unit) => GroupOrder::Produce { actor, unit, exit },
            Self::Cancel(order) => GroupOrder::Cancel {
                producer: actor,
                order,
            },
            Self::Upgrade => GroupOrder::Upgrade { actor },
            Self::Scan => GroupOrder::Scan { actor },
            Self::Board { passenger, craft } => GroupOrder::Board {
                actor,
                passenger,
                craft,
            },
            Self::Unload(passenger, at) => GroupOrder::Unload {
                actor,
                passenger,
                at,
            },
        })
    }

    /// The tile it is about, if that is not the actor's own.
    pub fn place(self, view: &View, actor: Handle) -> Option<Tile> {
        let other = match self {
            Self::Board { passenger, craft } if passenger == actor => craft,
            Self::Board { passenger, .. } => passenger,
            Self::Repair(target) => target,
            Self::Unload(_, at) | Self::Land(at) => return Some(at),
            _ => return None,
        };
        let mut own = view.own.iter();
        own.find(|it| it.actor == other).map(|it| it.tile)
    }
}

/// The order that lands an aircraft on this tile, if it can.
fn landing(data: &Data, view: &View, own: &Own, at: Tile) -> Option<GroupOrder<Handle>> {
    let mut all = orders::landings(data, view, own).into_iter();
    all.find(|(tile, _)| *tile == at).map(|(_, order)| order)
}

/// Every deed to offer for this actor in the player's own turn, with what stands in its way now.
pub fn deeds(data: &Data, view: &View, own: &Own) -> Vec<(Deed, Option<Reason>)> {
    if view.turn.is_none() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let member = own
        .activation
        .filter(|member| member.opening != Opening::Skipped && !member.attacked);
    let ap = member.map_or(0, |member| member.ap);
    let free = |deed| (deed, None);
    if own.kind.is_unit() {
        if ap == 0 || own.rest {
            return found;
        }
        let jobs = orders::jobs(data, view, own);
        found.extend(jobs.iter().map(|&job| free(Deed::Work(job))));
        // What the money does not reach is still worth knowing.
        if let Kind::Unit(unit) = own.kind
            && data
                .unit_values(unit)
                .abilities
                .contains(&Ability::Construct)
        {
            let here = |kind: Kind, tile| kind.is_building() && tile == own.tile;
            let taken = view.own.iter().any(|it| here(it.kind, it.tile))
                || view.others.iter().any(|it| here(it.kind, it.tile));
            for building in Building::ALL.into_iter().filter(|_| !taken) {
                let job = Job::Build(building);
                if data.building(building).price.is_some()
                    && !jobs.contains(&job)
                    && ground_fits(&view.board, building, own.tile)
                {
                    found.push((Deed::Work(job), Some(Reason::NotEnoughMoney)));
                }
            }
        }
        if orders::claims(data, view, own) {
            found.push(free(Deed::Claim));
        }
        let landings = orders::landings(data, view, own).into_iter();
        found.extend(landings.map(|(tile, _)| free(Deed::Land(tile))));
        let values = own.kind.unit().map(|unit| data.unit_values(unit));
        if values.is_some_and(|unit| unit.can(Ability::Dive)) {
            let (deed, cost) = match own.layer {
                Layer::Submerged => (Deed::Surface, data.match_values.surface_ap),
                _ => (Deed::Dive, data.match_values.dive_ap),
            };
            let block = if ap < cost {
                Some(Reason::NotEnoughAp)
            } else if orders::depth(data, view, own).is_none() {
                Some(Reason::CannotDive)
            } else {
                None
            };
            found.push((deed, block));
        }
        if values.is_some_and(|unit| unit.can(Ability::Sonar)) {
            let block = (!orders::can_scan(data, own)).then_some(Reason::NotEnoughAp);
            found.push((Deed::Scan, block));
        }
        for order in orders::boards(data, view, own) {
            if let GroupOrder::Board {
                passenger, craft, ..
            } = order
            {
                found.push(free(Deed::Board { passenger, craft }));
            }
        }
        // The first free side for each. Pointing at another one offers that instead.
        let landings = orders::unloads(data, view, own);
        for rider in &own.aboard {
            let first = landings.iter().find_map(|order| match *order {
                GroupOrder::Unload { passenger, at, .. } if passenger == rider.actor => Some(at),
                _ => None,
            });
            found.push(match first {
                Some(at) => free(Deed::Unload(rider.actor, at)),
                None => (
                    Deed::Unload(rider.actor, own.tile),
                    Some(Reason::CannotUnload),
                ),
            });
        }
    } else if let Some(building) = own.kind.building() {
        let works = member.is_some() && !own.suspended;
        if !orders::is_former_hq(view, own) && works {
            for (unit, values) in makes(data, building) {
                let block = orders::order_block(data, view, own, values);
                found.push((Deed::Make(unit), block));
            }
            if building.upgrades() && !own.advanced {
                let block = if ap < 2 {
                    Some(Reason::NotEnoughAp)
                } else if view.money < data.match_values.upgrade_price {
                    Some(Reason::NotEnoughMoney)
                } else {
                    None
                };
                found.push((Deed::Upgrade, block));
            }
            if building == Building::Radar {
                let block = (!orders::can_scan(data, own)).then_some(Reason::NotEnoughAp);
                found.push((Deed::Scan, block));
            }
        }
        // Any order can be taken back in any own turn.
        let numbers = own.orders.iter().map(|order| order.number);
        found.extend(numbers.map(|number| free(Deed::Cancel(number))));
    }
    if ap > 0 && !own.suspended {
        let hurt = orders::repairable(data, view, own);
        found.extend(hurt.map(|hurt| free(Deed::Repair(hurt.actor))));
    }
    found
}

/// What an attack that waits for a second press aims at, and with which weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    At(Handle, usize),
    Ground(Tile, usize),
    /// Lets this passenger off there.
    Off(Tile, Handle),
    /// Touches down there.
    Land(Tile),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub selected: Option<Handle>,
    pub pointed: Option<Tile>,
    /// Tiles the next move goes through first.
    pub waypoints: Vec<Tile>,
    /// An attack that waits for a second press.
    pub held: Option<Aim>,
    /// A deed that waits for a second press.
    pub asked: Option<Deed>,
    /// How often the player asked for something else to do at the pointed tile.
    turned: usize,
    /// Where new units should come out.
    pub exit: Option<Direction>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Preview {
    Move(MovePreview),
    NoMove(RouteError),
    Attack(Handle, AttackPreview),
    /// An area weapon fires at a tile, with everything in sight that it hits.
    Blast {
        weapon: usize,
        at: Tile,
        hits: Vec<BlastHit>,
    },
    /// A passenger gets off at the pointed tile.
    Unload(Handle, Tile),
    /// The selected aircraft lands on the pointed tile.
    Land(Tile),
    /// Someone of the player's stands there too.
    Select(Handle),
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
            .filter(|own| has_use(data, view, own))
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
        (self.held, self.asked) = (None, None);
        (self.turned, self.exit) = (0, None);
    }

    pub fn point(&mut self, tile: Option<Tile>) {
        if self.pointed != tile {
            self.turned = 0;
        }
        self.pointed = tile;
    }

    /// Forgets whatever no longer exists.
    pub fn refresh(&mut self, view: &View) {
        let exists = |actor: &Handle| {
            view.own.iter().any(|own| own.actor == *actor)
                || view.others.iter().any(|other| other.actor == *actor)
        };
        self.selected = self.selected.filter(exists);
        self.held = self.held.filter(|aim| match aim {
            Aim::At(target, _) => exists(target),
            Aim::Ground(..) | Aim::Off(..) | Aim::Land(..) => true,
        });
        self.asked = None;
    }

    /// Carries a deed out, or asks for a second press first.
    pub fn deed(&mut self, data: &Data, view: &View, deed: Deed) -> Option<GroupOrder<Handle>> {
        let own = self.own(view)?;
        let offered = deeds(data, view, own);
        if !offered.contains(&(deed, None)) {
            return None;
        }
        let order = deed.order(data, view, own, self.exit)?;
        self.held = None;
        if deed.is_final(view) && self.asked.replace(deed) != Some(deed) {
            return None;
        }
        self.asked = None;
        Some(order)
    }

    /// The next side where new units should come out, or no wish.
    pub fn next_exit(&mut self) {
        let place = self.exit.and_then(|exit| {
            let mut all = Direction::ALL.iter();
            all.position(|it| *it == exit)
        });
        self.exit = match place {
            None => Some(Direction::ALL[0]),
            Some(at) => Direction::ALL.get(at + 1).copied(),
        };
    }

    /// Something else to do at the pointed tile, such as another weapon or target.
    pub fn turn(&mut self, data: &Data, view: &View) {
        if self.options(data, view).len() > 1 {
            self.turned += 1;
            self.held = None;
        }
    }

    /// What pressing the pointed tile is about.
    pub fn preview(&self, data: &Data, view: &View) -> Option<Preview> {
        let mut options = self.options(data, view);
        if options.is_empty() {
            return None;
        }
        Some(options.swap_remove(self.turned % options.len()))
    }

    /// Everything a press there could be about, the likeliest first.
    pub fn options(&self, data: &Data, view: &View) -> Vec<Preview> {
        let (Some(tile), Some(own)) = (self.pointed, self.own(view)) else {
            return Vec::new();
        };
        // An aircraft also deals with whatever is right below it.
        let here = own.tile == tile;
        if here && own.layer == Layer::Ground || view.turn.is_none() || own.kind.is_building() {
            return Vec::new();
        }
        let enemies = enemies_at(view, tile);
        let unit = enemies.iter().find(|enemy| enemy.kind.is_unit());
        if self.able(view).is_none() {
            if here {
                return Vec::new();
            }
            return unit.map(|_| Preview::Finished).into_iter().collect();
        }
        let (mut attacks, mut limit) = (Vec::new(), None);
        for enemy in &enemies {
            match preview::attack(data, view, own, enemy) {
                Ok(found) => attacks.extend(found.into_iter().map(|it| (enemy.actor, it))),
                Err(why) if enemy.kind.is_unit() => {
                    limit = Some(Preview::NoAttack(enemy.actor, why));
                }
                Err(_) => {}
            }
        }
        attacks.sort_by_key(|(_, found)| std::cmp::Reverse(found.damage));
        let (mut blasts, mut wide) = (Vec::new(), Vec::new());
        let weapons = match own.kind {
            Kind::Unit(unit) => &data.unit_values(unit).weapons[..],
            Kind::Building(_) => &[],
        };
        for (weapon, &id) in weapons.iter().enumerate() {
            let values = data.weapon(id);
            if values.blast.is_none() || !visible_tiles(data, view).contains(&tile) {
                continue;
            }
            match aim(data, &view.board, values, own.placed(), tile) {
                Ok(()) => {
                    let hits = preview::blast(data, view, own, weapon, tile);
                    let good = hits.iter().any(|hit| !hit.own);
                    let blast = Preview::Blast {
                        weapon,
                        at: tile,
                        hits,
                    };
                    if good { &mut blasts } else { &mut wide }.push(blast);
                }
                Err(why) if attacks.is_empty() => {
                    let why = NoAttack::Limit(why);
                    limit = unit.map(|enemy| Preview::NoAttack(enemy.actor, why));
                }
                Err(_) => {}
            }
        }
        let mine = self.pick(view, tile).filter(|_| !here);
        let lands = landing(data, view, own, tile).filter(|_| !here);
        let mut options: Vec<_> = lands
            .map(|_| Preview::Land(tile))
            .into_iter()
            .chain(
                attacks
                    .into_iter()
                    .map(|(enemy, found)| Preview::Attack(enemy, found)),
            )
            .chain(blasts)
            .chain(mine.map(Preview::Select))
            .collect();
        let mut through = self.waypoints.clone();
        through.push(tile);
        let way = match here {
            true => None,
            false => preview::route(data, view, own, &through),
        };
        if let Some(found) = way {
            // Whoever can take a building most likely wants to go there.
            let takes = matches!(own.kind, Kind::Unit(it) if data.unit_values(it).can_capture());
            let at = if takes { 0 } else { options.len() };
            options.insert(at, Preview::Move(found));
        }
        let landings = orders::unloads(data, view, own);
        options.extend(landings.into_iter().filter_map(|order| match order {
            GroupOrder::Unload { passenger, at, .. } if at == tile => {
                Some(Preview::Unload(passenger, at))
            }
            _ => None,
        }));
        // Firing at nobody is allowed, but hardly ever meant.
        options.extend(wide);
        if options.is_empty() && !here {
            let far = || preview::blocked(data, view, own, tile).map(Preview::NoMove);
            options.extend(limit.or_else(far));
        }
        options
    }

    /// Carries out what the preview shows, holds an attack for a second press, or selects.
    pub fn press(&mut self, data: &Data, view: &View) -> Option<GroupOrder<Handle>> {
        let tile = self.pointed?;
        self.asked = None;
        let preview = self.preview(data, view);
        let acts = matches!(
            preview,
            Some(
                Preview::Attack(..)
                    | Preview::Blast { .. }
                    | Preview::Land(_)
                    | Preview::Move(_)
                    | Preview::Unload(..)
            )
        );
        if let Some(actor) = self.pick(view, tile).filter(|_| !acts) {
            self.select(Some(actor));
            return None;
        }
        match preview {
            Some(Preview::Land(at)) => {
                let aim = Aim::Land(at);
                if self.held.replace(aim) != Some(aim) {
                    return None;
                }
                self.held = None;
                landing(data, view, self.own(view)?, at)
            }
            Some(Preview::Attack(target, found)) => {
                let aim = Aim::At(target, found.weapon);
                if self.held.replace(aim) != Some(aim) {
                    return None;
                }
                self.held = None;
                Some(GroupOrder::Attack {
                    actor: self.selected?,
                    weapon: found.weapon,
                    target,
                })
            }
            Some(Preview::Blast { weapon, at, .. }) => {
                let aim = Aim::Ground(at, weapon);
                if self.held.replace(aim) != Some(aim) {
                    return None;
                }
                self.held = None;
                Some(GroupOrder::Bombard {
                    actor: self.selected?,
                    weapon,
                    at,
                })
            }
            Some(Preview::Unload(passenger, at)) => {
                let aim = Aim::Off(at, passenger);
                if self.held.replace(aim) != Some(aim) {
                    return None;
                }
                self.held = None;
                Some(GroupOrder::Unload {
                    actor: self.selected?,
                    passenger,
                    at,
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
        here.sort_by_key(|own| (own.kind.is_building(), order(own.layer)));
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
        self.asked.take().is_some()
            || self.held.take().is_some()
            || self.waypoints.pop().is_some()
            || self.selected.take().is_some()
    }
}

/// Who comes first where several share a tile: from the top down, and whoever is aboard after its
/// ship.
fn order(layer: Layer) -> u8 {
    match layer {
        Layer::Air => 0,
        Layer::Ground | Layer::Surface => 1,
        Layer::Aboard => 2,
        Layer::Submerged => 3,
    }
}

/// Everything of others in sight there, whether or not a weapon could harm it.
fn enemies_at(view: &View, tile: Tile) -> Vec<&Other> {
    let others = view.others.iter();
    others
        .filter(|other| other.tile == tile && other.in_sight)
        .collect()
}

#[cfg(test)]
mod tests {
    use rules::{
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
            layer: Layer::Ground,
            health: Some(100),
            rest: false,
            suspended: false,
            job: None,
            claims: false,
            advanced: false,
            aboard: vec![],
            landed: false,
            ordered: false,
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
            layer: Layer::Ground,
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
                pinged: vec![],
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
        assert_eq!(hand.held, Some(Aim::At(Handle(2), 0)));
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
        assert_eq!(hand.held, Some(Aim::At(Handle(4), 0)));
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
    fn an_enemy_building_can_be_entered_or_attacked() {
        let (data, mut view) = table();
        view.others[1].kind = Kind::Building(Building::Barracks);
        view.others[1].health = Some(200);
        let mut hand = Hand::default();
        hand.select(Some(Handle(0)));
        hand.point(Some(Tile::new(0, 0)));
        assert!(matches!(hand.preview(&data, &view), Some(Preview::Move(_))));
        hand.turn(&data, &view);
        let found = hand.preview(&data, &view);
        assert!(matches!(found, Some(Preview::Attack(Handle(3), _))));
        // Another tile starts again with the likeliest.
        hand.point(Some(Tile::new(1, 1)));
        hand.point(Some(Tile::new(0, 0)));
        assert!(matches!(hand.preview(&data, &view), Some(Preview::Move(_))));
        // A Tank cannot capture, so it shoots first.
        hand.select(Some(Handle(1)));
        let found = hand.preview(&data, &view);
        assert!(matches!(found, Some(Preview::Attack(Handle(3), _))));
    }

    #[test]
    fn a_unit_is_ordered_with_two_presses() {
        let (data, mut view) = table();
        view.money = 1000;
        view.own[0].kind = Kind::Building(Building::Factory);
        view.own[0].health = Some(200);
        let tank = Deed::Make(data.unit_id("tank").unwrap());
        let mut hand = Hand::default();
        hand.select(Some(Handle(0)));
        assert_eq!(hand.deed(&data, &view, tank), None);
        assert_eq!(hand.asked, Some(tank));
        hand.next_exit();
        let order = hand.deed(&data, &view, tank);
        let north = Some(Direction::ALL[0]);
        assert!(matches!(order, Some(GroupOrder::Produce { exit, .. }) if exit == north));
        assert_eq!(hand.asked, None);
        view.money = 0;
        assert_eq!(hand.deed(&data, &view, tank), None);
        assert_eq!(hand.asked, None, "what cannot be paid is not even asked");
        let offered = deeds(&data, &view, &view.own[0]);
        assert!(offered.contains(&(tank, Some(Reason::NotEnoughMoney))));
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
