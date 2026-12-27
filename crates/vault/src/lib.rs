//! The password store of Windows, where Forgaya keeps the viewer's TMDB
//! key and their sign-in to TrackIt.
//!
//! What is in it can be read by programs of the same Windows user, and by nobody
//! else. It is never in a file of Forgaya.

#[cfg(not(windows))]
mod elsewhere;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use elsewhere::SystemVault;
#[cfg(windows)]
pub use windows::SystemVault;
