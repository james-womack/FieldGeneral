//! Everything that can change a result (13.5).

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

use rules::{
    actor::{Kind, Opening, Outcome},
    board::{Board, Tile},
    command::{ActionNumber, ActorId, GroupNumber, Lock, PlayerId, Reason},
    data::{Data, Unit},
    numbers::Quarters,
};

use crate::{
    event::{Attacked, Event, EventKind, Moved},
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
    pub(crate) players: Vec<Player>,
    pub(crate) actors: BTreeMap<ActorId, Actor>,
    pub(crate) open: Option<Group>,
    pub(crate) outcome: Option<Outcome>,
}

#[derive(Clone, Debug, Default, Hash, Serialize, Deserialize)]
pub(crate) struct Player {
    pub eliminated: bool,
    /// Enemies in sight, and the last seen place of the others.
    pub known: BTreeMap<ActorId, Known>,
    /// Groups so far, including those that closed at once.
    pub groups: u32,
    /// Accepted commands so far.
    pub commands: u32,
    /// Tick of the last playable group.
    pub last_playable: u32,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub struct Actor {
    /// `None` for the HQ of an eliminated player.
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    pub health: u32,
    /// Tick of the next activation. `None` for buildings that are suspended or have no owner.
    pub due: Option<u32>,
    /// Ticks left when an enemy unit began to occupy this building. It does nothing until released.
    pub suspended: Option<u32>,
    /// The building this unit has captured halfway. Its next activation must finish it.
    pub capturing: Option<ActorId>,
    pub rest: bool,
    /// Enemies in its own detection when its last activation ended.
    pub(crate) detected: BTreeSet<ActorId>,
}

/// An enemy as one player last saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Known {
    pub owner: Option<PlayerId>,
    pub kind: Kind,
    pub tile: Tile,
    pub health: u32,
    /// In sight now. Otherwise this is a marker.
    pub visible: bool,
}

impl Known {
    pub(crate) fn of(actor: &Actor, tile: Tile, visible: bool) -> Self {
        Self {
            owner: actor.owner,
            kind: actor.kind,
            tile,
            health: actor.health,
            visible,
        }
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
    pub enemies: BTreeMap<ActorId, Tile>,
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
    pub lock: Option<Lock>,
    pub effect: Effect,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub(crate) enum Effect {
    Moved(Moved),
    Attacked(Attacked),
    Capture { building: ActorId },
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

    pub fn board(&self) -> &Board {
        &self.setup.board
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
            Kind::Hq => None,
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
