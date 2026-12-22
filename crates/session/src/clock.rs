//! The turn timer (9.18, 13.26). It holds time left, never a time of day.

use serde::{Deserialize, Serialize};
use sim::State;
use view::message::Timer;

/// The longest wait for a player's playback with more than one device (12.35).
const PLAYBACK: u32 = 20_000;
/// The longest pause for one sighting or contact.
const PAUSE: u32 = 5_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TurnClock {
    /// `None` with the timer off.
    pub left: Option<u32>,
    pub stage: Stage,
    /// Pause time the last orders brought and the player has not used.
    pub pause_left: u32,
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stage {
    /// The player still watches what happened before, with this much of the limit left.
    Playback(u32),
    Running,
}

impl TurnClock {
    /// A full clock for the open group.
    pub fn for_group(state: &State, timer: Option<Timer>) -> Option<Self> {
        state.open_group()?;
        Some(Self {
            left: timer.map(|timer| timer.milliseconds(state.members().count())),
            stage: Stage::Playback(PLAYBACK),
            pause_left: 0,
            paused: false,
        })
    }

    pub fn running(&self) -> bool {
        self.left.is_some() && self.stage == Stage::Running && !self.paused
    }

    pub fn allow_pauses(&mut self, count: u32) {
        self.pause_left = count * PAUSE;
        self.paused = false;
    }

    /// Whether anything changed.
    pub fn pause(&mut self, on: bool) -> bool {
        let on = on && self.pause_left > 0;
        std::mem::replace(&mut self.paused, on) != on
    }

    /// Whether the time ran out. A client cannot stretch playback or pauses past their limits.
    pub fn pass(&mut self, mut time: u32, limit_playback: bool) -> bool {
        if let Stage::Playback(left) = &mut self.stage {
            if !limit_playback {
                return false;
            }
            let used = time.min(*left);
            *left -= used;
            if *left > 0 {
                return false;
            }
            time -= used;
            self.stage = Stage::Running;
        }
        if self.paused {
            let used = time.min(self.pause_left);
            self.pause_left -= used;
            time -= used;
            if self.pause_left > 0 {
                return false;
            }
            self.paused = false;
        }
        match &mut self.left {
            Some(left) => {
                *left = left.saturating_sub(time);
                *left == 0
            }
            None => false,
        }
    }

    pub fn next_change(&self, limit_playback: bool) -> Option<u32> {
        match self.stage {
            Stage::Playback(left) => limit_playback.then_some(left),
            Stage::Running if self.paused => Some(self.pause_left),
            Stage::Running => self.left,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock() -> TurnClock {
        TurnClock {
            left: Some(60_000),
            stage: Stage::Playback(PLAYBACK),
            pause_left: 0,
            paused: false,
        }
    }

    #[test]
    fn presets_count_every_member() {
        assert_eq!(Timer::STANDARD.milliseconds(1), 60_000);
        assert_eq!(Timer::FAST.milliseconds(3), 60_000);
        assert_eq!(Timer::SLOW.milliseconds(2), 180_000);
    }

    #[test]
    fn playback_delays_the_timer_for_20_seconds_at_most_online() {
        let mut online = clock();
        assert!(!online.pass(19_999, true));
        assert_eq!((online.left, online.running()), (Some(60_000), false));
        // The rest of one long wait counts against the turn.
        assert!(!online.pass(10_001, true));
        assert_eq!((online.left, online.running()), (Some(50_000), true));
        let mut shared = clock();
        assert!(!shared.pass(u32::MAX, false));
        assert_eq!(shared.left, Some(60_000));
    }

    #[test]
    fn pauses_last_five_seconds_for_each_sighting_and_no_longer() {
        let mut clock = clock();
        clock.stage = Stage::Running;
        assert!(!clock.pause(true), "nothing was sighted");
        clock.allow_pauses(2);
        assert!(clock.pause(true));
        clock.pass(4_000, true);
        assert!(clock.pause(false));
        clock.pass(1_000, true);
        assert_eq!(clock.left, Some(59_000));
        assert!(clock.pause(true));
        clock.pass(7_000, true);
        assert_eq!((clock.left, clock.paused), (Some(58_000), false));
        assert!(!clock.pause(true), "all pause time is used");
        assert!(clock.pass(58_000, true));
    }
}
