//! Random orders for one player, chosen from what looks legal in their view.

use rules::{
    actor::Kind,
    command::{GroupOrder, Handle},
    data::Data,
};
use view::{
    Own, View,
    orders::{attacks, capture, moves, ready},
};

use crate::random::Random;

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
        if random.percent(75) && capture(data, view, own).is_some() {
            return GroupOrder::Capture { actor: own.actor };
        }
        let attacks = attacks(data, view, own);
        if random.percent(50)
            && let Some(attack) = random.pick(&attacks)
        {
            return attack.clone();
        }
        let moves = moves(data, view, own);
        // Otherwise few matches would ever reach an enemy HQ.
        let mut buildings = view.others.iter().filter(|other| other.kind == Kind::Hq);
        let onto = moves
            .iter()
            .find(|(tile, _)| buildings.any(|building| building.tile == *tile));
        if random.percent(40)
            && let Some((_, order)) = onto
        {
            return order.clone();
        }
        if let Some((_, order)) = random.pick(&moves) {
            return order.clone();
        }
    }
    GroupOrder::End
}
