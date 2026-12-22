//! Every order that looks legal to one player, judged from their view alone with the shared rules.
//! The simulation must accept each of them.

use rules::{
    actor::{Kind, Opening},
    board::Tile,
    combat::shot,
    command::{GroupOrder, Handle},
    data::{Data, Unit},
    numbers::Quarters,
    route::{Occupant, Walker},
};
use view::{Own, View};

use crate::random::Random;

fn unit(data: &Data, kind: Kind) -> Option<&Unit> {
    match kind {
        Kind::Unit(unit) => Some(data.unit_values(unit)),
        Kind::Hq => None,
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

pub fn attacks(data: &Data, view: &View, own: &Own) -> Vec<GroupOrder<Handle>> {
    let mut found = Vec::new();
    let weapons = unit(data, own.kind).map_or(&[][..], |unit| &unit.weapons);
    for (weapon, &id) in weapons.iter().enumerate() {
        for other in view.others.iter().filter(|other| other.in_sight) {
            let Some(target) = unit(data, other.kind) else {
                continue;
            };
            let weapon_values = data.weapon(id);
            if shot(data, weapon_values, target.armor, own.tile, other.tile).is_ok() {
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

/// The best route to every tile, as a preview would show them.
pub fn moves(data: &Data, view: &View, own: &Own) -> Vec<(Tile, GroupOrder<Handle>)> {
    let Some(values) = unit(data, own.kind) else {
        return Vec::new();
    };
    let is_unit = |kind| kind != Kind::Hq;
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

/// One random order for the open group.
pub fn choose(random: &mut Random, data: &Data, view: &View) -> GroupOrder<Handle> {
    let turn = view.turn.as_ref().expect("this player is in control");
    let undoable: Vec<_> = turn
        .actions
        .iter()
        .filter(|standing| standing.blocked.is_none())
        .collect();
    if random.percent(25)
        && let Some(standing) = random.pick(&undoable)
    {
        let action = standing.action;
        return GroupOrder::Undo { action };
    }
    let ready: Vec<&Own> = ready(view).collect();
    if random.percent(90)
        && let Some(own) = random.pick(&ready)
    {
        let attacks = attacks(data, view, own);
        if random.percent(50)
            && let Some(attack) = random.pick(&attacks)
        {
            return attack.clone();
        }
        let moves = moves(data, view, own);
        if let Some((_, order)) = random.pick(&moves) {
            return order.clone();
        }
    }
    GroupOrder::End
}
