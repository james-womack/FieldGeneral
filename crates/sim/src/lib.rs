//! The true match state (13.5–13.14). Given a state and a command it returns events, and nothing
//! else affects it.
//!
//! `no_std` removes the system's hash maps, clocks, threads and randomness.
//! `build.rs` also refuses floating point, see `checks/banned.rs`.
//!
//! Elevation, bridges and overwatch come with stage 4, teams with stage 5b.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod act;
mod ending;
mod event;
mod fingerprint;
mod production;
mod setup;
mod sight;
mod state;
mod transport;
mod turn;
mod undo;
mod work;

pub use event::*;
pub use fingerprint::Fingerprint;
pub use setup::{Seat, Setup, StartError};
pub use state::{Actor, Known, Ledger, Member, Now, Progress, Slot, State};
pub use turn::priority;
