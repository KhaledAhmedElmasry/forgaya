//! The TrackIt part of Forgaya: an account, and what was watched in it.
//!
//! It talks only to TrackIt's website, by the calls in `docs/trackit.md`. The sign-in
//! is sent there and nowhere else, and is never in an error or in a log. The password for it is
//! typed on the website, and never comes here.

mod answers;
pub mod browser;
mod changes;
mod client;

pub use client::{ADDRESS, TrackIt};
