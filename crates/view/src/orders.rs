//! Every order that looks legal to one player, judged from their view alone with the shared rules.
//! The simulation accepts each of them.

use alloc::vec::Vec;

use rules::{
    actor::{Kind, Opening},
    board::{Direction, Layer, Spot, Tile},
    combat::{aim, attack_ap, shot},
    command::{GroupOrder, Handle, Job, Reason},
    data::{Ability, Building, Data, MovementClass, Tier, Unit, UnitId, WeaponId},
    economy::{SLOTS, can_clear, full_health, ground_fits, holds_wells, layer_on, makes, repairs},
    numbers::Quarters,
    route::{Occupant, Walker},
    transport::{has_room, reaches},
};

use crate::{
    Other, Own, View,
    preview::{supply, visible_tiles},
};

pub(crate) fn unit(data: &Data, kind: Kind) -> Option<&Unit> {
    match kind {
        Kind::Unit(unit) => Some(data.unit_values(unit)),
        Kind::Building(_) => None,
    }
}

/// Members that can act now.
pub fn ready(view: &View) -> impl Iterator<Item = &Own> {
    view.own.iter().filter(|own| {
        let member = own.activation.filter(|member| {
            member.opening != Opening::Skipped && !member.attacked && member.ap > 0
        });
        member.is_some() && !own.rest
    })
}

/// HQs and neutral buildings can never be damaged.
pub(crate) fn is_protected(other: &Other) -> bool {
    match other.kind {
        Kind::Unit(_) => false,
        Kind::Building(Building::Hq) => true,
        Kind::Building(_) => other.owner.is_none(),
    }
}

/// Whether an actor has the AP for a weapon, or will have it when its turn comes.
fn can_pay(data: &Data, own: &Own, weapon: WeaponId) -> bool {
    let full = unit(data, own.kind).map_or(0, |unit| unit.ap);
    let ap = own.activation.map_or(full, |member| member.ap);
    attack_ap(data, data.weapon(weapon), own.layer, ap).is_some()
}

pub fn attacks(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let mut found = Vec::new();
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    for (weapon, &id) in weapons.iter().enumerate() {
        if !can_pay(data, own, id) {
            continue;
        }
        let others = view.others.iter();
        for other in others.filter(|other| other.in_sight && !is_protected(other)) {
            let values = data.weapon(id);
            if shot(data, &view.board, values, own.placed(), other.placed()).is_ok() {
                found.push(GroupOrder::Attack {
                    actor: own.actor,
                    weapon,
                    target: other.actor,
                });
            }
        }
    }
    found
}

/// Every tile an area weapon could fire at from where the unit stands.
pub fn bombards(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    let area = |weapon: &(usize, &WeaponId)| {
        data.weapon(*weapon.1).blast.is_some() && can_pay(data, own, *weapon.1)
    };
    let mut weapons = weapons.iter().enumerate().filter(area).peekable();
    if weapons.peek().is_none() {
        return Vec::new();
    }
    let visible = visible_tiles(data, view);
    let mut found = Vec::new();
    for (weapon, &id) in weapons {
        let aims = |&at: &Tile| aim(data, &view.board, data.weapon(id), own.placed(), at).is_ok();
        found.extend(
            visible
                .iter()
                .copied()
                .filter(aims)
                .map(|at| GroupOrder::Bombard {
                    actor: own.actor,
                    weapon,
                    at,
                }),
        );
    }
    found
}

/// Whom the player knows to be in a spot, besides the moving unit itself.
pub(crate) fn occupant(view: &View, mover: Handle, spot: Spot) -> Occupant {
    let there = |kind: Kind, it: Spot| kind.is_unit() && it == spot;
    let mut mine = view.own.iter();
    let mut others = view.others.iter().filter(|other| other.in_sight);
    if mine.any(|own| own.actor != mover && there(own.kind, own.placed().spot)) {
        Occupant::Friend
    } else if others.any(|other| there(other.kind, other.placed().spot)) {
        Occupant::Enemy
    } else {
        Occupant::None
    }
}

/// The unit about to move, if this is one.
pub(crate) fn walker<'a>(data: &'a Data, view: &'a View, own: &Own) -> Option<Walker<'a>> {
    Some(Walker {
        data,
        board: &view.board,
        unit: unit(data, own.kind)?,
        used: own.activation.map_or(Quarters::default(), |own| own.used),
    })
}

/// The best route to every tile, as a preview would show them.
pub fn moves(data: &Data, view: &View, own: &Own) -> Vec<(Tile, GroupOrder<Handle>)> {
    let Some(walker) = walker(data, view, own) else {
        return Vec::new();
    };
    let routes = walker.routes(own.placed().spot, |spot| occupant(view, own.actor, spot));
    routes
        .into_iter()
        .map(|(tile, route)| {
            let order = GroupOrder::Move {
                actor: own.actor,
                route: route.steps,
            };
            (tile, order)
        })
        .collect()
}

/// Whether an aircraft could touch down on this tile once it is above.
pub fn can_land(data: &Data, view: &View, own: &Own, tile: Tile) -> bool {
    let Some(values) = unit(data, own.kind).filter(|unit| unit.class == MovementClass::Air) else {
        return false;
    };
    let mut mine = view.own.iter();
    let site = mine.find(|it| it.kind == Kind::Building(Building::Airfield) && it.tile == tile);
    if let Some(site) = site {
        let ground = Spot::ground(tile);
        return !site.suspended && occupant(view, own.actor, ground) == Occupant::None;
    }
    let mut mine = view.own.iter();
    let room = mine.find_map(|it| {
        let held = unit(data, it.kind)?.hangar();
        (it.tile == tile && held > 0).then_some(held)
    });
    let aboard = view.own.iter();
    let aboard =
        aboard.filter(|it| it.actor != own.actor && it.tile == tile && it.layer == Layer::Aboard);
    values.can(Ability::LandOnCarrier)
        && own.aboard.is_empty()
        && room.is_some_and(|room| aboard.count() < room as usize)
}

/// Every place this aircraft could land on now, with the best way there.
pub fn landings(data: &Data, view: &View, own: &Own) -> Vec<(Tile, GroupOrder<Handle>)> {
    let Some(walker) = walker(data, view, own) else {
        return Vec::new();
    };
    let mut tiles: Vec<Tile> = view.own.iter().map(|it| it.tile).collect();
    tiles.sort_unstable();
    tiles.dedup();
    let spot = own.placed().spot;
    let fits = tiles
        .into_iter()
        .filter(|&tile| can_land(data, view, own, tile));
    fits.filter_map(|tile| {
        let route = match tile == own.tile {
            true if own.layer == Layer::Air => Vec::new(),
            true => return None,
            false => {
                let known = |spot| occupant(view, own.actor, spot);
                walker.route_over(spot, tile, known)?.steps
            }
        };
        let actor = own.actor;
        Some((tile, GroupOrder::Land { actor, route }))
    })
    .collect()
}

/// The order that takes a submarine down or up now.
pub fn depth(data: &Data, view: &View, own: &Own) -> Option<GroupOrder<Handle>> {
    if !unit(data, own.kind)?.can(Ability::Dive) {
        return None;
    }
    let (actor, values) = (own.actor, &data.match_values);
    let (to, cost, order) = match own.layer {
        Layer::Submerged => (
            Layer::Surface,
            values.surface_ap,
            GroupOrder::Surface { actor },
        ),
        _ => (Layer::Submerged, values.dive_ap, GroupOrder::Dive { actor }),
    };
    let ap = own.activation.map_or(0, |member| member.ap);
    let free = occupant(view, actor, Spot::new(own.tile, to)) == Occupant::None;
    (ap >= cost && free).then_some(order)
}

/// The building this unit could capture where it stands.
pub fn capture(data: &Data, view: &View, own: &Own) -> Option<Handle> {
    if !unit(data, own.kind)?.can_capture() {
        return None;
    }
    let mut others = view.others.iter();
    let building = others.find(|other| other.kind.is_building() && other.tile == own.tile)?;
    Some(building.actor)
}

/// Every job this unit could begin or go on with where it stands and with the money there is.
pub fn jobs(data: &Data, view: &View, own: &Own) -> Vec<Job<Handle>> {
    let mut found: Vec<_> = capture(data, view, own)
        .map(Job::Capture)
        .into_iter()
        .collect();
    let builds =
        unit(data, own.kind).is_some_and(|unit| unit.abilities.contains(&Ability::Construct));
    if !builds {
        return found;
    }
    let mut mine = view.own.iter();
    let site = mine.find(|it| it.kind.is_building() && it.tile == own.tile);
    match site {
        Some(site) if site.kind != Kind::Building(Building::Hq) => {
            found.push(Job::Demolish(site.actor));
        }
        Some(_) => {}
        None if found.is_empty() => {
            for building in Building::ALL {
                let job = Job::Build(building);
                let price = data.building(building).price;
                let paid = finishes(view, own, job);
                let fits = ground_fits(&view.board, building, own.tile);
                if fits && price.is_some_and(|price| paid || price <= view.money) {
                    found.push(job);
                }
            }
        }
        None => {}
    }
    if view.board.terrain(own.tile).is_some_and(can_clear) {
        found.push(Job::Clear);
    }
    found
}

/// Whether this would be the second half of a job, which costs no more money. A move loses the
/// first half.
pub fn finishes(view: &View, own: &Own, job: Job<Handle>) -> bool {
    let moved = view.turn.iter().flat_map(|turn| &turn.actions);
    let mut moved = moved.filter(|action| action.actor == own.actor);
    own.job == Some(job) && moved.next().is_none()
}

/// Whether this unit could take the Oil Well it stands on.
pub fn claims(data: &Data, view: &View, own: &Own) -> bool {
    holds_wells(data, own.placed()) && !own.claims && view.board.has_well(own.tile)
}

/// Every way this unit could get on a craft or take someone aboard now.
pub fn boards(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let mut found = Vec::new();
    let near = view.own.iter();
    for other in near.filter(|other| other.tile.distance(own.tile) == 1) {
        for (rider, craft) in [(own, other), (other, own)] {
            if boards_onto(data, view, rider, craft) {
                found.push(GroupOrder::Board {
                    actor: own.actor,
                    passenger: rider.actor,
                    craft: craft.actor,
                });
            }
        }
    }
    found
}

fn boards_onto(data: &Data, view: &View, rider: &Own, craft: &Own) -> bool {
    let (Kind::Unit(unit), Kind::Unit(into)) = (rider.kind, craft.kind) else {
        return false;
    };
    let aboard: Vec<UnitId> = craft.aboard.iter().map(|it| it.unit).collect();
    has_room(data, into, &aboard, unit)
        && rider.layer == Layer::Ground
        && reaches(data, &view.board, craft.placed(), rider.tile)
        && rider.aboard.is_empty()
        && !rider.landed
        && !rider.ordered
}

/// Every passenger this craft could let off now, and where.
pub fn unloads(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let mut found = Vec::new();
    for rider in &own.aboard {
        let class = data.unit_values(rider.unit).class;
        for at in Direction::ALL
            .into_iter()
            .filter_map(|side| own.tile.step(side))
        {
            if occupant(view, rider.actor, Spot::ground(at)) == Occupant::None
                && reaches(data, &view.board, own.placed(), at)
                && layer_on(data, &view.board, class, at).is_some()
            {
                found.push(GroupOrder::Unload {
                    actor: own.actor,
                    passenger: rider.actor,
                    at,
                });
            }
        }
    }
    found
}

/// Everything of yours that this actor could repair now.
pub fn repairable<'a>(
    data: &'a Data,
    view: &'a View,
    own: &'a Own,
) -> impl Iterator<Item = &'a Own> {
    view.own.iter().filter(move |hurt| {
        let full = full_health(data, hurt.kind);
        hurt.actor != own.actor && repairs(data, own.placed(), hurt.placed()) && hurt.health < full
    })
}

/// Why a producer cannot take an order for a unit now.
pub fn order_block(data: &Data, view: &View, own: &Own, wanted: &Unit) -> Option<Reason> {
    let ap = own.activation.map_or(0, |member| member.ap);
    if wanted.tier == Tier::Advanced && !own.advanced {
        Some(Reason::NotUpgraded)
    } else if own.orders.len() >= SLOTS {
        Some(Reason::SlotsFull)
    } else if ap == 0 {
        Some(Reason::Finished)
    } else if view.money < wanted.price {
        Some(Reason::NotEnoughMoney)
    } else if supply(data, view).left() < wanted.supply {
        Some(Reason::NotEnoughSupply)
    } else {
        None
    }
}

/// Units this producer could order now.
pub fn orderable(data: &Data, view: &View, own: &Own) -> Vec<UnitId> {
    let Some(building) = own.kind.building().filter(|_| !is_former_hq(view, own)) else {
        return Vec::new();
    };
    makes(data, building)
        .filter(|(_, wanted)| order_block(data, view, own, wanted).is_none())
        .map(|(unit, _)| unit)
        .collect()
}

/// A captured HQ makes and pays nothing.
pub fn is_former_hq(view: &View, own: &Own) -> bool {
    own.kind == Kind::Building(Building::Hq) && view.hq != own.actor
}

pub fn can_upgrade(data: &Data, view: &View, own: &Own) -> bool {
    let price = data.match_values.upgrade_price;
    own.kind.building().is_some_and(Building::upgrades)
        && !own.advanced
        && own.activation.is_some_and(|member| member.ap >= 2)
        && view.money >= price
}

pub fn can_scan(data: &Data, own: &Own) -> bool {
    let cost = match own.kind {
        Kind::Building(Building::Radar) => 2,
        Kind::Unit(unit) if data.unit_values(unit).can(Ability::Sonar) => {
            data.match_values.sonar_ap
        }
        _ => return false,
    };
    own.activation.is_some_and(|member| member.ap >= cost)
}
