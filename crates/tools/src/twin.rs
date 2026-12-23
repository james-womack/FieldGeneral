//! Random hidden twins (13.47). Two matches differ only in what far units do that one player never
//! sees. Everything sent to that player must stay the same.
//!
//! The watched player and the enemy units near them play the same random plan in both matches. The
//! enemy keeps one observer in place that always sees the watched units. Without it, a far unit due
//! first could pull a near one into its group, ahead of a watched unit nobody saw (B9).

use std::collections::BTreeSet;

use rules::{
    actor::Opening,
    board::{Board, Layer, Tile},
    command::{ActorId, Command, GroupOrder, Handle, Job, Order, PlayerId, Reason},
    data::{BUILT_IN, Building, Data, Terrain},
};
use sim::{MatchCommand, Seat, Setup};
use view::{
    Own, View,
    orders::{attacks, bombards, can_scan, capture, depth, moves, ready},
};

use crate::{
    choose::economy,
    land::{setup as setup_of, start_of, twin_map},
    matches::Table,
    random::Random,
    screens::{self, Learned},
};

const WATCHED: PlayerId = PlayerId(0);
const OTHER: PlayerId = PlayerId(1);
const OBSERVER: Tile = Tile::new(3, 3);

/// First column of the sea, and the first one nobody on the shore can see.
const SHORE: u8 = 7;
const OFFING: u8 = 14;

/// What the hidden units do differently.
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    /// They move, rest and fight nobody, while units near the watched player follow their own plan.
    Far,
    /// They begin captures of a third player's HQ, take them back or abandon them. None is ever
    /// finished, since everyone is told of an elimination.
    Capture,
    /// They walk through woods within the watched player's sight, two tiles and more from every
    /// place it goes to. Only the trees hide them.
    Woods,
    /// They spend money, build, clear, claim, repair and scan far away.
    Economy,
    /// Submarines dive out of sight, then pass under water right before the watched player, and
    /// listen with sonar that finds nobody.
    Sea,
}

impl Plan {
    /// Hidden units stay from this column to the east, and which of the columns after it are woods.
    fn zone(self) -> (u8, u8) {
        match self {
            Self::Far | Self::Capture | Self::Economy => (14, 0),
            Self::Woods => (8, 5),
            Self::Sea => (SHORE, 0),
        }
    }

    fn hides(self, tile: Tile) -> bool {
        let (first, woods) = self.zone();
        tile.x >= first && (woods == 0 || tile.x < first + woods)
    }
}

/// The enemy keeps its observer in place. Its far Infantry can reach the third player's HQ.
fn capture_setup(random: &mut Random) -> Setup {
    let start = setup(random, Plan::Capture);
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
        buildings: Vec::new(),
        units: [(infantry, 21, 1)].map(place).into(),
    });
    // The map was made without these pieces. Without a road few captures would ever begin.
    let road = [
        (16, 1),
        (16, 2),
        (17, 2),
        (17, 3),
        (17, 4),
        (18, 1),
        (18, 3),
        (19, 2),
    ];
    let ground = start.board.tiles().map(|(tile, terrain)| {
        let mut units = seats.iter().flat_map(|seat| &seat.units);
        if seats.iter().any(|seat| seat.hq == tile) {
            Terrain::Plains
        } else if road.contains(&(tile.x, tile.y)) {
            Terrain::Road
        } else if matches!(terrain, Terrain::Mountain | Terrain::Water)
            && units.any(|(_, at)| *at == tile)
        {
            Terrain::Hill
        } else {
            terrain
        }
    });
    let board = Board::new(start.board.width(), ground.collect()).expect("the same size");
    Setup {
        board,
        seats,
        ..start
    }
}

/// The enemy has a whole economy behind its lines, and far more money than it needs.
fn economy_setup(random: &mut Random) -> Setup {
    let start = setup(random, Plan::Economy);
    let engineer = start.data.unit_id("engineer").expect("in the data files");
    let mut seats = start.seats;
    for (_, tile) in &mut seats[1].units {
        // The far Tank makes room for the buildings.
        if *tile == Tile::new(18, 5) {
            *tile = Tile::new(22, 10);
        }
    }
    let far = Tile::new(17, 3);
    for (unit, tile) in &mut seats[1].units {
        if *tile == far {
            *unit = engineer;
        }
    }
    seats[1].buildings = [
        (Building::Barracks, 18, 2),
        (Building::Factory, 20, 6),
        (Building::Radar, 21, 9),
        (Building::Refinery, 17, 8),
    ]
    .map(|(building, x, y)| (building, Tile::new(x, y)))
    .into();
    let neutral = vec![(Building::City, Tile::new(20, 3))];
    let wells = BTreeSet::from([Tile::new(18, 4), Tile::new(16, 6)]);
    let sites: BTreeSet<Tile> = seats[1]
        .buildings
        .iter()
        .chain(&neutral)
        .map(|it| it.1)
        .collect();
    let ground = start.board.tiles().map(|(tile, terrain)| {
        let near = |site: &Tile| site.distance(tile) <= 1;
        if wells.contains(&tile) || tile == Tile::new(22, 10) || sites.iter().any(near) {
            Terrain::Plains
        } else {
            terrain
        }
    });
    let board = Board::new(start.board.width(), ground.collect()).expect("the same size");
    Setup {
        board: board.with_wells(wells),
        seats,
        neutral,
        money: 5000,
        ..start
    }
}

/// Submarines take the place of the far army, on a sea that begins where the near units never go.
fn sea_setup(random: &mut Random) -> Setup {
    let start = setup(random, Plan::Sea);
    let submarine = start.data.unit_id("submarine").expect("in the data files");
    let mut seats = start.seats;
    for (unit, tile) in &mut seats[1].units {
        if tile.x >= OFFING {
            *unit = submarine;
        }
    }
    let ground = start.board.tiles().map(|(tile, terrain)| {
        let sea = (SHORE..21).contains(&tile.x);
        if sea { Terrain::Water } else { terrain }
    });
    let board = Board::new(start.board.width(), ground.collect()).expect("the same size");
    Setup {
        board,
        seats,
        ..start
    }
}

/// Something a submarine can do that nobody sees.
fn dive(random: &mut Random, data: &Data, view: &View, own: &Own) -> Option<GroupOrder<Handle>> {
    let actor = own.actor;
    if own.layer == Layer::Submerged && random.percent(75) {
        let mut steps = moves(data, view, own);
        steps.retain(|(tile, _)| (SHORE..21).contains(&tile.x));
        let nearest = steps.iter().min_by_key(|(tile, _)| tile.x);
        let step = match random.percent(50) {
            true => nearest,
            false => random.pick(&steps),
        };
        return step.map(|(_, order)| order.clone());
    }
    if random.percent(20) && can_scan(data, own) {
        return Some(GroupOrder::Scan { actor });
    }
    let hidden = own.tile.x >= OFFING;
    depth(data, view, own).filter(|_| hidden)
}

/// A random map from a file, with the armies in fixed places.
fn setup(random: &mut Random, plan: Plan) -> Setup {
    let data = Data::load(&BUILT_IN).expect("the built-in files are correct");
    // Artillery also fires into woods where someone may hide, and must learn nothing from it.
    let gun = match plan {
        Plan::Woods => "artillery",
        _ => "tank",
    };
    let own = vec![("tank", 2, 1), ("infantry", 1, 3), (gun, 4, 5)];
    let mut enemies = vec![("infantry", 3, 3), ("tank", 5, 3), ("tank", 4, 2)];
    enemies.extend(match plan {
        Plan::Woods => [("tank", 9, 1), ("infantry", 8, 3), ("infantry", 10, 5)],
        // One of them can give the other a ride.
        _ => [("humvee", 17, 2), ("infantry", 17, 3), ("tank", 18, 5)],
    });
    let map = twin_map(random, plan.zone(), &[((2, 4), own), ((23, 3), enemies)]);
    setup_of(start_of(&map, &data), data, 0, None, random.seed())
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
                && own.job.is_none()
                && let Some(building) = capture(&data, &view, own)
                && random.percent(70)
            {
                let (actor, job) = (own.actor, Job::Capture(building));
                order_by(table, player, in_group(GroupOrder::Work { actor, job }))?;
                continue;
            }
            if plan == Plan::Sea {
                if let Some(order) = dive(random, &data, &view, own) {
                    order_by(table, player, in_group(order))?;
                }
                continue;
            }
            if plan == Plan::Economy
                && random.percent(75)
                && let Some(order) = economy(random, &data, &view, own)
                // Whoever gets off nearer than that would count as one of the near units.
                && !matches!(order, GroupOrder::Unload { at, .. } if !allowed(at))
            {
                order_by(table, player, in_group(order))?;
                continue;
            }
            let mut shots = attacks(&data, &view, own);
            let mut blasts = bombards(&data, &view, own);
            blasts.retain(|order| match order {
                GroupOrder::Bombard { at, .. } => at.distance(OBSERVER) > 2,
                _ => false,
            });
            shots.extend(random.pick(&blasts).cloned());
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
            if matches!(plan, Plan::Far | Plan::Economy)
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
    /// How often a submerged submarine was within the sight of the shore when its turn came.
    passes: usize,
}

/// Plays until the watched player has had this many turns, and returns all they were sent.
fn sent(seed: u64, hidden: u64, turns: usize, plan: Plan) -> Result<Sent, String> {
    let mut random = Random::new(seed);
    let mut table = Table::new(match plan {
        Plan::Capture => capture_setup(&mut random),
        Plan::Economy => economy_setup(&mut random),
        Plan::Sea => sea_setup(&mut random),
        _ => setup(&mut random, plan),
    });
    let mut near = Random::new(seed ^ 1);
    let mut far = Random::new(hidden);
    let around = |tile: Tile| tile.distance(OBSERVER) <= 3;
    let mut views = String::new();
    let (mut turn, mut passes) = (0, 0);
    while let Some((player, group)) = table.state.open_group() {
        let mut timer = false;
        if player == WATCHED {
            if turn == turns {
                break;
            }
            turn += 1;
            let mut all = table.state.actors().iter();
            passes += usize::from(
                all.any(|(_, actor)| actor.layer == Layer::Submerged && actor.tile.x < SHORE + 2),
            );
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
            let first = plan.zone().0;
            let is_far = |_: &View, own: &Own| {
                own.tile.x >= first && (own.kind.is_unit() || plan == Plan::Economy)
            };
            let is_near = |_: &View, own: &Own| own.tile.x < first && own.tile != OBSERVER;
            if far.percent(80) {
                act(
                    &mut table,
                    &mut far,
                    player,
                    is_far,
                    |tile| plan.hides(tile),
                    plan,
                )?;
            }
            // A far unit can hold a group open in which the near ones only rest or skip. The other
            // match has no such group, so the near plan must not go on in it.
            let near_member = table.state.members().any(|(id, member)| {
                let near =
                    matches!(id, ActorId::StartUnit(tile) if tile.x < first && tile != OBSERVER);
                near && member.opening == Opening::CanAct
            });
            if near_member && plan != Plan::Capture {
                act(&mut table, &mut near, OTHER, is_near, around, Plan::Far)?;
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
        passes,
        captures: table.logs.concat().matches("CaptureWarning").count(),
    })
}

/// Compares two matches with different hidden plans. Returns whether the true states differed, so
/// a caller can tell that something was really hidden.
pub fn compare(seed: u64, turns: usize) -> Result<bool, String> {
    let (first, second) = pair(seed, turns, Plan::Far)?;
    Ok(first.truth != second.truth)
}

/// The same with enemies hidden only by trees.
pub fn compare_woods(seed: u64, turns: usize) -> Result<bool, String> {
    let (first, second) = pair(seed, turns, Plan::Woods)?;
    Ok(first.truth != second.truth)
}

/// The same with a hidden economy. Returns whether the enemy's units and buildings differed.
pub fn compare_economy(seed: u64, turns: usize) -> Result<bool, String> {
    let (first, second) = pair(seed, turns, Plan::Economy)?;
    Ok(first.truth != second.truth)
}

/// The same with submarines under water. Returns how often one was right before the shore.
pub fn compare_sea(seed: u64, turns: usize) -> Result<usize, String> {
    let (first, second) = pair(seed, turns, Plan::Sea)?;
    if first.truth == second.truth {
        return Ok(0);
    }
    Ok(first.passes + second.passes)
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
