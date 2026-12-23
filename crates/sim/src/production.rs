//! Money, orders and what happens by itself between groups: finished orders and deployments.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

use rules::{
    actor::Kind,
    board::{Direction, Layer, Spot, Tile},
    combat::{blast_tiles, sonar_tiles},
    command::{ActorId, Lock, OrderNumber, PlayerId, Reason},
    data::{Ability, Building, MovementClass, Tier, UnitId},
    economy::{SLOTS, build_ticks, capacity, exits, layer_on, makes, offers},
};

use crate::{
    event::{Event, EventKind, Players, Undelivered},
    state::{Action, Actor, Effect, Fresh, Member, Progress, Scan, Slot, State},
    turn::priority,
};

impl State {
    /// Pays for every member that is a source and returns what each gave (7.6). It happens once,
    /// when their group opens.
    pub(crate) fn pay(&mut self, player: PlayerId, members: &[ActorId]) -> Vec<(ActorId, u32)> {
        let mut paid = Vec::new();
        for &id in members {
            let amount = self.income(player, id);
            if amount > 0 {
                paid.push((id, amount));
                self.now.players[player.index()].ledger.earn(amount);
            }
        }
        paid
    }

    /// What an actor pays at each of its activations.
    pub(crate) fn income(&self, player: PlayerId, id: ActorId) -> u32 {
        let data = &self.setup.data;
        let actor = &self.now.actors[&id];
        match actor.kind {
            Kind::Unit(_) if actor.claims => data.match_values.oil_well_income,
            Kind::Unit(_) => 0,
            // Former HQs never pay.
            Kind::Building(Building::Hq) if id != self.original_hq(player) => 0,
            Kind::Building(building) => data.building(building).income,
        }
    }

    pub fn original_hq(&self, player: PlayerId) -> ActorId {
        ActorId::StartBuilding(self.setup.seats[player.index()].hq)
    }

    fn owned(&self, player: PlayerId) -> impl Iterator<Item = (ActorId, &Actor)> {
        let actors = self.now.actors.iter();
        actors
            .filter(move |(_, actor)| actor.owner == Some(player))
            .map(|(&id, actor)| (id, actor))
    }

    /// The most supply a player can use. Occupied buildings count too.
    pub fn supply_limit(&self, player: PlayerId) -> u32 {
        let buildings = self
            .owned(player)
            .filter_map(|(_, actor)| actor.kind.building());
        capacity(&self.setup.data, buildings)
    }

    /// Supply of living units and of undelivered orders.
    pub fn supply_used(&self, player: PlayerId) -> (u32, u32) {
        let data = &self.setup.data;
        let weight = |unit: UnitId| data.unit_values(unit).supply;
        let mut sum = (0, 0);
        for (_, actor) in self.owned(player) {
            if let Kind::Unit(unit) = actor.kind {
                sum.0 += weight(unit);
            }
            sum.1 += actor
                .slots
                .iter()
                .map(|slot| weight(slot.unit))
                .sum::<u32>();
        }
        let aboard = self.now.cargo.values().flatten();
        let aboard = aboard.filter(|it| it.owner == player);
        sum.0 += aboard.map(|it| weight(it.unit)).sum::<u32>();
        sum
    }

    fn supply_left(&self, player: PlayerId) -> u32 {
        let (living, reserved) = self.supply_used(player);
        self.supply_limit(player).saturating_sub(living + reserved)
    }

    /// Whether this building works as a producer for its owner. Only original HQs do.
    fn producer(&self, id: ActorId) -> Option<(PlayerId, Building)> {
        let actor = self.actor(id).filter(|actor| actor.works())?;
        let (owner, building) = (actor.owner?, actor.kind.building()?);
        let former = building == Building::Hq && id != self.original_hq(owner);
        (building.producer().is_some() && !former).then_some((owner, building))
    }

    fn check_order(&self, player: PlayerId, id: ActorId, unit: UnitId) -> Result<u32, Reason> {
        let data = &self.setup.data;
        let (_, building) = self
            .producer(id)
            .filter(|&(owner, _)| owner == player)
            .ok_or(Reason::WrongProducer)?;
        let mut made = makes(data, building);
        let (_, values) = made
            .find(|&(it, _)| it == unit)
            .ok_or(Reason::WrongProducer)?;
        let actor = &self.now.actors[&id];
        if values.tier == Tier::Advanced && !actor.advanced {
            Err(Reason::NotUpgraded)
        } else if actor.slots.len() >= SLOTS {
            Err(Reason::SlotsFull)
        } else if self.ledger(player).money < values.price {
            Err(Reason::NotEnoughMoney)
        } else if self.supply_left(player) < values.supply {
            Err(Reason::NotEnoughSupply)
        } else {
            Ok(values.price)
        }
    }

    fn check_upgrade(&self, player: PlayerId, id: ActorId) -> Result<u32, Reason> {
        let (_, building) = self
            .producer(id)
            .filter(|&(owner, _)| owner == player)
            .ok_or(Reason::CannotUpgrade)?;
        let price = self.setup.data.match_values.upgrade_price;
        if !building.upgrades() || self.now.actors[&id].advanced {
            Err(Reason::CannotUpgrade)
        } else if self.ledger(player).money < price {
            Err(Reason::NotEnoughMoney)
        } else {
            Ok(price)
        }
    }

    fn is_radar(&self, id: ActorId) -> bool {
        self.now.actors[&id].kind == Kind::Building(Building::Radar)
    }

    fn has_sonar(&self, id: ActorId) -> bool {
        self.unit(id).is_some_and(|unit| unit.can(Ability::Sonar))
    }

    /// Whether this actor scans at all.
    pub(crate) fn can_scan(&self, id: ActorId) -> bool {
        self.is_radar(id) || self.has_sonar(id)
    }

    /// The opening check of a building: orders, upgrade, cancellation and Radar scans.
    pub(crate) fn can_manage(&self, player: PlayerId, id: ActorId) -> bool {
        if self.is_radar(id) {
            return true;
        }
        let Some((_, building)) = self.producer(id) else {
            return false;
        };
        let mut units = makes(&self.setup.data, building).map(|(unit, _)| unit);
        self.owned(player).any(|(_, actor)| !actor.slots.is_empty())
            || self.check_upgrade(player, id).is_ok()
            || units.any(|unit| self.check_order(player, id, unit).is_ok())
    }

    pub(crate) fn next_number(&mut self, tile: Tile) -> OrderNumber {
        let number = self.now.numbers.entry(tile).or_default();
        *number += 1;
        OrderNumber(*number)
    }

    pub(crate) fn order_unit(
        &mut self,
        player: PlayerId,
        id: ActorId,
        unit: UnitId,
        exit: Option<Direction>,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let member = self.ready(player, id)?;
        let price = self.check_order(player, id, unit)?;
        let tile = self.now.actors[&id].tile;
        if let Some(direction) = exit {
            let class = self.setup.data.unit_values(unit).class;
            let to = tile.step(direction);
            let board = self.known_board(player);
            let fits = to.and_then(|to| layer_on(&self.setup.data, board, class, to));
            if class == MovementClass::Air || fits.is_none() {
                return Err(Reason::NoExit);
            }
        }
        self.now.players[player.index()].ledger.spend(price);
        let after = Member {
            ap: member.ap - 1,
            ..member
        };
        self.group_mut().members.insert(id, after);
        let slot = Slot {
            number: self.next_number(tile),
            unit,
            price,
            exit,
            progress: Progress::Waiting,
        };
        self.actor_mut(id).slots.push(slot);
        self.promote(id);
        let left = self.ticks_left(id, self.now.actors[&id].slots.last().expect("just added"));
        let ordered = EventKind::Ordered {
            player,
            producer: id,
            order: Undelivered {
                number: slot.number,
                unit,
                left,
            },
            price,
        };
        self.push(events, ordered);
        Ok(())
    }

    /// Starts the work on a first order that still waits.
    fn promote(&mut self, id: ActorId) {
        let (tick, data) = (self.now.tick, &self.setup.data);
        let Some(actor) = self.now.actors.get_mut(&id) else {
            return;
        };
        let (Some(building), working) = (actor.kind.building(), actor.works()) else {
            return;
        };
        if let Some(first) = actor.slots.first_mut()
            && first.progress == Progress::Waiting
        {
            let ticks = build_ticks(data, building, first.unit);
            first.progress = match working {
                true => Progress::Working(tick + ticks),
                false => Progress::Frozen(ticks),
            };
        }
    }

    pub(crate) fn ticks_left(&self, producer: ActorId, slot: &Slot) -> u32 {
        match slot.progress {
            Progress::Waiting => {
                let building = self.now.actors[&producer].kind.building();
                let building = building.expect("only buildings have orders");
                build_ticks(&self.setup.data, building, slot.unit)
            }
            Progress::Working(done) => done.saturating_sub(self.now.tick),
            Progress::Frozen(left) => left,
            Progress::Finished(_) => 0,
        }
    }

    /// Every producer of a player with its orders.
    pub fn orders(&self, player: PlayerId) -> Vec<(ActorId, Vec<Undelivered>)> {
        let producers = self.owned(player);
        producers
            .filter(|(_, actor)| !actor.slots.is_empty())
            .map(|(id, actor)| {
                let slots = actor.slots.iter().map(|slot| Undelivered {
                    number: slot.number,
                    unit: slot.unit,
                    left: self.ticks_left(id, slot),
                });
                (id, slots.collect())
            })
            .collect()
    }

    /// Takes an order back for its whole price. It costs no AP.
    pub(crate) fn cancel_order(
        &mut self,
        player: PlayerId,
        producer: ActorId,
        number: OrderNumber,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let actor = self.actor(producer);
        let actor = actor.filter(|actor| actor.owner == Some(player));
        let slots = &actor.ok_or(Reason::NotYours)?.slots;
        let index = slots.iter().position(|slot| slot.number == number);
        let index = index.ok_or(Reason::NoSuchOrder)?;
        let slot = self.actor_mut(producer).slots.remove(index);
        self.now.players[player.index()].ledger.refund(slot.price);
        self.promote(producer);
        let next = self.now.actors[&producer].slots.first();
        let next = next.filter(|_| index == 0);
        let next = next.map(|slot| (slot.number, self.ticks_left(producer, slot)));
        let canceled = EventKind::Canceled {
            player,
            producer,
            number,
            refund: slot.price,
            next,
        };
        self.push(events, canceled);
        Ok(())
    }

    /// Pays every order of a lost producer back at once.
    pub(crate) fn refund_slots(
        &mut self,
        player: PlayerId,
        producer: ActorId,
        slots: &[Slot],
        events: &mut Vec<Event>,
    ) {
        if slots.is_empty() {
            return;
        }
        let refund = slots.iter().map(|slot| slot.price).sum();
        self.now.players[player.index()].ledger.refund(refund);
        let lost = EventKind::OrdersLost {
            player,
            producer,
            refund,
        };
        self.push(events, lost);
    }

    pub(crate) fn order_upgrade(
        &mut self,
        player: PlayerId,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let member = self.ready(player, id)?;
        let price = self.check_upgrade(player, id)?;
        if member.ap < 2 {
            return Err(Reason::NotEnoughAp);
        }
        self.now.players[player.index()].ledger.spend(price);
        let after = Member {
            ap: member.ap - 2,
            ..member
        };
        self.group_mut().members.insert(id, after);
        self.actor_mut(id).advanced = true;
        let seen = self.others_shown(player, self.now.actors[&id].placed());
        let upgraded = EventKind::Upgraded {
            player,
            building: id,
            price,
            seen,
        };
        self.push(events, upgraded);
        // It is final, so whoever sees the building knows at once.
        for other in self.players().filter(|&other| other != player) {
            self.look(other);
        }
        Ok(())
    }

    /// Shows every enemy around a Radar until the group ends, hidden ones too (7.19), or every
    /// submerged submarine around a vessel with sonar, whose owner then notices.
    pub(crate) fn order_scan(
        &mut self,
        player: PlayerId,
        id: ActorId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        let before = self.ready(player, id)?;
        if !self.can_scan(id) {
            return Err(Reason::CannotScan);
        }
        let (sonar, values) = (self.has_sonar(id), &self.setup.data.match_values);
        let cost = if sonar { values.sonar_ap } else { 2 };
        if before.ap < cost {
            return Err(Reason::NotEnoughAp);
        }
        let knew = self.known(player).clone();
        let from = self.now.actors[&id].placed();
        let (data, board, middle) = (&self.setup.data, &self.now.board, from.spot.tile);
        let tiles: BTreeSet<Tile> = match sonar {
            true => sonar_tiles(data, board, middle).collect(),
            false => blast_tiles(board, values.radar_radius, middle).collect(),
        };
        let mut heard = Players::default();
        for actor in self.now.actors.values().filter(|_| sonar) {
            let reached = actor.layer == Layer::Submerged && tiles.contains(&actor.tile);
            if let Some(owner) = actor.owner.filter(|&owner| reached && owner != player) {
                heard.add(owner);
            }
        }
        let after = Member {
            ap: before.ap - cost,
            ..before
        };
        self.group_mut().members.insert(id, after);
        let number = self.next_action();
        let action = Action {
            number,
            actor: id,
            before,
            held: false,
            lock: Some(Lock::Scan),
            effect: Effect::Scanned(Scan {
                tiles,
                sonar,
                from,
                heard,
            }),
        };
        self.group_mut().actions.push(action.clone());
        self.look(player);
        let visible = self.visible_units(player);
        let new = |id: &ActorId| !knew.get(id).is_some_and(|seen| seen.visible);
        let found = visible.keys().copied().filter(new).collect();
        self.group_mut().enemies.extend(visible);
        let scanned = EventKind::Scanned {
            player,
            action: number,
            actor: id,
            from,
            found,
            heard,
        };
        self.push(events, scanned);
        self.tell(player, &knew, events);
        // A vessel may have come here first.
        let mut locked = self.lock_needed();
        locked.push(action);
        self.release(&locked, events);
        Ok(())
    }

    /// The next tick at which something happens without a group: an order finishes, or a finished
    /// one can come out after a group made room.
    pub(crate) fn next_batch(&self) -> Option<u32> {
        let actors = self.now.actors.values();
        let done = actors
            .flat_map(|actor| &actor.slots)
            .filter_map(|slot| match slot.progress {
                Progress::Working(done) => Some(done),
                _ => None,
            });
        let retry = (!self.contenders().is_empty()).then_some(self.now.tick + 1);
        done.chain(retry).min()
    }

    /// Finishes every order due by now and brings units out. Their owners learn it later (M8).
    pub(crate) fn run_batch(&mut self, events: &mut Vec<Event>) {
        let tick = self.now.tick;
        for actor in self.now.actors.values_mut() {
            for slot in &mut actor.slots {
                if let Progress::Working(done) = slot.progress
                    && done <= tick
                {
                    slot.progress = Progress::Finished(done);
                    actor.news = true;
                }
            }
        }
        let placed = allocate(&self.contenders());
        if !placed.is_empty() {
            let before: Vec<_> = self.players().map(|id| self.known(id).clone()).collect();
            for (producer, spot) in placed {
                self.deploy(producer, spot);
            }
            self.everyone_looks(before, events);
        }
        self.check_result(events);
    }

    fn deploy(&mut self, producer: ActorId, spot: Spot) {
        let site = self.actor_mut(producer);
        let (owner, at) = (site.owner.expect("it has an owner"), site.tile);
        let slot = site.slots.remove(0);
        site.news = true;
        self.promote(producer);
        let kind = Kind::Unit(slot.unit);
        let number = slot.number;
        let unit = ActorId::Trained { at, number };
        let actor = Actor::new(&self.setup.data, self.now.tick, Some(owner), kind, spot);
        self.now.actors.insert(unit, actor);
        self.now.players[owner.index()].fresh.push(Fresh {
            unit,
            producer,
            order: number,
            kind,
            spot,
        });
    }

    /// Finished orders that could come out now, by priority, each with its free exits.
    fn contenders(&self) -> Vec<(ActorId, Vec<Spot>)> {
        let mut found = Vec::new();
        for (&id, actor) in &self.now.actors {
            let Some(slot) = actor.slots.first() else {
                continue;
            };
            let Progress::Finished(done) = slot.progress else {
                continue;
            };
            let Some((owner, _)) = self.producer(id) else {
                continue;
            };
            let (living, reserved) = self.supply_used(owner);
            let free = self.free_exits(owner, actor.tile, slot.unit, slot.exit);
            if living + reserved <= self.supply_limit(owner) && !free.is_empty() {
                let tie = priority(&self.setup.seed, self.now.tick, id);
                found.push((done, tie, id, free));
            }
        }
        found.sort();
        let found = found.into_iter();
        found.map(|(_, _, id, free)| (id, free)).collect()
    }

    /// Where a unit could really come out now, best first (7.36).
    fn free_exits(
        &self,
        owner: PlayerId,
        producer: Tile,
        unit: UnitId,
        preferred: Option<Direction>,
    ) -> Vec<Spot> {
        let data = &self.setup.data;
        let class = data.unit_values(unit).class;
        exits(data, &self.now.board, class, producer, preferred)
            .filter(|&spot| {
                let here = self.now.actors.values().filter(|it| it.spot() == spot);
                let mut here = here.peekable();
                here.all(|it| it.kind.is_building() && it.owner == Some(owner))
            })
            .collect()
    }

    /// Whether a player without units can still get one (13.38). Taking orders back is free and
    /// pays everything back, so each way is tried with every other order gone.
    pub(crate) fn can_recover(&self, player: PlayerId) -> bool {
        let data = &self.setup.data;
        let limit = self.supply_limit(player);
        let producers: Vec<_> = self
            .owned(player)
            .filter_map(|(id, actor)| {
                let (_, building) = self.producer(id)?;
                Some((actor, building))
            })
            .collect();
        let refunds = self.owned(player).flat_map(|(_, actor)| &actor.slots);
        let refunds: u32 = refunds.map(|slot| slot.price).sum();
        let money = self.ledger(player).money.saturating_add(refunds);
        // An HQ or Refinery that works pays without end, so any price is met one day.
        let endless = self.owned(player).any(|(id, actor)| {
            actor.kind.is_building() && actor.works() && self.income(player, id) > 0
        });
        let fits = |unit: UnitId, from: Tile| {
            data.unit_values(unit).supply <= limit
                && !self.free_exits(player, from, unit, None).is_empty()
        };
        producers.iter().any(|(actor, building)| {
            let mut slots = actor.slots.iter();
            slots.any(|slot| fits(slot.unit, actor.tile))
                || makes(data, *building).any(|(unit, values)| {
                    let upgrade = match values.tier == Tier::Advanced && !actor.advanced {
                        true => data.match_values.upgrade_price,
                        false => 0,
                    };
                    let price = values.price.saturating_add(upgrade);
                    (endless || price <= money) && fits(unit, actor.tile)
                })
        })
    }

    /// Whether time alone can give a player who cannot act now something to do: an order at work,
    /// or income that pays for a unit there is supply for.
    pub(crate) fn time_helps(&self, player: PlayerId) -> bool {
        let working = |actor: &Actor| {
            let mut slots = actor.slots.iter();
            slots.any(|slot| matches!(slot.progress, Progress::Working(_)))
        };
        let pays = |(id, actor): (ActorId, &Actor)| actor.works() && self.income(player, id) > 0;
        let left = self.supply_left(player);
        let wants = |(id, actor): (ActorId, &Actor)| {
            let Some((_, building)) = self.producer(id) else {
                return false;
            };
            let mut units = offers(&self.setup.data, building, actor.advanced);
            building.upgrades() && !actor.advanced || units.any(|(_, unit)| unit.supply <= left)
        };
        self.owned(player).any(|(_, actor)| working(actor))
            || self.owned(player).any(pays) && self.owned(player).any(wants)
    }

    pub(crate) fn has_units(&self, player: PlayerId) -> bool {
        self.owned(player).any(|(_, actor)| actor.kind.is_unit())
    }
}

/// Gives each order at most one tile and each tile at most one order (7.38). As many as possible
/// come out. Among equal numbers the earliest orders win, and then get their best exits.
fn allocate(orders: &[(ActorId, Vec<Spot>)]) -> Vec<(ActorId, Spot)> {
    let mut chosen: Vec<&(ActorId, Vec<Spot>)> = Vec::new();
    for order in orders {
        chosen.push(order);
        if !all_fit(&chosen, &BTreeSet::new()) {
            chosen.pop();
        }
    }
    let mut taken = BTreeSet::new();
    let mut placed = Vec::new();
    for (index, (id, free)) in chosen.iter().enumerate() {
        let tile = free.iter().find(|&&tile| {
            if !taken.insert(tile) {
                return false;
            }
            let rest = all_fit(&chosen[index + 1..], &taken);
            if !rest {
                taken.remove(&tile);
            }
            rest
        });
        placed.push((*id, *tile.expect("all of them fit")));
    }
    placed
}

/// Whether every one of these orders can have its own tile.
fn all_fit(orders: &[&(ActorId, Vec<Spot>)], taken: &BTreeSet<Spot>) -> bool {
    fn give(
        order: usize,
        orders: &[&(ActorId, Vec<Spot>)],
        tried: &mut BTreeSet<Spot>,
        given: &mut BTreeMap<Spot, usize>,
    ) -> bool {
        for &tile in &orders[order].1 {
            if !tried.insert(tile) {
                continue;
            }
            let holder = given.get(&tile).copied();
            if holder.is_none_or(|holder| give(holder, orders, tried, given)) {
                given.insert(tile, order);
                return true;
            }
        }
        false
    }
    let mut given = BTreeMap::new();
    (0..orders.len()).all(|order| give(order, orders, &mut taken.clone(), &mut given))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(x: u8, free: &[u8]) -> (ActorId, Vec<Spot>) {
        let free = free.iter().map(|&y| Spot::ground(Tile::new(0, y)));
        let free = free.collect();
        (ActorId::StartBuilding(Tile::new(x, 0)), free)
    }

    fn rows(orders: &[(ActorId, Vec<Spot>)]) -> Vec<(u8, u8)> {
        let placed = allocate(orders).into_iter();
        placed
            .map(|(id, spot)| match id {
                ActorId::StartBuilding(at) => (at.x, spot.tile.y),
                _ => unreachable!("made above"),
            })
            .collect()
    }

    #[test]
    fn an_older_order_makes_room_so_that_both_come_out() {
        assert_eq!(rows(&[order(1, &[1, 2]), order(2, &[1])]), [(1, 2), (2, 1)]);
    }

    #[test]
    fn the_earlier_order_wins_a_single_exit() {
        assert_eq!(rows(&[order(1, &[1]), order(2, &[1])]), [(1, 1)]);
        let three = [order(1, &[1, 2]), order(2, &[1]), order(3, &[2])];
        assert_eq!(rows(&three), [(1, 2), (2, 1)]);
    }

    #[test]
    fn without_a_contest_everyone_gets_their_first_exit() {
        assert_eq!(rows(&[order(1, &[3, 1]), order(2, &[1])]), [(1, 3), (2, 1)]);
    }
}
