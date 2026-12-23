//! Tick order, groups, skips, delays and results.
mod game;

use game::*;
use rules::actor::{Defeat, Opening, Outcome};
use rules::board::Board;
use rules::command::{Command, GroupNumber, GroupOrder, Order, Reason};
use rules::data::Terrain;
use sim::{EventKind, MatchCommand, Setup, StartError, State};

/// Player 0 on the left, player 1 far out of sight on the right.
const APART: &[&str] = &["h.i.t.............I...H"];

#[test]
fn equal_tick_and_speed_follow_the_seeded_priority() {
    let (a, b) = (unit(2, 0), unit(18, 0));
    for order in [[a, b], [b, a]] {
        let mut game = Game::ordered(&["h.i...............I...H"], &order);
        let first = game.turn();
        game.end();
        let turns = [first, game.turn()];
        assert_eq!(turns, if order[0] == a { [A, B] } else { [B, A] });
        assert_eq!(game.state.tick(), 12, "both act on the same tick");
    }
}

#[test]
fn another_actor_never_reorders_the_others() {
    // The same seeds with one more hidden Tank. The left side's own timeline stays the same.
    for number in 0..50 {
        let timeline = |rows: &[&str]| {
            let mut seed = [0; 32];
            seed[0] = number;
            let mut game = Game::new(Setup {
                seed,
                ..setup(rows)
            });
            game.until(A);
            let mut events = game.events.into_iter();
            events.find_map(|event| match event.kind {
                EventKind::Forecast {
                    player: A, entries, ..
                } => Some(entries),
                _ => None,
            })
        };
        assert_eq!(
            timeline(&["h.i.t.............I...H"]),
            timeline(&["h.i.t.............I.T.H"])
        );
    }
}

#[test]
fn b9_units_and_buildings_share_a_group_past_a_hidden_enemy() {
    // The enemy falls between the two members but nobody on the left sees it.
    let order = [unit(2, 0), unit(18, 0), unit(4, 0)];
    let mut game = Game::ordered(APART, &order);
    assert_eq!(game.turn(), A);
    assert_eq!(game.members(), [unit(2, 0), unit(4, 0), hq(0, 0)]);
    // It waits until the group ends, then acts on the same tick.
    game.end();
    assert_eq!((game.turn(), game.state.tick()), (B, 12));
    assert!(game.members().contains(&unit(18, 0)));
}

#[test]
fn b9_a_visible_enemy_in_between_splits_the_group() {
    let order = [unit(5, 0), unit(7, 0), unit(3, 0)];
    let mut game = Game::ordered(&["h..i.i.I...........H"], &order);
    assert!(game.members().contains(&unit(5, 0)));
    assert!(!game.members().contains(&unit(3, 0)));
    game.end();
    assert!(game.members().contains(&unit(7, 0)));
    game.end();
    assert_eq!(game.turn(), A);
    assert!(game.members().contains(&unit(3, 0)));
    assert_eq!(game.state.tick(), 12);
}

#[test]
fn a_hidden_enemy_ahead_of_the_group_keeps_its_priority() {
    let order = [unit(18, 0), unit(2, 0), unit(4, 0)];
    let mut game = Game::ordered(APART, &order);
    assert_eq!(game.turn(), B);
    game.end();
    assert_eq!(game.members(), [unit(2, 0), unit(4, 0), hq(0, 0)]);
}

/// The exception in the tick order, decided at stage 1.
#[test]
fn b9_a_hidden_first_member_can_bring_a_visible_one_forward() {
    let (far, unseen, near) = (unit(19, 0), unit(2, 0), unit(10, 0));
    let rows = &["h.t.....i.I........T...H"];
    let first = |order: &[_]| Game::ordered(rows, order).members();
    // Player 1 does not see the Tank in between, so it cannot split the group.
    assert_eq!(first(&[far, unseen, near, unit(8, 0)]), [near, far]);
    // With the far Tank last, the unseen Tank keeps its place ahead of the Infantry.
    assert_eq!(first(&[unseen, near, unit(8, 0), far]), [unseen]);
}

#[test]
fn revealing_an_enemy_mid_group_neither_splits_nor_restarts_it() {
    let order = [unit(4, 0), unit(8, 0), unit(2, 0)];
    let mut game = Game::ordered(&["h.i.t...I..........H"], &order);
    let before = game.state.open_group();
    game.slide(unit(4, 0), 5);
    assert!(game.state.known(A)[&unit(8, 0)].visible);
    assert_eq!(game.state.open_group(), before);
    game.slide(unit(2, 0), 3);
    game.end();
    assert_eq!(game.turn(), B);
}

#[test]
fn a_boxed_in_unit_skips_once_and_saves_all_ap() {
    // Three friends fill every tile the first Infantry can reach. HQs are on another row.
    let rows = &["iiti.............I", "ddddh............H"];
    let boxed = unit(0, 0);
    // Close the row below with friends as well.
    let mut start = setup(rows);
    let infantry = start.data.unit_id("infantry").unwrap();
    for x in 0..3 {
        start.seats[0].units.push((infantry, tile(x, 1)));
    }
    let mut game = Game::new(start);
    game.until(A);
    assert_eq!(game.opening(boxed), Opening::Skipped);
    // An ally moves away. A skipped actor still waits for its next activation.
    game.slide(unit(3, 0), 5);
    let step = [tile(1, 0), tile(2, 0), tile(3, 0)];
    assert_eq!(game.try_move(boxed, &step), Err(Reason::CannotAct));
    game.end();
    assert_eq!(game.due(boxed), 12 + 6, "half the delay for 2 of 2 AP");
    game.until(A);
    assert_eq!(game.opening(boxed), Opening::CanAct);
}

#[test]
fn an_hq_skips_again_and_again() {
    let mut game = Game::new(setup(APART));
    while game.state.tick() < 60 {
        game.end();
    }
    let mut ticks: Vec<u32> = game
        .groups()
        .iter()
        .filter(|group| group.3.contains(&hq(22, 0)))
        .map(|group| group.0)
        .collect();
    ticks.truncate(5);
    assert_eq!(
        ticks,
        [12, 20, 28, 36, 44],
        "7.3: 8 ticks after saving both AP"
    );
}

#[test]
fn saved_ap_shortens_the_delay() {
    for (moves, delay) in [(0, 6), (1, 9), (2, 12)] {
        let mut game = Game::new(setup(APART));
        game.until(A);
        for step in 0..moves {
            game.slide(unit(2, 0), 1 - step);
        }
        game.end();
        assert_eq!(game.due(unit(2, 0)), 12 + delay, "{moves} moves");
        assert_eq!(game.due(unit(4, 0)), 12 + 6, "each unit counts its own AP");
    }
}

#[test]
fn moves_share_one_allowance_and_an_attack_ends_the_activation() {
    let mut game = Game::ordered(&["h.t.....I..........H"], &[unit(2, 0), unit(8, 0)]);
    let tank = unit(2, 0);
    game.slide(tank, 6);
    let far = [tile(5, 0), tile(4, 0)];
    let error = game.try_move(tank, &far).unwrap_err();
    assert_eq!(error, Reason::Route(rules::route::RouteError::TooFar));
    game.try_attack(tank, unit(8, 0)).unwrap();
    assert_eq!(game.try_move(tank, &far[..1]), Err(Reason::Finished));
    // Cannon 60 at 50% against foot.
    assert_eq!(game.state.actor(unit(8, 0)).unwrap().health, 70);
}

#[test]
fn a_destroyed_actor_leaves_the_order_and_the_result_waits_for_the_end() {
    // Four shots of 30 destroy the Infantry before its own turn on the same tick.
    let mut start = setup(&["h..t.t", "...I..", "...t.t", "......", ".....H"]);
    let tanks = [unit(3, 0), unit(5, 0), unit(3, 2), unit(5, 2)];
    let target = unit(3, 1);
    let mut order = tanks.to_vec();
    order.push(target);
    start.seed = seed_for(&start, &order);
    let mut game = Game::new(start);
    game.try_attack(tanks[0], target).unwrap();
    game.try_attack(tanks[2], target).unwrap();
    game.try_move(tanks[1], &[tile(5, 1)]).unwrap();
    game.try_attack(tanks[1], target).unwrap();
    game.slide(tanks[3], 4);
    game.try_attack(tanks[3], target).unwrap();
    assert_eq!(game.state.actor(target).map(|actor| actor.health), None);
    assert_eq!(game.state.outcome(), None, "victory never comes mid-group");
    game.end();
    assert_eq!(
        game.state.outcome(),
        Some(Outcome::Won {
            winner: A,
            by: Defeat::NoUnits
        })
    );
    assert!(game.state.is_eliminated(B));
    assert_eq!(game.try_end_after(), Err(Reason::MatchOver));
}

impl Game {
    fn try_end_after(&mut self) -> Result<Vec<sim::Event>, Reason> {
        let order = Order::InGroup {
            group: GroupNumber(1),
            order: GroupOrder::End,
        };
        self.send(&self.command(A, order))
    }
}

#[test]
fn the_timer_closes_a_group_exactly_like_end() {
    let mut ended = Game::new(setup(APART));
    let mut timed = Game::new(setup(APART));
    for game in [&mut ended, &mut timed] {
        game.until(A);
        game.slide(unit(4, 0), 6);
    }
    let (player, group) = timed.state.open_group().unwrap();
    ended.end();
    timed
        .send(&MatchCommand::GroupClosed { player, group })
        .unwrap();
    for id in [unit(2, 0), unit(4, 0), hq(0, 0)] {
        assert_eq!(ended.due(id), timed.due(id));
        assert_eq!(ended.at(id), timed.at(id));
    }
    // A second message for the same group does nothing.
    let again = timed.send(&MatchCommand::GroupClosed { player, group });
    assert!(matches!(again, Err(Reason::NotYourTurn | Reason::OldGroup)));
}

#[test]
fn late_repeated_and_foreign_commands_are_refused() {
    let mut game = Game::new(setup(APART));
    game.until(A);
    let (_, group) = game.state.open_group().unwrap();
    let route = vec![tile(1, 0)];
    let order = Order::InGroup {
        group,
        order: GroupOrder::Move {
            actor: unit(2, 0),
            route,
        },
    };
    let command = game.command(A, order.clone());
    game.send(&command).unwrap();
    assert_eq!(game.send(&command), Err(Reason::WrongNumber));
    let foreign = game.command(B, order.clone());
    assert_eq!(game.send(&foreign), Err(Reason::NotYourTurn));
    let theirs = GroupOrder::Move {
        actor: unit(18, 0),
        route: vec![tile(17, 0)],
    };
    assert_eq!(game.try_order(theirs), Err(Reason::NotYours));
    let nobody = MatchCommand::Player(Command {
        player: rules::command::PlayerId(9),
        number: 0,
        order: order.clone(),
    });
    assert_eq!(game.send(&nobody), Err(Reason::NotPlaying));
    game.end();
    game.until(A);
    let late = game.command(A, order);
    assert_eq!(game.send(&late), Err(Reason::OldGroup));
}

#[test]
fn the_tick_limit_includes_its_own_tick() {
    // Everything acts on tick 12. With both units saving all AP the next tick is 18.
    for (limit, turns) in [(11, 0), (12, 2), (17, 2), (18, 4)] {
        let mut game = Game::new(Setup {
            tick_limit: Some(limit),
            ..setup(&["h.i...............I...H"])
        });
        let mut played = 0;
        while game.state.outcome().is_none() {
            game.end();
            played += 1;
        }
        assert_eq!(game.state.outcome(), Some(Outcome::TickLimit));
        assert_eq!(played, turns, "limit {limit}");
        assert!(game.state.tick() <= limit);
    }
}

#[test]
fn a_third_player_plays_on_after_an_elimination() {
    let mut start = setup(&["h..t.t", "...I..", "...t.t", "H.....", "......"]);
    let tanks = [unit(3, 0), unit(5, 0), unit(3, 2), unit(5, 2)];
    let infantry = start.data.unit_id("infantry").unwrap();
    start.seats.push(sim::Seat {
        hq: tile(5, 4),
        buildings: vec![],
        units: vec![(infantry, tile(4, 4))],
    });
    let mut order = tanks.to_vec();
    order.extend([unit(3, 1), unit(4, 4)]);
    start.seed = seed_for(&start, &order);
    let mut game = Game::new(start);
    let target = unit(3, 1);
    game.try_attack(tanks[0], target).unwrap();
    game.try_attack(tanks[2], target).unwrap();
    game.try_move(tanks[1], &[tile(5, 1)]).unwrap();
    game.try_attack(tanks[1], target).unwrap();
    game.slide(tanks[3], 4);
    game.try_attack(tanks[3], target).unwrap();
    game.end();
    assert!(game.state.is_eliminated(B));
    assert_eq!(game.state.outcome(), None);
    let base = game.state.actor(hq(0, 3)).unwrap();
    assert_eq!((base.owner, base.due), (None, None));
    for _ in 0..20 {
        assert_ne!(game.turn(), B);
        game.end();
    }
}

#[test]
fn opponents_get_a_forecast_only_for_an_activation_they_see() {
    // The left side sees the Infantry but not the Tank.
    let rows = &["h.t..I..........T..H"];
    let game = Game::ordered(rows, &[unit(5, 0), unit(2, 0)]);
    let forecasts = |game: &Game, player| {
        let events = game.events.iter();
        let all = events.filter(
            |event| matches!(event.kind, EventKind::Forecast { player: to, .. } if to == player),
        );
        all.count()
    };
    assert_eq!(game.turn(), B);
    assert_eq!(forecasts(&game, A), 1);

    let mut game = Game::ordered(&["h.t.............T..H"], &[unit(16, 0), unit(2, 0)]);
    assert_eq!(game.turn(), B);
    assert_eq!(forecasts(&game, A), 0);
    game.end();
    assert_eq!(forecasts(&game, A), 1);
}

#[test]
fn starts_that_need_later_stages_are_refused() {
    let refuse = |change: &dyn Fn(&mut Setup)| {
        let mut start = setup(APART);
        change(&mut start);
        State::start(start).unwrap_err()
    };
    let sniper = setup(APART).data.unit_id("sniper").unwrap();
    assert_eq!(
        refuse(&|start| start.seats[0].units[0].0 = sniper),
        StartError::UnitNotReady(sniper)
    );
    assert_eq!(
        refuse(&|start| start.seats[0].units[0].1 = tile(4, 0)),
        StartError::UnitPlace(tile(4, 0))
    );
    assert_eq!(
        refuse(&|start| start.seats[0].units[0].1 = tile(22, 0)),
        StartError::UnitPlace(tile(22, 0))
    );
    assert_eq!(
        refuse(&|start| start.seats[1].hq = tile(0, 0)),
        StartError::BuildingPlace(tile(0, 0))
    );
    assert_eq!(
        refuse(&|start| start.seats[1].units.clear()),
        StartError::NoUnits(B)
    );
    assert_eq!(
        refuse(&|start| start.seats.truncate(1)),
        StartError::SeatCount(1)
    );
    // An HQ needs Plains or Road, and only foot units climb mountains.
    for (ground, wrong) in [
        (Terrain::Forest, StartError::BuildingPlace(tile(0, 0))),
        (Terrain::Mountain, StartError::BuildingPlace(tile(0, 0))),
    ] {
        assert_eq!(
            refuse(&|start| start.board = Board::filled(23, 1, ground)),
            wrong
        );
    }
}
