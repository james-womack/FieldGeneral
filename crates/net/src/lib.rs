//! Simple LAN play for testing: one computer hosts and others connect to its address.
//!
//! Nothing is encrypted, so use it only on a network you trust. Internet play comes with stage 6b
//! and replaces this. This crate cannot name the true match state, so it can only pass on what the
//! session already allowed.
#![forbid(unsafe_code)]

mod guest;
mod host;
mod link;

pub use guest::{Guest, JoinError, Lost};
pub use host::{Host, HostEvent};
pub use link::GuestId;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use view::message::{FromDevice, ToDevice};

/// Both computers need the same version. Raise it with every change to a message.
pub const PROTOCOL: u32 = 3;
/// The usual port. The host may pick another.
pub const PORT: u16 = 47_620;
/// Characters in a player's name.
pub const NAME_LENGTH: usize = 24;

/// Proves that a returning player is the same one. Made by the guest and shown to nobody else.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key(pub [u8; 16]);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(hidden)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub name: String,
    pub key: Key,
}

/// Why a host turns someone away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    OtherVersion,
    BadName,
    Full,
    /// The match has begun, and this is not one of its players.
    Started,
}

/// What the host sends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToGuest {
    Device(ToDevice),
    Refused(Refusal),
    /// The map chosen in the lobby, as the text of its file, counted from 1. The guest trusts
    /// nothing in it and answers with [`ToHost::MapFine`] once its own checks pass.
    Map {
        number: u32,
        file: String,
    },
    /// The names of everyone in the lobby, the host first.
    People(Vec<String>),
}

/// What a guest sends after its greeting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToHost {
    Device(FromDevice),
    MapFine(u32),
}

/// Plain text of a sensible length, since it comes from another computer.
pub fn name_is_fine(name: &str) -> bool {
    let length = name.chars().count();
    (1..=NAME_LENGTH).contains(&length)
        && name.trim() == name
        && !name.chars().any(char::is_control)
}

fn write<T: Serialize>(message: &T) -> Vec<u8> {
    postcard::to_allocvec(message).expect("plain values can always be written")
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    let (value, rest) = postcard::take_from_bytes(bytes).ok()?;
    rest.is_empty().then_some(value)
}
