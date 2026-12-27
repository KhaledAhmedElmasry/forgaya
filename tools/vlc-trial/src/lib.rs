//! The three checks of the VLC trial, apart from the window they run in.

mod report;
mod trial;

pub use report::{Check, Outcome, Report};
pub use trial::{Timing, run};
