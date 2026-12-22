//! Random hidden twins (13.47). Two matches differ only in what far units do that one player never
//! sees. Everything sent to that player must stay the same.
//!
//! The watched player and the enemy units near them play the same random plan in both matches. The
//! enemy keeps one observer in place that always sees the watched units. Without it, a far unit due
//! first could pull a near one into its group, ahead of a watched unit nobody saw (B9).

use rules::{
    actor::{Kind, Opening},
    board::{Board, Tile},
    command::{ActorId, Command, GroupOrder, Handle, Order, PlayerId, Reason},
    data::{BUILT_IN, Data, Terrain},
};
use sim::{MatchCommand, Seat, Setup};
use view::{
    Own, View,
    orders::{attacks, capture, moves, ready},
};

use crate::{
    matches::Table,
    random::Random,
    screens::{self, Learned},
};

const WATCHED: PlayerId = PlayerId(0);
const OTHER: PlayerId = PlayerId(1);
const OBSERVER: Tile = Tile::new(3, 3);
/// Far units stay east of this, out of sight of everything near the observer.
const FAR: u8 = 14;

/// What the hidden units do differently.
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    /// They move, rest and fight nobody, while units near the watched player follow their own plan.
    Far,
    /// They begin captures of a third player's HQ, take them back or abandon them. None is ever
    /// finished, since everyone is told of an elimination.
    Capture,
}

/// The enemy keeps its observer in place. Its far Infantry can reach the third player's HQ.
fn capture_setup(random: &mut Random) -> Setup {
    let start = setup(random);
    let (tank, infantry) = (start.seats[0].units[0].0, start.seats[0].units[1].0);
    let place = |(unit, x, y)| (unit, Tile::new(x, y));
    let mut seats = start.seats;
    seats[1].units = [
        (infantry, 3, 3),
        (infantry, 16, 1),
        (infantry, 17, 4),
        (tank, 20, 5),
    ]
    .map(place)
    .into();
    seats.push(Seat {
        hq: Tile::new(18, 2),
        units: [(infantry, 21, 1)].map(place).into(),
    });
    Setup { seats, ..start }
}

fn setup(random: &mut Random) -> Setup {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    let [infantry, tank] =
        ["infantry", "tank"].map(|id| data.unit_id(id).expect("in the data files"));
    let own = [(tank, 2, 1), (infantry, 1, 3), (tank, 4, 5)];
    let near = [(infantry, 3, 3), (tank, 5, 3), (tank, 4, 2)];
    let far = [(tank, 16, 1), (infantry, 17, 3), (tank, 18, 5)];
    let place = |(unit, x, y)| (unit, Tile::new(x, y));
    Setup {
        board: Board::filled(24, 7, Terrain::Plains),
        seats: vec![
            Seat {
                hq: Tile::new(2, 4),
                units: own.map(place).into(),
            },
            Seat {
                hq: Tile::new(23, 3),
                units: near.into_iter().chain(far).map(place).collect(),
            },
        ],
        tick_limit: None,
        seed: random.seed(),
        data,
    }
}

/// A few random orders for some of a group's members, never ending the group.
fn act(
    table: &mut Table,
    random: &mut Random,
    player: PlayerId,
    chosen: impl Fn(&View, &Own) -> bool,
    allowed: impl Fn(Tile) -> bool,
    plan: Plan,
) -> Result<(), String> {
    let data = table.state.data().clone();
    let (_, group) = table.state.open_group().expect("a group is open");
    for _ in 0..1 + random.below(6) {
        let view = table.view(player);
        let mine: Vec<&Own> = view.own.iter().filter(|own| chosen(&view, own)).collect();
        let able: Vec<&Own> = ready(&view).filter(|own| chosen(&view, own)).collect();
        let turn = view.turn.as_ref().expect("the group stays open");
        let undoable: Vec<_> = turn
            .actions
            .iter()
            .filter(|standing| mine.iter().any(|own| own.actor == standing.actor))
            .filter(|standing| standing.blocked.is_none())
            .collect();
        let in_group = |order| Order::InGroup { group, order };
        let order: Order<Handle> = if random.percent(25)
            && let Some(standing) = random.pick(&undoable)
        {
            let action = standing.action;
            in_group(GroupOrder::Undo { action })
        } else if random.percent(8)
            && let Some(own) = random.pick(&mine)
        {
            Order::Rest {
                actor: own.actor,
                on: !own.rest,
            }
        } else if let Some(own) = random.pick(&able) {
            if plan == Plan::Capture
                && own.capturing.is_none()
                && capture(&data, &view, own).is_some()
                && random.percent(70)
            {
                let actor = own.actor;
                order_by(table, player, in_group(GroupOrder::Capture { actor }))?;
                continue;
            }
            let mut shots = attacks(&data, &view, own);
            // The observer must survive.
            let observer = view.others.iter().find(|other| other.tile == OBSERVER);
            shots.retain(|shot| match shot {
                GroupOrder::Attack { target, .. } => {
                    observer.is_none_or(|observer| observer.actor != *target)
                }
                _ => true,
            });
            let mut steps = moves(&data, &view, own);
            // Contact can end a move on any tile of its route.
            steps.retain(|(_, order)| match order {
                GroupOrder::Move { route, .. } => route.iter().all(|&tile| allowed(tile)),
                _ => false,
            });
            if plan == Plan::Far
                && random.percent(30)
                && let Some(shot) = random.pick(&shots)
            {
                in_group(shot.clone())
            } else if let Some((_, step)) = random.pick(&steps) {
                in_group(step.clone())
            } else {
                continue;
            }
        } else {
            continue;
        };
        order_by(table, player, order)?;
    }
    Ok(())
}

fn order_by(table: &mut Table, player: PlayerId, order: Order<Handle>) -> Result<(), String> {
    let command = Command {
        player,
        number: table.state.next_command(player),
        order,
    };
    let command = table.viewers[player.index()].resolve(&command);
    let command = MatchCommand::Player(command.expect("handles from this view"));
    table
        .apply(&command)
        .map(|_| ())
        .map_err(|reason: Reason| format!("{command:?} got {reason:?}"))
}

/// One match as the watched player saw it, and what really happened.
struct Sent {
    screen: String,
    /// From a session, on a second computer and on a shared device.
    learned: [Learned; 2],
    truth: String,
    captures: usize,
}

/// Plays until the watched player has had this many turns, and returns all they were sent.
fn sent(seed: u64, hidden: u64, turns: usize, plan: Plan) -> Result<Sent, String> {
    let mut random = Random::new(seed);
    let mut table = Table::new(match plan {
        Plan::Far => setup(&mut random),
        Plan::Capture => capture_setup(&mut random),
    });
    let mut near = Random::new(seed ^ 1);
    let mut far = Random::new(hidden);
    let around = |tile: Tile| tile.distance(OBSERVER) <= 3;
    let mut views = String::new();
    let mut turn = 0;
    while let Some((player, group)) = table.state.open_group() {
        let mut timer = false;
        if player == WATCHED {
            if turn == turns {
                break;
            }
            turn += 1;
            views.push_str(&format!("{:?}\n", table.view(WATCHED)));
            act(
                &mut table,
                &mut random,
                WATCHED,
                |_, _| true,
                around,
                Plan::Far,
            )?;
            views.push_str(&format!("{:?}\n", table.view(WATCHED)));
        } else {
            // Only the far units use the other source, so the near plan stays the same.
            let is_far = |_: &View, own: &Own| own.tile.x >= FAR && own.kind != Kind::Hq;
            let is_near = |_: &View, own: &Own| own.tile.x < FAR && own.tile != OBSERVER;
            if far.percent(80) {
                act(
                    &mut table,
                    &mut far,
                    player,
                    is_far,
                    |tile| tile.x >= FAR,
                    plan,
                )?;
            }
            // A far unit can hold a group open in which the near ones only rest or skip. The other
            // match has no such group, so the near plan must not go on in it.
            let near_member = table.state.members().any(|(id, member)| {
                let near =
                    matches!(id, ActorId::StartUnit(tile) if tile.x < FAR && tile != OBSERVER);
                near && member.opening == Opening::CanAct
            });
            if near_member && plan == Plan::Far {
                act(&mut table, &mut near, OTHER, is_near, around, plan)?;
            }
            timer = far.percent(20);
        }
        let end = Order::InGroup {
            group,
            order: GroupOrder::End,
        };
        let command = match timer {
            true => MatchCommand::GroupClosed { player, group },
            false => MatchCommand::Player(Command {
                player,
                number: table.state.next_command(player),
                order: end,
            }),
        };
        table
            .apply(&command)
            .map_err(|reason| format!("ending got {reason:?}"))?;
    }
    let truth = format!("{:?}", table.state.actors());
    let setup = table.state.setup().clone();
    let screen = table.logs.swap_remove(0) + &views;
    // The same through a session, for a second computer and for a shared device with saves.
    let learned = [
        screens::shown_to(WATCHED, &setup, &table.commands, false)?,
        screens::shown_to(WATCHED, &setup, &table.commands, true)?,
    ];
    Ok(Sent {
        screen,
        learned,
        truth,
        captures: table.logs.concat().matches("CaptureWarning").count(),
    })
}

/// Compares two matches with different hidden plans. Returns whether the true states differed, so
/// a caller can tell that something was really hidden.
pub fn compare(seed: u64, turns: usize) -> Result<bool, String> {
    let (first, second) = pair(seed, turns, Plan::Far)?;
    Ok(first.truth != second.truth)
}

/// The same with hidden captures. Returns how many more began in one match than in the other.
pub fn compare_captures(seed: u64, turns: usize) -> Result<usize, String> {
    let (first, second) = pair(seed, turns, Plan::Capture)?;
    Ok(first.captures.abs_diff(second.captures))
}

fn pair(seed: u64, turns: usize, plan: Plan) -> Result<(Sent, Sent), String> {
    let first = sent(seed, seed ^ 0xaaaa_0000, turns, plan)?;
    let second = sent(seed, seed ^ 0xbbbb_0000, turns, plan)?;
    same(&first.screen, &second.screen)?;
    for (one, other) in first.learned.iter().zip(&second.learned) {
        same(&one.log, &other.log)?;
        let mut both = 0;
        for (events, screen) in &one.screens {
            if let Some(twin) = other.screens.get(events) {
                same(screen, twin)?;
                both += 1;
            }
        }
        if both < one.screens.len() / 2 {
            return Err("too few screens to compare".into());
        }
    }
    Ok((first, second))
}

fn same(first: &str, second: &str) -> Result<(), String> {
    if first == second {
        return Ok(());
    }
    let mut lines = first.lines().zip(second.lines());
    let (left, right) = lines
        .find(|(left, right)| left != right)
        .unwrap_or(("one has more", ""));
    Err(format!("the watched player can tell:\n{left}\n{right}"))
}
