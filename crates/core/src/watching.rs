//! What the viewer has watched, and where they stopped.

use std::collections::HashMap;

use crate::{PlaybackPosition, Series, TitleKey};

/// An episode, by its season and by the first number that its file has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EpisodePlace {
    pub season: u16,
    pub episode: u16,
}

/// One thing to watch: a movie, or an episode of a series. It is made from names, so
/// what was watched stays known when a file moves, or goes and comes back.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VideoKey {
    pub title: TitleKey,
    /// It is `None` for a movie.
    pub episode: Option<EpisodePlace>,
}

/// How far the viewer is with one video.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Watch {
    /// It was finished once, or marked by hand. Watching it again changes nothing.
    pub watched: bool,
    /// Where to go on. It is `None` before the start and after the end.
    pub position: Option<PlaybackPosition>,
    /// The copy that was played last, as the path of its file.
    pub version: Option<String>,
    /// Seconds since 1970. It is 0 for what was never touched.
    pub changed_at: i64,
}

/// Everything that is known about what the viewer watched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Progress {
    pub videos: HashMap<VideoKey, Watch>,
}

impl Progress {
    #[must_use]
    pub fn about(&self, video: &VideoKey) -> Watch {
        self.videos.get(video).cloned().unwrap_or_default()
    }
}

/// The episode that Continue plays. It is `None` when nothing is left to watch.
#[must_use]
pub fn next_episode(_series: &Series, _progress: &Progress) -> Option<EpisodePlace> {
    None
}
