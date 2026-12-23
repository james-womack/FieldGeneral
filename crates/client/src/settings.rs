//! What this computer remembers between matches. Losing it only costs a few presses.

use std::{fs, io, path::Path};

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use session::new_seed;
use view::message::{Color, Timer};

use crate::sound::Channel;

/// How quickly events are shown that need no input (12.34).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    #[default]
    Normal,
    Fast,
    /// Only the results, each marked on its tile.
    Instant,
}

impl Speed {
    pub fn next(self) -> Self {
        match self {
            Self::Normal => Self::Fast,
            Self::Fast => Self::Instant,
            Self::Instant => Self::Normal,
        }
    }

    pub fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.,
            Self::Fast | Self::Instant => 3.,
        }
    }
}

/// The turn timer as chosen in the lobby (9.18).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pace {
    Fast,
    #[default]
    Standard,
    Slow,
    Custom,
    Off,
}

impl Pace {
    pub fn next(self) -> Self {
        match self {
            Self::Fast => Self::Standard,
            Self::Standard => Self::Slow,
            Self::Slow => Self::Custom,
            Self::Custom => Self::Off,
            Self::Off => Self::Fast,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Resource, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub speed: Speed,
    /// In percent, apart from the board (12.41).
    pub text_size: u32,
    pub fullscreen: bool,
    /// Whether the timeline shows pictures of units beside their names.
    pub portraits: bool,
    /// Whether the map behind the menus scrolls. Without it everything there stands still.
    pub moving_menu: bool,
    /// Whether the board is out of focus behind a menu during a match.
    pub blur: bool,
    /// Whether the pointer moves the map at the edge of the window.
    pub edge_scroll: bool,
    /// Whether explosions shake the picture (12.42).
    pub shake: bool,
    /// In percent, in the order of `Channel::ALL` (12.55).
    pub volumes: [u32; 7],
    /// Whether opponents on one device hear everything (12.56).
    pub headphones: bool,
    /// One for each player on a shared device. The first is also this player's name on a network.
    pub names: Vec<String>,
    /// Every color once, those of the players first.
    pub colors: Vec<Color>,
    /// How many play on a shared device, as far as the map has seats.
    pub players: usize,
    /// Whether the match draws who gets which seat (10.16).
    pub draw_seats: bool,
    pub pace: Pace,
    pub custom: Timer,
    pub tick_limit: Option<u32>,
    /// What every player starts with.
    pub money: u32,
    pub address: String,
    /// Proves to the host at `address` that this is the same player as before.
    pub key: Option<(String, [u8; 16])>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: Speed::Normal,
            text_size: 100,
            fullscreen: false,
            portraits: true,
            moving_menu: true,
            blur: true,
            edge_scroll: true,
            shake: true,
            volumes: [80, 55, 50, 80, 85, 75, 65],
            headphones: false,
            names: (1..=Color::ALL.len())
                .map(|it| format!("Player {it}"))
                .collect(),
            colors: Color::ALL.into(),
            players: 2,
            draw_seats: false,
            pace: Pace::Standard,
            custom: Timer::STANDARD,
            tick_limit: None,
            money: 800,
            address: String::new(),
            key: None,
        }
    }
}

const FILE: &str = "settings.ron";

impl Settings {
    /// Anything unreadable gives the usual settings.
    pub fn load(folder: &Path) -> Self {
        let text = fs::read_to_string(folder.join(FILE)).unwrap_or_default();
        let mut found: Self = ron::from_str(&text).unwrap_or_default();
        found.text_size = found.text_size.clamp(80, 200);
        found.volumes = found.volumes.map(|volume| volume.min(100));
        let usual = Self::default();
        let mut colors = found.colors.clone();
        colors.sort_by_key(|&color| color as usize);
        if colors != usual.colors {
            found.colors = usual.colors;
        }
        if found.names.len() != usual.names.len() {
            found.names = usual.names;
        }
        found.players = found.players.clamp(2, found.names.len());
        found
    }

    /// Whoever had this color gets the other one.
    pub fn give(&mut self, player: usize, color: Color) {
        let had = self.colors.iter().position(|&it| it == color);
        self.colors
            .swap(player, had.expect("every color is there once"));
    }

    /// The next color that none of the first players has. If all have one, two of them swap.
    pub fn next_color(&mut self, player: usize, players: usize) {
        let now = self.colors[player] as usize;
        let after = (1..Color::ALL.len()).map(|step| Color::ALL[(now + step) % Color::ALL.len()]);
        let mut free = after
            .clone()
            .filter(|it| !self.colors[..players].contains(it));
        let next = free.next().or_else(|| after.clone().next());
        self.give(player, next.expect("there are other colors"));
    }

    pub fn volume(&self, channel: Channel) -> u32 {
        self.volumes[channel as usize]
    }

    pub fn set_volume(&mut self, channel: Channel, percent: u32) {
        self.volumes[channel as usize] = percent.min(100);
    }

    pub fn save(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        let text = ron::to_string(self).map_err(io::Error::other)?;
        let new = folder.join("settings.new");
        fs::write(&new, text)?;
        fs::rename(new, folder.join(FILE))
    }

    pub fn timer(&self) -> Option<Timer> {
        match self.pace {
            Pace::Fast => Some(Timer::FAST),
            Pace::Standard => Some(Timer::STANDARD),
            Pace::Slow => Some(Timer::SLOW),
            Pace::Custom => Some(self.custom),
            Pace::Off => None,
        }
    }

    /// The same key for the same address, so a restarted game can go on. Another host gets another
    /// key, since it could otherwise use this one to pose as the player.
    pub fn key(&mut self) -> [u8; 16] {
        if let Some((address, key)) = &self.key
            && *address == self.address
        {
            return *key;
        }
        let key = *new_seed().first_chunk().expect("a seed is longer");
        self.key = Some((self.address.clone(), key));
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_never_share_a_color() {
        let mut settings = Settings::default();
        settings.next_color(0, 2);
        assert_eq!(settings.colors[..2], [Color::Green, Color::Red]);
        for _ in 0..20 {
            settings.next_color(3, 8);
            let mut all = settings.colors.clone();
            all.sort_by_key(|&color| color as usize);
            assert_eq!(all, Color::ALL);
        }
    }

    #[test]
    fn settings_come_back_and_damaged_ones_do_no_harm() {
        let folder = std::env::temp_dir().join(format!("field-general-{}", session::new_name()));
        assert_eq!(Settings::load(&folder), Settings::default());
        let mut settings = Settings {
            speed: Speed::Fast,
            address: "192.168.1.20".into(),
            tick_limit: Some(480),
            ..Settings::default()
        };
        let key = settings.key();
        assert_eq!(settings.key(), key);
        settings.save(&folder).unwrap();
        assert_eq!(Settings::load(&folder), settings);
        settings.address = "192.168.1.21".into();
        assert_ne!(settings.key(), key);
        fs::write(folder.join(FILE), "(speed: Warp)").unwrap();
        assert_eq!(Settings::load(&folder), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
