//! Random orders for one player, chosen from what looks legal in their view.

use rules::{
    board::Direction,
    command::{GroupOrder, Handle, Job},
    data::Data,
    economy::exits,
};
use view::{
    Own, View,
    orders::{
        attacks, boards, bombards, can_scan, can_upgrade, capture, claims, depth, jobs, landings,
        moves, orderable, ready, repairable, unloads,
    },
    preview::blast,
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
        if random.percent(75)
            && let Some(building) = capture(data, view, own)
        {
            return work(own, Job::Capture(building));
        }
        if random.percent(60)
            && let Some(order) = economy(random, data, view, own)
        {
            return order;
        }
        let attacks = attacks(data, view, own);
        if random.percent(50)
            && let Some(attack) = random.pick(&attacks)
        {
            return attack.clone();
        }
        let blasts = bombards(data, view, own);
        if random.percent(60) && !blasts.is_empty() {
            // Now and then it fires where nobody seems to be, or at its own side.
            let hits = |order: &&GroupOrder<Handle>| match order {
                GroupOrder::Bombard { weapon, at, .. } => {
                    let hits = blast(data, view, own, *weapon, *at);
                    hits.iter().any(|hit| !hit.own)
                }
                _ => false,
            };
            let good: Vec<_> = blasts.iter().filter(hits).collect();
            return match random.pick(&good) {
                Some(good) if random.percent(80) => (*good).clone(),
                _ => random.pick(&blasts).expect("some").clone(),
            };
        }
        let moves = moves(data, view, own);
        // Otherwise few matches would ever reach an enemy HQ.
        let mut buildings = view.others.iter().filter(|other| other.kind.is_building());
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

fn work(own: &Own, job: Job<Handle>) -> GroupOrder<Handle> {
    GroupOrder::Work {
        actor: own.actor,
        job,
    }
}

/// Anything about money, land or buildings that this actor could do.
pub(crate) fn economy(
    random: &mut Random,
    data: &Data,
    view: &View,
    own: &Own,
) -> Option<GroupOrder<Handle>> {
    let actor = own.actor;
    let mut found = Vec::new();
    // What was begun is mostly finished.
    match own.job {
        Some(job) if jobs(data, view, own).contains(&job) => return Some(work(own, job)),
        _ => {}
    }
    if let Some(&job) = random.pick(&jobs(data, view, own)) {
        found.push(work(own, job));
    }
    if claims(data, view, own) {
        return Some(GroupOrder::Claim { actor });
    }
    let hurt: Vec<&Own> = repairable(data, view, own).collect();
    if let Some(target) = random.pick(&hurt) {
        let target = target.actor;
        found.push(GroupOrder::Repair { actor, target });
    }
    // Whoever is aboard gets off sooner or later, and few chances to board come up.
    let transfers = [boards(data, view, own), unloads(data, view, own)].concat();
    if let Some(order) = random.pick(&transfers) {
        found.push(order.clone());
    }
    if let Some((_, order)) = random.pick(&landings(data, view, own)) {
        found.push(order.clone());
    }
    found.extend(depth(data, view, own));
    if let Some(&unit) = random.pick(&orderable(data, view, own)) {
        let class = data.unit_values(unit).class;
        let sides = Direction::ALL.into_iter().filter(|&side| {
            let mut open = exits(data, &view.board, class, own.tile, Some(side));
            open.next().map(|spot| spot.tile) == own.tile.step(side)
        });
        let sides: Vec<_> = sides.collect();
        let exit = random.pick(&sides).copied().filter(|_| random.percent(50));
        found.push(GroupOrder::Produce { actor, unit, exit });
    }
    if let Some(order) = random.pick(&own.orders)
        && random.percent(20)
    {
        found.push(GroupOrder::Cancel {
            producer: actor,
            order: order.number,
        });
    }
    if can_upgrade(data, view, own) {
        found.push(GroupOrder::Upgrade { actor });
    }
    if can_scan(data, own) {
        found.push(GroupOrder::Scan { actor });
    }
    random.pick(&found).cloned()
}
