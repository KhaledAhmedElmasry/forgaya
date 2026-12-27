//! The TMDB part of Forgaya: names, posters and sets of movies and series.
//!
//! Every viewer uses their own key. It is sent to TMDB and nowhere else, and it
//! is never in an error or in a log.

mod answers;
mod client;
mod key;
mod pace;

pub use client::{Addresses, Tmdb};
pub use key::TmdbKey;
