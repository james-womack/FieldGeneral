//! What an order would do, as far as the player can know (12.20, 12.21). Everything uses the
//! shared rules and the player's own view.

use alloc::{collections::BTreeSet, vec::Vec};

use rules::{
    actor::{Kind, Opening},
    board::Tile,
    combat::{AttackLimit, Body, aim, sees_tile, shot, splash},
    command::{GroupOrder, Handle},
    data::{Building, Data},
    economy::{capacity, full_health},
    numbers::{Quarters, delay},
    route::{Occupant, Route, RouteError, Walker},
};

use crate::{
    Other, Own, View,
    orders::{
        attacks, boards, body, bombards, can_scan, can_upgrade, claims, jobs, moves, orderable,
        repairable, unit, unloads,
    },
};

/// A move that can be ordered now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovePreview {
    pub route: Vec<Tile>,
    pub ap_cost: u32,
    pub ap_left: u32,
    pub points_left: Quarters,
    /// Ticks until the next activation if nothing else is done.
    pub delay: u32,
    /// Part of the route or its end is out of sight, so what is there may be old (12.22).
    pub old_information: bool,
    /// Visible enemies in range from the stopping place, with AP left to attack.
    pub in_range: Vec<Handle>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackPreview {
    pub weapon: usize,
    pub damage: u32,
    pub before: u32,
    pub after: u32,
    /// Full health of the target.
    pub full: u32,
}

/// Why an enemy in sight cannot be attacked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAttack {
    Unarmed,
    Indestructible,
    NotInSight,
    Limit(AttackLimit),
}

/// Your army and orders against what your buildings allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Supply {
    pub living: u32,
    pub reserved: u32,
    pub limit: u32,
}

impl Supply {
    pub fn left(self) -> u32 {
        self.limit.saturating_sub(self.living + self.reserved)
    }
}

pub fn supply(data: &Data, view: &View) -> Supply {
    let weight = |unit| data.unit_values(unit).supply;
    let units = view.own.iter().filter_map(|own| match own.kind {
        Kind::Unit(unit) => Some(weight(unit)),
        Kind::Building(_) => None,
    });
    let orders = view.own.iter().flat_map(|own| &own.orders);
    let aboard = view.own.iter().flat_map(|own| &own.aboard);
    let aboard: u32 = aboard.map(|it| weight(it.unit)).sum();
    Supply {
        living: units.sum::<u32>() + aboard,
        reserved: orders.map(|order| weight(order.unit)).sum(),
        limit: capacity(data, view.own.iter().filter_map(|own| own.kind.building())),
    }
}

/// Every tile whose ground the player sees now. Someone may still hide in trees there.
pub fn visible_tiles(data: &Data, view: &View) -> BTreeSet<Tile> {
    let scanned = view.turn.iter().flat_map(|turn| &turn.scanned);
    let mut found: BTreeSet<Tile> = scanned.copied().collect();
    for own in view.own.iter().filter(|own| !own.suspended) {
        let sight = unit(data, own.kind).map_or(data.match_values.building_sight, |it| it.sight);
        let tiles = view.board.tiles().map(|(tile, _)| tile);
        found.extend(tiles.filter(|&tile| sees_tile(data, &view.board, sight, own.tile, tile)));
    }
    found
}

/// Health as a whole percentage. A damaged survivor always shows 1 to 99.
pub fn percent(health: u32, full: u32) -> u32 {
    match health {
        0 => 0,
        health if health >= full => 100,
        health => (health * 100 / full).clamp(1, 99),
    }
}

/// Ticks until the next activation if the actor keeps `saved` AP.
pub fn delay_after(data: &Data, kind: Kind, saved: u32) -> u32 {
    let values = &data.match_values;
    let (speed, discount, ap) = match unit(data, kind) {
        Some(unit) => (unit.speed, values.unit_discount, unit.ap),
        None => (
            values.building_speed,
            values.building_discount,
            values.building_ap,
        ),
    };
    delay(values.base_cooldown, speed, discount, saved, ap)
}

/// The best route through every waypoint in order to the last tile. `None` if it cannot be done
/// in one move.
pub fn route(data: &Data, view: &View, own: &Own, through: &[Tile]) -> Option<MovePreview> {
    let values = unit(data, own.kind)?;
    let member = own.activation?;
    let is_unit = |kind: Kind| kind.is_unit();
    let mut walker = Walker {
        data,
        board: &view.board,
        class: values.class,
        allowance: values.movement,
        used: member.used,
    };
    let (&end, waypoints) = through.split_last()?;
    let mut steps = Vec::new();
    let mut at = own.tile;
    for (&tile, last) in waypoints
        .iter()
        .map(|tile| (tile, false))
        .chain([(&end, true)])
    {
        let occupant = |place| {
            let mut mine = view.own.iter();
            let mut others = view.others.iter();
            let enemy = |other: &Other| other.in_sight && is_unit(other.kind);
            if others.any(|other| enemy(other) && other.tile == place) {
                Occupant::Enemy
            } else if last
                && mine.any(|it| it.actor != own.actor && is_unit(it.kind) && it.tile == place)
            {
                Occupant::Friend
            } else {
                Occupant::None
            }
        };
        if tile == at {
            continue;
        }
        let Route { steps: more, used } = walker.routes(at, occupant).remove(&tile)?;
        steps.extend(more);
        walker.used = used;
        at = tile;
    }
    if steps.is_empty() || at == own.tile {
        return None;
    }
    let ap_left = member.ap.checked_sub(1)?;
    let seen = visible_tiles(data, view);
    let there = Own {
        tile: at,
        ..own.clone()
    };
    let in_range = match ap_left {
        0 => Vec::new(),
        _ => targets(data, view, &there),
    };
    Some(MovePreview {
        old_information: steps.iter().any(|tile| !seen.contains(tile)),
        route: steps,
        ap_cost: 1,
        ap_left,
        points_left: Quarters::from_quarters(
            values
                .movement
                .quarters()
                .saturating_sub(walker.used.quarters()),
        ),
        delay: delay_after(data, own.kind, ap_left),
        in_range,
    })
}

/// Enemies this actor could hit from where it stands.
pub fn targets(data: &Data, view: &View, own: &Own) -> Vec<Handle> {
    let mut found: Vec<Handle> = attacks(data, view, own)
        .into_iter()
        .filter_map(|order| match order {
            GroupOrder::Attack { target, .. } => Some(target),
            _ => None,
        })
        .collect();
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    let weapons = weapons.iter().map(|&weapon| data.weapon(weapon));
    for weapon in weapons.filter(|weapon| weapon.blast.is_some()) {
        for other in view.others.iter().filter(|other| other.in_sight) {
            let hurts = body(data, other).is_some_and(|body| {
                splash(data, &view.board, weapon, body, other.tile, other.tile) > 0
            });
            if hurts && aim(data, &view.board, weapon, own.tile, other.tile).is_ok() {
                found.push(other.actor);
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Every weapon that can hit the target, the most damaging first, or the limit that stops all.
pub fn attack(
    data: &Data,
    view: &View,
    own: &Own,
    target: &Other,
) -> Result<Vec<AttackPreview>, NoAttack> {
    let hit = body(data, target).ok_or(NoAttack::Indestructible)?;
    let full = full_health(data, target.kind).ok_or(NoAttack::Indestructible)?;
    let before = target.health.filter(|_| target.in_sight);
    let before = before.ok_or(NoAttack::NotInSight)?;
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    let mut limit = NoAttack::Unarmed;
    let mut found = Vec::new();
    for (weapon, &id) in weapons.iter().enumerate() {
        match shot(
            data,
            &view.board,
            data.weapon(id),
            hit,
            own.tile,
            target.tile,
        ) {
            Ok(damage) => found.push(AttackPreview {
                weapon,
                damage,
                before,
                after: before.saturating_sub(damage),
                full,
            }),
            Err(error) => limit = NoAttack::Limit(error),
        }
    }
    found.sort_by_key(|preview| core::cmp::Reverse(preview.damage));
    match found.is_empty() {
        true => Err(limit),
        false => Ok(found),
    }
}

/// What a blast would do to one thing in sight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlastHit {
    pub target: Handle,
    pub own: bool,
    pub damage: u32,
    pub before: u32,
    pub after: u32,
    pub full: u32,
}

/// Everything in sight, your own too, that an area weapon would hit around this tile. Someone
/// hidden there is never hinted at.
pub fn blast(data: &Data, view: &View, own: &Own, weapon: usize, at: Tile) -> Vec<BlastHit> {
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    let weapon = weapons.get(weapon).map(|&weapon| data.weapon(weapon));
    let Some((weapon, radius)) = weapon.and_then(|it| Some((it, it.blast?))) else {
        return Vec::new();
    };
    let hit = |target, own, kind, tile: Tile, body, before: u32| {
        if tile.distance(at) > radius {
            return None;
        }
        let damage = splash(data, &view.board, weapon, body, at, tile);
        (damage > 0).then_some(BlastHit {
            target,
            own,
            damage,
            before,
            after: before.saturating_sub(damage),
            full: full_health(data, kind)?,
        })
    };
    let mine = view.own.iter().filter_map(|it| {
        let body = match it.kind {
            Kind::Unit(unit) => Body::Unit(data.unit_values(unit)),
            Kind::Building(Building::Hq) => return None,
            Kind::Building(_) => Body::Building,
        };
        hit(it.actor, true, it.kind, it.tile, body, it.health?)
    });
    let others = view.others.iter().filter(|other| other.in_sight);
    let others = others.filter_map(|it| {
        let body = body(data, it)?;
        hit(it.actor, false, it.kind, it.tile, body, it.health?)
    });
    others.chain(mine).collect()
}

/// Whether a member seems able to do anything now, apart from canceling orders.
pub fn has_use(data: &Data, view: &View, own: &Own) -> bool {
    !moves(data, view, own).is_empty()
        || !jobs(data, view, own).is_empty()
        || !attacks(data, view, own).is_empty()
        || !bombards(data, view, own).is_empty()
        || !orderable(data, view, own).is_empty()
        || claims(view, own)
        || can_upgrade(data, view, own)
        || can_scan(own)
        || repairable(data, view, own).next().is_some()
        || !boards(data, view, own).is_empty()
        || !unloads(data, view, own).is_empty()
}

/// Members that seem able to do something and have done nothing yet, for the **End** button.
/// Resting ones never count (M15).
pub fn unused(data: &Data, view: &View) -> usize {
    let members = view.own.iter().filter(|own| {
        let full = unit(data, own.kind).map_or(data.match_values.building_ap, |unit| unit.ap);
        let fresh = own.activation.filter(|member| {
            member.opening != Opening::Skipped && !member.attacked && member.ap == full
        });
        fresh.is_some() && !own.rest
    });
    members.filter(|own| has_use(data, view, own)).count()
}

/// Why a route is refused, for drawing the reason at the pointed tile.
pub fn blocked(data: &Data, view: &View, own: &Own, tile: Tile) -> Option<RouteError> {
    let values = unit(data, own.kind)?;
    let is_unit = |kind: Kind| kind.is_unit();
    if view
        .own
        .iter()
        .any(|it| is_unit(it.kind) && it.tile == tile)
    {
        return Some(RouteError::StopTaken);
    }
    let walker = Walker {
        data,
        board: &view.board,
        class: values.class,
        allowance: values.movement,
        used: Quarters::default(),
    };
    match walker.enter(Quarters::default(), tile) {
        Err(error) => Some(error),
        Ok(_) => Some(RouteError::TooFar),
    }
}
