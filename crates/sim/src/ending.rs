//! Results, elimination, surrender and draws (docs/rules/victory.md).

use alloc::{collections::BTreeSet, vec::Vec};

use rules::{
    actor::{Defeat, Outcome},
    command::{PlayerId, Reason},
};

use crate::{
    event::{Event, EventKind},
    state::{Draw, Known, State},
};

/// How long an offer stays open, and how long its maker waits before the next one (9.28).
const VOTE_TICKS: u32 = 24;

impl State {
    /// Whether anybody can do something, now or once time has passed. Resting changes nothing.
    pub(crate) fn anything_can_happen(&self) -> bool {
        let mut actors = self.now.actors.iter();
        actors.any(|(&id, actor)| {
            let owner = actor.owner.filter(|_| actor.works());
            owner.is_some_and(|owner| self.can_act(owner, id))
        }) || self.playing().any(|player| self.time_helps(player))
    }

    /// Original HQ losers go out first, then players without units who cannot make any. Surrenders
    /// and draws count only while the match is undecided.
    pub(crate) fn check_result(&mut self, events: &mut Vec<Event>) {
        for defeat in [Defeat::HqCaptured, Defeat::NoUnits, Defeat::Surrendered] {
            let out: Vec<PlayerId> = self
                .playing()
                .filter(|&player| match defeat {
                    Defeat::HqCaptured => {
                        self.now.actors[&self.original_hq(player)].owner != Some(player)
                    }
                    Defeat::NoUnits => !self.has_units(player) && !self.can_recover(player),
                    Defeat::Surrendered => self.now.players[player.index()].surrendered,
                })
                .collect();
            for &player in &out {
                self.eliminate(player, events);
            }
            let playing: Vec<PlayerId> = self.playing().collect();
            let by = defeat;
            match playing[..] {
                [] => return self.end(Outcome::NobodyLeft, events),
                [winner] => return self.end(Outcome::Won { winner, by }, events),
                _ => {}
            }
        }
        let agreed = self.now.draw.as_ref().is_some_and(|draw| {
            let mut playing = self.playing();
            playing.all(|player| draw.agreed.contains(&player))
        });
        if agreed {
            self.end(Outcome::Agreed, events);
        }
    }

    pub(crate) fn playing(&self) -> impl Iterator<Item = PlayerId> + '_ {
        let players = self.players();
        players.filter(|&player| !self.is_eliminated(player))
    }

    /// Takes a player's units, orders and money away and leaves their buildings to nobody. A
    /// capture going on there keeps its progress.
    fn eliminate(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        let this = &mut self.now.players[player.index()];
        this.eliminated = true;
        this.fresh.clear();
        let money = this.ledger.money;
        this.ledger.spend(money);
        let mut before: Vec<_> = self.players().map(|id| self.known(id).clone()).collect();
        self.now
            .actors
            .retain(|_, actor| actor.owner != Some(player) || actor.kind.is_building());
        let cargo = &mut self.now.cargo;
        cargo.retain(|_, aboard| aboard.iter().all(|it| it.owner != player));
        for (&id, actor) in &mut self.now.actors {
            if actor.owner == Some(player) {
                (actor.owner, actor.due, actor.suspended) = (None, None, None);
                (actor.rest, actor.news) = (false, false);
                actor.slots.clear();
                // They still know what became of their own buildings.
                let known = Known::of(actor, actor.tile, false);
                self.now.players[player.index()].known.insert(id, known);
                before[player.index()].insert(id, known);
            }
        }
        if let Some(draw) = &mut self.now.draw {
            draw.agreed.remove(&player);
        }
        self.push(events, EventKind::Eliminated { player });
        self.settle_occupation(events);
        self.everyone_looks(before, events);
    }

    pub(crate) fn end(&mut self, outcome: Outcome, events: &mut Vec<Event>) {
        self.now.outcome = Some(outcome);
        self.push(events, EventKind::Ended(outcome));
    }

    /// Counts from the next result check on, and stays.
    pub(crate) fn surrender(&mut self, player: PlayerId, events: &mut Vec<Event>) {
        self.now.players[player.index()].surrendered = true;
        self.push(events, EventKind::Surrendered { player });
    }

    /// Whether enough time has passed since a player's last offer. Judged by their last forecast,
    /// so the answer tells nothing about ticks in between.
    pub fn may_offer_draw(&self, player: PlayerId) -> bool {
        let this = &self.now.players[player.index()];
        this.refreshed >= this.next_offer
    }

    pub(crate) fn offer_draw(
        &mut self,
        player: PlayerId,
        events: &mut Vec<Event>,
    ) -> Result<(), Reason> {
        if self.now.draw.is_some() {
            return Err(Reason::OfferOpen);
        } else if !self.may_offer_draw(player) {
            return Err(Reason::OfferTooSoon);
        }
        self.now.draw = Some(Draw {
            agreed: BTreeSet::from([player]),
            by: player,
            until: self.now.tick + VOTE_TICKS,
        });
        self.push(events, EventKind::DrawOffered { player });
        Ok(())
    }

    /// One refusal ends an offer. Its maker takes it back the same way.
    pub(crate) fn answer_draw(&mut self, player: PlayerId, agree: bool, events: &mut Vec<Event>) {
        let Some(draw) = &mut self.now.draw else {
            return;
        };
        if agree {
            draw.agreed.insert(player);
        }
        self.push(events, EventKind::DrawAnswered { player, agree });
        if !agree {
            self.close_draw(false, events);
        }
    }

    fn close_draw(&mut self, expired: bool, events: &mut Vec<Event>) {
        if let Some(draw) = self.now.draw.take() {
            let next = self.now.tick + VOTE_TICKS;
            self.now.players[draw.by.index()].next_offer = next;
            self.push(events, EventKind::DrawClosed { expired });
        }
    }

    /// Ends an offer that nobody finished in time.
    pub(crate) fn expire_draw(&mut self, events: &mut Vec<Event>) {
        let late = |draw: &Draw| self.now.tick > draw.until;
        if self.now.draw.as_ref().is_some_and(late) {
            self.close_draw(true, events);
        }
    }
}
