//! The true match state (13.5–13.14). Given a state and a command it returns events, and nothing
//! else affects it.
//!
//! `no_std` removes the system's hash maps, clocks, threads and randomness.
//! `build.rs` also refuses floating point, see `checks/banned.rs`.
//!
//! Stage 1 has HQs, Infantry and Tanks on open, level ground. Occupation and capture come with
//! stage 2, terrain and overwatch with stage 4, and money, orders and recovery with stage 5a.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod act;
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
pub use state::{Actor, Known, Member, State};
pub use turn::priority;
