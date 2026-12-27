//! The rules of Forgaya.
//!
//! Nothing in this crate knows about VLC, TMDB, TrackIt, SQLite or Tauri. It
//! also never touches a disk: it is given the names of files and sorts them.

mod library;
mod names;
mod playback;

pub use library::{
    Episode, FileKind, FoundFile, Library, Movie, Season, Series, Unclear, UnclearReason,
    VideoFile, sort_library,
};
pub use playback::PlaybackPosition;
