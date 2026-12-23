//! Money, supply, claims, construction, production, repair and scans (docs/rules/economy.md,
//! buildings.md, production.md, deployment.md, supply.md and lines.md).
mod game;

use game::*;
use rules::{
    actor::{Defeat, Kind, Outcome},
    board::Direction,
    command::{ActorId, GroupOrder, Job, Order, OrderNumber, Reason},
    data::{Building, Terrain},
};
use sim::{Event, EventKind, Progress, Setup, State};

impl Game {
    #[track_caller]
    fn money(&self, player: rules::command::PlayerId) -> u32 {
        assert!(self.state.ledger(player).adds_up());
        self.state.ledger(player).money
    }

    fn work(&mut self, actor: ActorId, job: Job<ActorId>) -> Result<Vec<Event>, Reason> {
        self.try_order(GroupOrder::Work { actor, job })
    }

    fn produce(&mut self, actor: ActorId, unit: &str) -> Result<Vec<Event>, Reason> {
        self.produce_to(actor, unit, None)
    }

    fn produce_to(
        &mut self,
        actor: ActorId,
        unit: &str,
        exit: Option<Direction>,
    ) -> Result<Vec<Event>, Reason> {
        let unit = self.state.data().unit_id(unit).unwrap();
        self.try_order(GroupOrder::Produce { actor, unit, exit })
    }

    fn cancel(&mut self, producer: ActorId, order: u32) -> Result<Vec<Event>, Reason> {
        let order = OrderNumber(order);
        self.try_order(GroupOrder::Cancel { producer, order })
    }

    /// Ends groups until this actor can act.
    #[track_caller]
    fn wait_for(&mut self, actor: ActorId) {
        self.until_that(|game| game.members().contains(&actor));
    }

    #[track_caller]
    fn until_that(&mut self, done: impl Fn(&Self) -> bool) {
        for _ in 0..200 {
            if done(self) {
                return;
            }
            self.end();
        }
        panic!("it never happens");
    }

    fn unit_kinds(&self, player: rules::command::PlayerId) -> usize {
        let actors = self.state.actors().values();
        actors
            .filter(|it| it.owner == Some(player) && it.kind.is_unit())
            .count()
    }
}

fn building(x: u8, y: u8) -> ActorId {
    hq(x, y)
}

fn trained(x: u8, y: u8, number: u32) -> ActorId {
    ActorId::Trained {
        at: tile(x, y),
        number: OrderNumber(number),
    }
}

fn start(rows: &[&str], money: u32, first: &[ActorId]) -> Game {
    Game::first(rich(rows, money), first)
}

fn none(setup: Setup) -> Setup {
    let mut setup = setup;
    setup.data.buildings[Building::Hq as usize].income = 0;
    setup
}

#[test]
fn hqs_and_refineries_pay_when_they_activate_and_others_never() {
    let mut game = start(&["hrc.i..............IH"], 0, &[unit(4, 0)]);
    assert_eq!(
        game.money(A),
        250,
        "150 from the HQ and 100 from the Refinery"
    );
    // Saved AP brings the next payment after 8 ticks.
    game.until_that(|game| game.state.tick() > 20);
    assert_eq!(game.money(A), 500);
    let paid = game.events.iter().find_map(|event| match &event.kind {
        EventKind::Opened { player, paid, .. } if *player == A => Some(paid.clone()),
        _ => None,
    });
    assert_eq!(paid.unwrap().len(), 2);
}

#[test]
fn an_oil_well_pays_its_holder_from_the_next_activation_until_it_leaves() {
    let mut game = Game::ordered(&["h...io.............IH"], &[unit(4, 0)]);
    let holder = unit(4, 0);
    game.slide(holder, 5);
    game.try_order(GroupOrder::Claim { actor: holder }).unwrap();
    assert!(!game.state.actor(holder).unwrap().claims, "not before End");
    game.end();
    assert!(game.state.actor(holder).unwrap().claims);
    assert_eq!(game.money(A), 0);
    game.wait_for(holder);
    assert_eq!(game.money(A), 50);
    let again = game.try_order(GroupOrder::Claim { actor: holder });
    assert_eq!(again, Err(Reason::NothingToClaim));
    // Undo of a departure restores the claim, a real departure ends it at once.
    game.slide(holder, 6);
    assert!(!game.state.actor(holder).unwrap().claims);
    game.try_undo(1).unwrap();
    assert!(game.state.actor(holder).unwrap().claims);
    game.slide(holder, 6);
    game.slide(holder, 5);
    game.end();
    assert!(
        !game.state.actor(holder).unwrap().claims,
        "it must claim again"
    );
}

#[test]
fn a_claim_can_be_undone_until_the_group_ends() {
    let mut game = Game::ordered(&["h...io.............IH"], &[unit(4, 0)]);
    game.slide(unit(4, 0), 5);
    let order = GroupOrder::Claim { actor: unit(4, 0) };
    game.try_order(order).unwrap();
    game.try_undo(2).unwrap();
    game.end();
    assert!(!game.state.actor(unit(4, 0)).unwrap().claims);
}

#[test]
fn an_order_takes_money_supply_and_ap_and_the_unit_comes_out_later() {
    let rows = &["hb.................IH"];
    let mut game = start(rows, 800, &[building(1, 0), hq(0, 0)]);
    let barracks = building(1, 0);
    let price = game.state.data().unit("infantry").unwrap().price;
    let ticks = game.state.data().unit("infantry").unwrap().build_ticks;
    let before = game.money(A);
    game.produce(barracks, "infantry").unwrap();
    game.produce(barracks, "infantry").unwrap();
    assert_eq!(game.money(A), before - 2 * price);
    assert_eq!(game.produce(barracks, "infantry"), Err(Reason::Finished));
    assert_eq!(game.state.supply_used(A), (0, 2));
    let slots = &game.state.actor(barracks).unwrap().slots;
    assert_eq!(slots[0].progress, Progress::Working(12 + ticks));
    assert_eq!(slots[1].progress, Progress::Waiting);
    game.until_that(|game| game.unit_kinds(A) == 1);
    let first = trained(1, 0, 1);
    // West is the HQ of the same player, but east comes first.
    assert_eq!(game.at(first), tile(2, 0));
    game.until_that(|game| game.unit_kinds(A) == 2);
    assert_eq!(
        game.at(trained(1, 0, 2)),
        tile(0, 0),
        "own buildings are free too"
    );
    assert_eq!(game.state.supply_used(A), (2, 0));
}

#[test]
fn a_new_unit_waits_its_full_first_delay() {
    let mut game = start(&["hb.................IH"], 800, &[building(1, 0)]);
    game.produce(building(1, 0), "infantry").unwrap();
    let ticks = game.state.data().unit("infantry").unwrap().build_ticks;
    game.until_that(|game| game.unit_kinds(A) == 1);
    assert_eq!(game.due(trained(1, 0, 1)), 12 + ticks + 12);
}

#[test]
fn hqs_train_only_engineers_at_half_speed() {
    let mut game = start(&["h.i................IH"], 800, &[hq(0, 0)]);
    assert_eq!(
        game.produce(hq(0, 0), "infantry"),
        Err(Reason::WrongProducer)
    );
    game.produce(hq(0, 0), "engineer").unwrap();
    let ticks = game.state.data().unit("engineer").unwrap().build_ticks;
    let slots = &game.state.actor(hq(0, 0)).unwrap().slots;
    assert_eq!(slots[0].progress, Progress::Working(12 + 2 * ticks));
}

#[test]
fn the_preferred_exit_is_used_if_it_is_free() {
    let rows = &[
        "...................IH",
        "hb...................",
        ".....................",
    ];
    for (exit, end) in [
        (None, tile(1, 0)),
        (Some(Direction::South), tile(1, 2)),
        (Some(Direction::East), tile(2, 1)),
    ] {
        let mut game = start(rows, 800, &[building(1, 1)]);
        game.produce_to(building(1, 1), "infantry", exit).unwrap();
        game.until_that(|game| game.unit_kinds(A) == 1);
        assert_eq!(game.at(trained(1, 1, 1)), end);
    }
    let mut game = start(&["hb.................IH"], 800, &[building(1, 0)]);
    let outside = game.produce_to(building(1, 0), "infantry", Some(Direction::North));
    assert_eq!(outside, Err(Reason::NoExit));
}

#[test]
fn a_blocked_unit_comes_out_on_the_tick_after_the_way_is_free() {
    // The HQ side is the only other exit, and it is taken as well.
    let rows = &["bi.h...............IH"];
    let mut game = start(rows, 800, &[building(0, 0), unit(1, 0)]);
    game.produce(building(0, 0), "infantry").unwrap();
    let slot = |game: &Game| {
        game.state
            .actor(building(0, 0))
            .unwrap()
            .slots
            .first()
            .copied()
    };
    game.until_that(|game| matches!(slot(game).unwrap().progress, Progress::Finished(_)));
    game.wait_for(unit(1, 0));
    game.slide(unit(1, 0), 2);
    let tick = game.state.tick();
    game.end();
    game.until_that(|game| game.unit_kinds(A) == 2);
    let new = trained(0, 0, 1);
    assert_eq!((game.at(new), game.due(new)), (tile(1, 0), tick + 1 + 12));
}

#[test]
fn a_cancellation_pays_everything_back_and_moves_the_next_order_up() {
    let mut game = start(&["hb.................IH"], 800, &[building(1, 0)]);
    let before = game.money(A);
    game.produce(building(1, 0), "infantry").unwrap();
    game.produce(building(1, 0), "engineer").unwrap();
    game.cancel(building(1, 0), 1).unwrap();
    let engineer = game.state.data().unit("engineer").unwrap().clone();
    assert_eq!(game.money(A), before - engineer.price);
    let slots = &game.state.actor(building(1, 0)).unwrap().slots;
    assert_eq!(slots.len(), 1);
    assert_eq!(
        slots[0].progress,
        Progress::Working(12 + engineer.build_ticks)
    );
    assert_eq!(game.cancel(building(1, 0), 1), Err(Reason::NoSuchOrder));
    game.cancel(building(1, 0), 2).unwrap();
    assert_eq!(game.money(A), before);
}

#[test]
fn supply_limits_orders_and_cities_raise_it() {
    let game = start(&["hbc................IH"], 0, &[]);
    assert_eq!(
        (game.state.supply_limit(A), game.state.supply_limit(B)),
        (36, 24)
    );
    let mut start = rich(&["hb.................IH"], 5000);
    start.data.match_values.base_supply = 1;
    let mut game = Game::first(start, &[building(1, 0)]);
    game.produce(building(1, 0), "infantry").unwrap();
    let more = game.produce(building(1, 0), "infantry");
    assert_eq!(more, Err(Reason::NotEnoughSupply));
}

#[test]
fn an_upgrade_costs_money_and_the_whole_activation() {
    let mut game = start(&["hb.................IH"], 800, &[building(1, 0)]);
    let before = game.money(A);
    let actor = building(1, 0);
    game.try_order(GroupOrder::Upgrade { actor }).unwrap();
    assert_eq!(game.money(A), before - 400);
    assert!(game.state.actor(actor).unwrap().advanced);
    assert_eq!(game.produce(actor, "infantry"), Err(Reason::Finished));
    let hq = GroupOrder::Upgrade { actor: hq(0, 0) };
    game.wait_for(building(0, 0));
    assert_eq!(game.try_order(hq), Err(Reason::CannotUpgrade));
}

#[test]
fn an_engineer_builds_over_two_activations() {
    let mut game = start(&["h.e................IH"], 800, &[unit(2, 0)]);
    let engineer = unit(2, 0);
    let before = game.money(A);
    let job = Job::Build(Building::Barracks);
    game.work(engineer, job).unwrap();
    assert_eq!(game.money(A), before - 200, "reserved at once");
    game.try_undo(1).unwrap();
    assert_eq!(game.money(A), before);
    game.work(engineer, job).unwrap();
    game.end();
    game.wait_for(engineer);
    let money = game.money(A);
    game.work(engineer, job).unwrap();
    assert_eq!(game.money(A), money, "paid only once");
    game.end();
    let built = ActorId::Built {
        at: tile(2, 0),
        number: OrderNumber(1),
    };
    let barracks = game.state.actor(built).unwrap();
    assert_eq!(barracks.kind, Kind::Building(Building::Barracks));
    assert_eq!((barracks.owner, barracks.health), (Some(A), 200));
}

#[test]
fn abandoned_construction_gives_half_back() {
    let mut game = start(&["h.e................IH"], 800, &[unit(2, 0)]);
    let engineer = unit(2, 0);
    game.work(engineer, Job::Build(Building::Factory)).unwrap();
    game.end();
    game.wait_for(engineer);
    let before = game.money(A);
    game.slide(engineer, 3);
    assert_eq!(game.money(A), before, "it may still be undone");
    game.end();
    assert!(game.state.actor(engineer).unwrap().job.is_none());
    let events = game.events.iter();
    let mut lost =
        events.filter(|event| matches!(event.kind, EventKind::WorkLost { refund: 200, .. }));
    assert!(lost.next().is_some());
}

#[test]
fn buildings_need_free_plains_or_road_without_oil() {
    let mut game = start(&["hdeo...............IH"], 800, &[unit(2, 0)]);
    let engineer = unit(2, 0);
    let job = Job::Build(Building::City);
    game.slide(engineer, 1);
    assert_eq!(game.work(engineer, job), Err(Reason::CannotBuildHere));
    game.try_undo(1).unwrap();
    game.slide(engineer, 3);
    assert_eq!(game.work(engineer, job), Err(Reason::CannotBuildHere));
    let hq = game.work(engineer, Job::Build(Building::Hq));
    assert_eq!(hq, Err(Reason::CannotBuildHere));
}

#[test]
fn clearing_turns_forest_into_plains_for_whoever_sees_it() {
    let engineer = unit(2, 0);
    let setup = Setup {
        money: 0,
        ..setup_on(&["h.e................IH"], &["..f.................."])
    };
    let mut game = Game::first(setup, &[engineer]);
    game.work(engineer, Job::Clear).unwrap();
    game.end();
    game.wait_for(engineer);
    game.work(engineer, Job::Clear).unwrap();
    game.end();
    let land = |board: &rules::board::Board| board.terrain(tile(2, 0));
    assert_eq!(land(game.state.board()), Some(Terrain::Plains));
    assert_eq!(land(game.state.known_board(A)), Some(Terrain::Plains));
    assert_eq!(
        land(game.state.known_board(B)),
        Some(Terrain::Forest),
        "unseen"
    );
}

#[test]
fn demolition_pays_orders_back_but_not_the_building() {
    let rows = &["hbe................IH"];
    let mut game = start(rows, 800, &[building(1, 0), unit(2, 0)]);
    let engineer = unit(2, 0);
    let job = Job::Demolish(building(1, 0));
    game.produce(building(1, 0), "infantry").unwrap();
    game.slide(engineer, 1);
    game.work(engineer, job).unwrap();
    game.end();
    game.wait_for(engineer);
    game.work(engineer, job).unwrap();
    game.end();
    assert!(game.state.actor(building(1, 0)).is_none());
    let hq = Job::Demolish(hq(0, 0));
    game.wait_for(engineer);
    game.slide(engineer, 0);
    assert_eq!(game.work(engineer, hq), Err(Reason::NothingToDemolish));
}

#[test]
fn buildings_take_damage_and_neutral_ones_and_hqs_do_not() {
    let rows = &["h.t..C.%...........IH"];
    let mut game = Game::ordered(rows, &[unit(2, 0)]);
    let tank = unit(2, 0);
    let neutral = game.try_attack(tank, building(7, 0));
    assert_eq!(neutral, Err(Reason::NotInSight));
    game.slide(tank, 4);
    let neutral = game.try_attack(tank, building(7, 0));
    assert_eq!(neutral, Err(Reason::Indestructible));
    let events = game.try_attack(tank, building(5, 0)).unwrap();
    let left = events.iter().find_map(|event| match &event.kind {
        EventKind::Attacked(shot) => Some(shot.health_left),
        _ => None,
    });
    assert_eq!(left, Some(game.state.actor(building(5, 0)).unwrap().health));
    assert!(left.unwrap() < 200);
}

#[test]
fn a_destroyed_producer_pays_its_orders_back() {
    let rows = &["h.t.B..............IH"];
    let mut start = rich(rows, 800);
    start.data.match_values.building_health = 10;
    let mut game = Game::first(start, &[building(4, 0), unit(2, 0)]);
    game.until(B);
    let before = game.money(B);
    game.produce(building(4, 0), "infantry").unwrap();
    game.end();
    game.wait_for(unit(2, 0));
    game.try_attack(unit(2, 0), building(4, 0)).unwrap();
    assert!(game.state.actor(building(4, 0)).is_none());
    assert!(game.money(B) >= before);
}

#[test]
fn factories_and_engineers_repair_their_own_kinds() {
    let rows = &["hyt.T..............IH", "..e.................."];
    let (tank, engineer, factory) = (unit(2, 0), unit(2, 1), building(1, 0));
    let mut game = Game::ordered(rows, &[unit(4, 0), tank, engineer, factory]);
    assert_eq!(game.turn(), B);
    game.try_attack(unit(4, 0), tank).unwrap();
    game.end();
    let repair = |actor, target| GroupOrder::Repair { actor, target };
    let hurt = game.state.actor(tank).unwrap().health;
    game.try_order(repair(engineer, tank)).unwrap();
    assert_eq!(game.state.actor(tank).unwrap().health, hurt + 30);
    let undo = game.try_undo(1);
    assert!(undo.is_err(), "repairs of units are final");
    let wrong = game.try_order(repair(factory, engineer));
    assert_eq!(wrong, Err(Reason::CannotRepair));
}

#[test]
fn occupation_freezes_orders_and_capture_pays_them_back() {
    let rows = &["h...iB.............IH"];
    let mut game = start(rows, 800, &[building(5, 0), unit(4, 0)]);
    let barracks = building(5, 0);
    game.produce(barracks, "infantry").unwrap();
    game.end();
    game.wait_for(unit(4, 0));
    game.slide(unit(4, 0), 5);
    game.work(unit(4, 0), Job::Capture(barracks)).unwrap();
    game.end();
    let slots = &game.state.actor(barracks).unwrap().slots;
    assert!(matches!(slots[0].progress, Progress::Frozen(_)));
    game.wait_for(unit(4, 0));
    game.work(unit(4, 0), Job::Capture(barracks)).unwrap();
    let price = game.state.data().unit("infantry").unwrap().price;
    let events = game.end();
    let refund = events.iter().find_map(|event| match event.kind {
        EventKind::OrdersLost { player, refund, .. } => Some((player, refund)),
        _ => None,
    });
    assert_eq!(refund, Some((B, price)));
    let taken = game.state.actor(barracks).unwrap();
    assert_eq!((taken.owner, taken.slots.len()), (Some(A), 0));
}

#[test]
fn a_radar_shows_everyone_around_it_until_end() {
    // The enemy hides in trees four tiles away.
    let mut setup = setup_on(&["hs...I.............iH"], &[".....f..............."]);
    setup.money = 0;
    let radar = building(1, 0);
    let mut game = Game::first(setup, &[radar]);
    assert!(!game.state.known(A)[&unit(5, 0)].visible);
    game.try_order(GroupOrder::Scan { actor: radar }).unwrap();
    assert!(game.state.known(A)[&unit(5, 0)].visible);
    assert_eq!(
        game.try_order(GroupOrder::Scan { actor: radar }),
        Err(Reason::Finished)
    );
    game.end();
    assert!(!game.state.known(A)[&unit(5, 0)].visible, "a marker stays");
}

#[test]
fn a_deployment_is_told_at_the_next_refresh() {
    let rows = &["hb.................IH"];
    let mut game = start(rows, 800, &[building(1, 0)]);
    game.produce(building(1, 0), "infantry").unwrap();
    let new = trained(1, 0, 1);
    let events = loop {
        let events = game.end();
        if game.state.actor(new).is_some() {
            break events;
        }
    };
    let told = |events: &[Event]| {
        let mut events = events.iter();
        events.any(|event| matches!(event.kind, EventKind::Deployed { .. }))
    };
    if game.state.is_fresh(new) {
        assert!(!told(&events));
        game.until(A);
    }
    assert!(told(&game.events));
    assert!(!game.state.is_fresh(new));
}

#[test]
fn a_seat_may_start_without_units_and_loses_with_no_way_to_get_any() {
    let game = start(&["h..................H"], 0, &[]);
    assert_eq!(game.state.outcome(), None);
    let broke = none(rich(&["h..................H"], 0));
    assert!(State::start(broke).is_err());

    // One shot takes the last unit of a player without income.
    let mut start = none(rich(&["h.t.I.............H"], 0));
    let infantry = start.data.unit_id("infantry").unwrap();
    start.data.units[infantry.0].health = 1;
    let mut game = Game::first(start, &[unit(2, 0)]);
    game.try_attack(unit(2, 0), unit(4, 0)).unwrap();
    game.end();
    let (winner, by) = (A, Defeat::NoUnits);
    assert_eq!(game.state.outcome(), Some(Outcome::Won { winner, by }));
}

#[test]
fn surrender_and_agreed_draws_count_at_the_next_result_check() {
    let mut game = Game::ordered(&["h.i................IH"], &[unit(2, 0)]);
    game.send(&game.command(B, Order::Surrender)).unwrap();
    assert_eq!(game.state.outcome(), None);
    game.end();
    let (winner, by) = (A, Defeat::Surrendered);
    assert_eq!(game.state.outcome(), Some(Outcome::Won { winner, by }));

    let mut game = Game::ordered(&["h.i................IH"], &[unit(2, 0)]);
    game.send(&game.command(A, Order::OfferDraw)).unwrap();
    let twice = game.send(&game.command(B, Order::OfferDraw));
    assert_eq!(twice, Err(Reason::OfferOpen));
    let answer = |agree| Order::AnswerDraw { agree };
    game.send(&game.command(B, answer(false))).unwrap();
    let soon = game.send(&game.command(A, Order::OfferDraw));
    assert_eq!(soon, Err(Reason::OfferTooSoon));
    game.send(&game.command(B, Order::OfferDraw)).unwrap();
    game.send(&game.command(A, answer(true))).unwrap();
    game.end();
    assert_eq!(game.state.outcome(), Some(Outcome::Agreed));
}
