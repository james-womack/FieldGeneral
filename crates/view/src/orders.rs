//! Every order that looks legal to one player, judged from their view alone with the shared rules.
//! The simulation accepts each of them.

use alloc::vec::Vec;

use rules::{
    actor::{Kind, Opening},
    board::{Direction, Tile},
    combat::{Body, aim, shot},
    command::{GroupOrder, Handle, Job, Reason},
    data::{Ability, Building, Data, Tier, Unit, UnitId, WeaponId},
    economy::{SLOTS, can_clear, full_health, ground_fits, makes, repairs, stands_on},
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

/// What a weapon would hit, or `None` for what can never be damaged.
pub(crate) fn body<'a>(data: &'a Data, other: &Other) -> Option<Body<'a>> {
    match other.kind {
        Kind::Unit(unit) => Some(Body::Unit(data.unit_values(unit))),
        Kind::Building(Building::Hq) => None,
        Kind::Building(_) => other.owner.map(|_| Body::Building),
    }
}

pub fn attacks(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let mut found = Vec::new();
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    for (weapon, &id) in weapons.iter().enumerate() {
        for other in view.others.iter().filter(|other| other.in_sight) {
            let Some(target) = body(data, other) else {
                continue;
            };
            let weapon_values = data.weapon(id);
            if shot(
                data,
                &view.board,
                weapon_values,
                target,
                own.tile,
                other.tile,
            )
            .is_ok()
            {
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
    let area = |weapon: &(usize, &WeaponId)| data.weapon(*weapon.1).blast.is_some();
    let mut weapons = weapons.iter().enumerate().filter(area).peekable();
    if weapons.peek().is_none() {
        return Vec::new();
    }
    let visible = visible_tiles(data, view);
    let mut found = Vec::new();
    for (weapon, &id) in weapons {
        let aims = |&at: &Tile| aim(data, &view.board, data.weapon(id), own.tile, at).is_ok();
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

/// The best route to every tile, as a preview would show them.
pub fn moves(data: &Data, view: &View, own: &Own) -> Vec<(Tile, GroupOrder<Handle>)> {
    let Some(values) = unit(data, own.kind) else {
        return Vec::new();
    };
    let is_unit = |kind: Kind| kind.is_unit();
    let occupant = |tile| {
        let mut mine = view.own.iter();
        let mut others = view.others.iter();
        if mine.any(|own| is_unit(own.kind) && own.tile == tile) {
            Occupant::Friend
        } else if others.any(|other| other.in_sight && is_unit(other.kind) && other.tile == tile) {
            Occupant::Enemy
        } else {
            Occupant::None
        }
    };
    let walker = Walker {
        data,
        board: &view.board,
        class: values.class,
        allowance: values.movement,
        used: own.activation.map_or(Quarters::default(), |own| own.used),
    };
    let routes = walker.routes(own.tile, occupant).into_iter();
    routes
        .map(|(tile, route)| {
            let order = GroupOrder::Move {
                actor: own.actor,
                route: route.steps,
            };
            (tile, order)
        })
        .collect()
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
pub fn claims(view: &View, own: &Own) -> bool {
    own.kind.is_unit() && !own.claims && view.board.has_well(own.tile)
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
        && reaches(data, &view.board, into, craft.tile, rider.tile)
        && rider.aboard.is_empty()
        && !rider.landed
        && !rider.ordered
}

/// Every passenger this craft could let off now, and where.
pub fn unloads(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let Kind::Unit(craft) = own.kind else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for rider in &own.aboard {
        let class = data.unit_values(rider.unit).class;
        for at in Direction::ALL
            .into_iter()
            .filter_map(|side| own.tile.step(side))
        {
            let mut mine = view.own.iter();
            let mut others = view.others.iter().filter(|other| other.in_sight);
            let taken = mine.any(|it| it.kind.is_unit() && it.tile == at)
                || others.any(|it| it.kind.is_unit() && it.tile == at);
            if !taken
                && reaches(data, &view.board, craft, own.tile, at)
                && stands_on(data, &view.board, class, at)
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
        hurt.actor != own.actor
            && repairs(data, own.kind, hurt.kind)
            && own.tile.distance(hurt.tile) <= 1
            && hurt.health < full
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

pub fn can_scan(own: &Own) -> bool {
    own.kind == Kind::Building(Building::Radar)
        && own.activation.is_some_and(|member| member.ap >= 2)
}
