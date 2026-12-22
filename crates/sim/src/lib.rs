//! The true match state. Empty until stage 1.
//!
//! `no_std` removes the system's hash maps, clocks, threads and randomness.
//! `build.rs` also refuses floating point, see `checks/banned.rs`.
#![no_std]
#![forbid(unsafe_code)]
