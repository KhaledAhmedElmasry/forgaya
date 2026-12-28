//! The TrackIt part of Forgaya: an account, and what was watched in it.
//!
//! It talks only to TrackIt's website, by the calls in `docs/trackit.md`. The password and
//! the sign-in are sent there and nowhere else, and are never in an error or in a log.

mod answers;
mod changes;
mod client;

pub use client::{ADDRESS, TrackIt};
