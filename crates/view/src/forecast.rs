//! The frozen forecast. It is replaced only when an activation the viewer sees begins, and between
//! those a visible change touches only its own entry.

use alloc::vec::Vec;
use core::cmp::Reverse;
use serde::{Deserialize, Serialize};

use rules::command::{Handle, PlayerId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub actor: Handle,
    pub owner: PlayerId,
    pub remaining: u32,
    pub speed: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forecast {
    /// From next to later.
    pub entries: Vec<Entry>,
    /// Your own suspended buildings with the ticks each has left. They are not on the timeline.
    pub frozen: Vec<(Handle, u32)>,
    /// With a tick limit, frozen like the countdowns.
    pub ticks_left: Option<u32>,
}

impl Forecast {
    /// Adds an actor that came into sight and leaves every other entry as it is.
    pub fn insert(&mut self, entry: Entry) {
        self.remove(entry.actor);
        let key = |entry: &Entry| (entry.remaining, Reverse(entry.speed));
        let later = self
            .entries
            .iter()
            .position(|other| key(other) > key(&entry));
        self.entries
            .insert(later.unwrap_or(self.entries.len()), entry);
    }

    pub fn remove(&mut self, actor: Handle) {
        self.entries.retain(|entry| entry.actor != actor);
    }

    /// Entries that would act together, as far as the viewer can tell.
    pub fn stacks(&self) -> impl Iterator<Item = &[Entry]> {
        self.entries
            .chunk_by(|a, b| (a.remaining, a.owner) == (b.remaining, b.owner))
    }
}
