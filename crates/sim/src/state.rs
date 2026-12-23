//! Everything that can change a result (13.5).

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome, Placed},
    board::{Board, Direction, Layer, Spot, Tile},
    command::{ActionNumber, ActorId, GroupNumber, Job, Lock, OrderNumber, PlayerId, Reason},
    data::{Data, Unit, UnitId},
    numbers::Quarters,
};

use crate::{
    event::{Attacked, Boarded, Bombarded, Event, EventKind, Moved, Players, Repaired, Unloaded},
    fingerprint::Fingerprint,
    setup::Setup,
};

/// A whole match at one moment.
#[derive(Clone, Debug)]
pub struct State {
    pub(crate) setup: Setup,
    /// Fingerprint of the setup, which never changes.
    pub(crate) mark: Fingerprint,
    pub(crate) now: Now,
}

/// The part that changes. Saves hold it whole, so loading never plays anything again.
#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub struct Now {
    pub(crate) tick: u32,
    /// The true land. Clearing changes it.
    pub(crate) board: Board,
    /// Tiles that were cleared so far.
    pub(crate) cleared: BTreeSet<Tile>,
    /// How many things were ordered or built on each tile, for names that are never used twice.
    pub(crate) numbers: BTreeMap<Tile, u32>,
    /// The open offer of a draw.
    pub(crate) draw: Option<Draw>,
    pub(crate) players: Vec<Player>,
    pub(crate) actors: BTreeMap<ActorId, Actor>,
    /// Units aboard, by craft. They are no actors until they get off.
    pub(crate) cargo: BTreeMap<ActorId, Vec<Passenger>>,
    pub(crate) open: Option<Group>,
    pub(crate) outcome: Option<Outcome>,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Draw {
    /// Everyone who agrees, always including whoever offered it.
    pub agreed: BTreeSet<PlayerId>,
    pub by: PlayerId,
    /// The last tick it is open.
    pub until: u32,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Player {
    pub eliminated: bool,
    pub surrendered: bool,
    pub ledger: Ledger,
    /// The land as last seen, which may be cleared by now (D1).
    pub board: Board,
    /// Deployed units the player has not been shown yet, the oldest first (M8).
    pub fresh: Vec<Fresh>,
    /// The first tick at which they may offer a draw again.
    pub next_offer: u32,
    /// Tick of the last forecast they were shown.
    pub refreshed: u32,
    /// Enemies in sight, and the last seen place of the others.
    pub known: BTreeMap<ActorId, Known>,
    /// Groups so far, including those that closed at once.
    pub groups: u32,
    /// Accepted commands so far.
    pub commands: u32,
    /// Tick of the last playable group.
    pub last_playable: u32,
}

/// One player's money and where it went. `start + earned + refunded - spent` is always what is
/// left (13.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Ledger {
    pub start: u32,
    pub earned: u64,
    pub spent: u64,
    pub refunded: u64,
    pub money: u32,
}

impl Ledger {
    pub(crate) fn new(start: u32) -> Self {
        Self {
            start,
            earned: 0,
            spent: 0,
            refunded: 0,
            money: start,
        }
    }

    pub(crate) fn earn(&mut self, amount: u32) {
        self.earned += u64::from(amount);
        self.add(amount);
    }

    pub(crate) fn refund(&mut self, amount: u32) {
        self.refunded += u64::from(amount);
        self.add(amount);
    }

    fn add(&mut self, amount: u32) {
        self.money = self.money.checked_add(amount).expect("too much money");
    }

    pub(crate) fn spend(&mut self, amount: u32) {
        self.spent += u64::from(amount);
        self.money -= amount;
    }

    /// Takes back a payment that was never final, as undo does.
    pub(crate) fn unspend(&mut self, amount: u32) {
        self.spent -= u64::from(amount);
        self.add(amount);
    }

    /// Whether every payment is accounted for.
    pub fn adds_up(&self) -> bool {
        u64::from(self.start) + self.earned + self.refunded == self.spent + u64::from(self.money)
    }
}

/// A deployment its owner has not been shown.
#[derive(Clone, Copy, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Fresh {
    pub unit: ActorId,
    pub producer: ActorId,
    pub order: OrderNumber,
    pub kind: Kind,
    pub spot: Spot,
}

/// An undelivered unit. The first one of a producer is active, the second one waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slot {
    pub number: OrderNumber,
    pub unit: UnitId,
    /// What was paid, and what a refund gives back.
    pub price: u32,
    pub exit: Option<Direction>,
    pub progress: Progress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Progress {
    Waiting,
    /// Finishes at this tick.
    Working(u32),
    /// Ticks left when its producer was occupied.
    Frozen(u32),
    /// Done since this tick, but still inside.
    Finished(u32),
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub struct Actor {
    /// `None` for neutral buildings.
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    pub layer: Layer,
    pub health: u32,
    /// Tick of the next activation. `None` for buildings that are suspended or have no owner.
    pub due: Option<u32>,
    /// Ticks left when an enemy unit began to occupy this building. It does nothing until released.
    pub suspended: Option<u32>,
    /// Work this unit has done halfway. Its next activation must finish it.
    pub job: Option<Job<ActorId>>,
    /// Holds the Oil Well it stands on.
    pub claims: bool,
    /// A producer with its upgrade.
    pub advanced: bool,
    /// Undelivered orders of a producer.
    pub slots: Vec<Slot>,
    /// One of its orders finished or was removed since its owner's last refresh.
    pub(crate) news: bool,
    pub rest: bool,
    /// Got off a craft since its last activation began, so it cannot board yet.
    pub landed: bool,
    /// Enemies in its own detection when its last activation ended.
    pub(crate) detected: BTreeSet<ActorId>,
}

/// A unit aboard a craft. Its countdown stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Passenger {
    pub id: ActorId,
    pub unit: UnitId,
    pub owner: PlayerId,
    pub health: u32,
    /// Ticks left when it came aboard.
    pub left: u32,
}

/// An enemy as one player last saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Known {
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    pub layer: Layer,
    pub health: u32,
    /// Holds an Oil Well.
    pub claims: bool,
    pub advanced: bool,
    /// An Engineer with a job done halfway.
    pub working: bool,
    /// In sight now. Otherwise this is a marker.
    pub visible: bool,
}

impl Known {
    pub(crate) fn of(actor: &Actor, visible: bool) -> Self {
        Self {
            owner: actor.owner,
            kind: actor.kind,
            tile: actor.tile,
            layer: actor.layer,
            health: actor.health,
            claims: actor.claims,
            advanced: actor.advanced,
            working: actor.job.is_some_and(Job::shows),
            visible,
        }
    }
}

impl Known {
    pub fn placed(&self) -> Placed {
        Placed {
            kind: self.kind,
            spot: Spot::new(self.tile, self.layer),
        }
    }
}

impl Actor {
    pub fn spot(&self) -> Spot {
        Spot::new(self.tile, self.layer)
    }

    pub fn placed(&self) -> Placed {
        Placed {
            kind: self.kind,
            spot: self.spot(),
        }
    }

    pub(crate) fn put(&mut self, spot: Spot) {
        (self.tile, self.layer) = (spot.tile, spot.layer);
    }
}

/// The group being played.
#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Group {
    pub player: PlayerId,
    pub number: GroupNumber,
    pub members: BTreeMap<ActorId, Member>,
    /// Standing actions in order. Undone ones are removed.
    pub actions: Vec<Action>,
    pub last_action: u32,
    /// Enemy units seen since the group opened. Only the player's own actions can change them.
    pub enemies: BTreeMap<ActorId, Placed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Member {
    pub opening: Opening,
    pub ap: u32,
    /// Movement points used in this activation.
    pub used: Quarters,
    pub attacked: bool,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Action {
    pub number: ActionNumber,
    pub actor: ActorId,
    /// The member before this action, for undo.
    pub before: Member,
    /// Whether the actor held an Oil Well before.
    pub held: bool,
    pub lock: Option<Lock>,
    pub effect: Effect,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) enum Effect {
    Moved(Moved),
    Attacked(Attacked),
    Bombarded(Bombarded),
    /// Work on the actor's tile that commits at the end of the group, with what was paid now.
    Work {
        job: Job<ActorId>,
        paid: u32,
    },
    Claim,
    Repaired(Repaired),
    Boarded(Boarded),
    Unloaded(Unloaded),
    Scanned(Scan),
}

/// What a scan shows until the group ends.
#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) struct Scan {
    pub tiles: BTreeSet<Tile>,
    /// Finds submerged submarines and nothing else. Radar finds everything else.
    pub sonar: bool,
    pub from: Placed,
    pub heard: Players,
}

impl State {
    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    pub fn now(&self) -> &Now {
        &self.now
    }

    /// Puts a saved match back together. Both parts must come from the same match.
    pub fn restore(setup: Setup, now: Now) -> Self {
        let mark = Fingerprint::of(&setup);
        Self { setup, mark, now }
    }

    pub fn data(&self) -> &Data {
        &self.setup.data
    }

    /// The true land.
    pub fn board(&self) -> &Board {
        &self.now.board
    }

    /// The land as a player last saw it.
    pub fn known_board(&self, player: PlayerId) -> &Board {
        &self.now.players[player.index()].board
    }

    pub fn ledger(&self, player: PlayerId) -> &Ledger {
        &self.now.players[player.index()].ledger
    }

    /// Whether a unit was deployed without its owner knowing yet (M8).
    pub fn is_fresh(&self, id: ActorId) -> bool {
        let Some(owner) = self.actor(id).and_then(|actor| actor.owner) else {
            return false;
        };
        let mut fresh = self.now.players[owner.index()].fresh.iter();
        fresh.any(|fresh| fresh.unit == id)
    }

    pub fn tick(&self) -> u32 {
        self.now.tick
    }

    pub fn players(&self) -> impl Iterator<Item = PlayerId> + use<> {
        (0..self.now.players.len() as u8).map(PlayerId)
    }

    pub fn is_eliminated(&self, player: PlayerId) -> bool {
        self.now.players[player.index()].eliminated
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.now.outcome
    }

    pub fn actors(&self) -> &BTreeMap<ActorId, Actor> {
        &self.now.actors
    }

    pub fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.now.actors.get(&id)
    }

    /// Enemies a player sees, and markers.
    pub fn known(&self, player: PlayerId) -> &BTreeMap<ActorId, Known> {
        &self.now.players[player.index()].known
    }

    /// The number the player's next command must carry.
    pub fn next_command(&self, player: PlayerId) -> u32 {
        self.now.players[player.index()].commands
    }

    /// The player in control and their group.
    pub fn open_group(&self) -> Option<(PlayerId, GroupNumber)> {
        let group = self.now.open.as_ref()?;
        Some((group.player, group.number))
    }

    /// Members of the open group. All count for the turn timer, resting and skipped ones too.
    pub fn members(&self) -> impl Iterator<Item = (ActorId, Member)> + '_ {
        let members = self.now.open.iter().flat_map(|group| &group.members);
        members.map(|(&id, &member)| (id, member))
    }

    /// Standing actions of the open group and why each cannot be undone now, if so.
    pub fn undo_list(&self) -> Vec<(ActionNumber, ActorId, Option<Reason>)> {
        let actions = self.now.open.iter().flat_map(|group| &group.actions);
        actions
            .enumerate()
            .map(|(index, action)| (action.number, action.actor, self.undo_block(index)))
            .collect()
    }

    /// One value for comparing computers. Any difference in the state changes it.
    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint::of(&(&self.mark, &self.now))
    }

    pub(crate) fn push(&self, events: &mut Vec<Event>, kind: EventKind) {
        events.push(Event {
            tick: self.now.tick,
            kind,
        });
    }

    /// Compares what players know before and after a change to everything, and reports it.
    pub(crate) fn everyone_looks(
        &mut self,
        before: Vec<BTreeMap<ActorId, Known>>,
        events: &mut Vec<Event>,
    ) {
        for (viewer, before) in self.players().zip(before) {
            self.look(viewer);
            self.tell(viewer, &before, events);
        }
    }

    pub(crate) fn unit(&self, id: ActorId) -> Option<&Unit> {
        match self.now.actors.get(&id)?.kind {
            Kind::Unit(unit) => Some(self.setup.data.unit_values(unit)),
            Kind::Building(_) => None,
        }
    }

    pub(crate) fn speed(&self, id: ActorId) -> u32 {
        self.unit(id)
            .map_or(self.setup.data.match_values.building_speed, |unit| {
                unit.speed
            })
    }

    pub(crate) fn full_ap(&self, id: ActorId) -> u32 {
        self.unit(id)
            .map_or(self.setup.data.match_values.building_ap, |unit| unit.ap)
    }

    pub(crate) fn group(&self) -> &Group {
        self.now.open.as_ref().expect("a group is open")
    }

    pub(crate) fn group_mut(&mut self) -> &mut Group {
        self.now.open.as_mut().expect("a group is open")
    }

    pub(crate) fn actor_mut(&mut self, id: ActorId) -> &mut Actor {
        self.now.actors.get_mut(&id).expect("the actor exists")
    }
}
