//! The true match state (13.5–13.14). Given a state and a command it returns events, and nothing
//! else affects it.
//!
//! `no_std` removes the system's hash maps, clocks, threads and randomness.
//! `build.rs` also refuses floating point, see `checks/banned.rs`.
//!
//! So far there are HQs, Infantry and Tanks on open, level ground. Terrain and overwatch come with
//! stage 4, and money, orders and recovery with stage 5a.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod act;
mod building;
mod event;
mod fingerprint;
mod setup;
mod sight;
mod state;
mod turn;
mod undo;

pub use event::*;
pub use fingerprint::Fingerprint;
pub use setup::{Seat, Setup, StartError};
pub use state::{Actor, Known, Member, Now, State};
pub use turn::priority;
