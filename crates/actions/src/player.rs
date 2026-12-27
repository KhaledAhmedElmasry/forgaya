use std::path::PathBuf;
use std::time::Duration;

use forgaya_core::PlaybackPosition;

/// A video to open, and where to start it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlayRequest {
    pub video: PathBuf,
    pub start_at: Duration,
    /// The player shows the first one, and offers the others.
    pub subtitles: Vec<PathBuf>,
}

/// What an open player is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStatus {
    /// The player is open but does not say where it is in the video. It may still be
    /// opening it, or the viewer may have opened another file in it.
    Loading,
    /// The player is at this position, playing or paused.
    At(PlaybackPosition),
    /// The player plays the video but can not say how long it is.
    NoLength,
    /// The player was closed.
    Closed,
}

#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    #[error("the player could not be started: {0}")]
    CouldNotStart(#[source] std::io::Error),
    #[error("the player closed before it opened the video ({0})")]
    ClosedEarly(String),
    #[error("Forgaya lost contact with the player: {0}")]
    LostContact(#[source] std::io::Error),
    #[error("the player gave an answer Forgaya does not understand: {0}")]
    UnexpectedAnswer(String),
}

/// An app that can play a video, such as VLC.
pub trait Player {
    fn open(&self, request: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError>;
}

/// One open video in a player.
pub trait PlayerSession {
    /// An error is about this one look, and the next one may be fine again. Only
    /// [`PlayerError::ClosedEarly`] is the end.
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError>;

    /// Whether it closed almost as soon as it was open, as when the place to start at is
    /// past the end of the video. A viewer is not so quick.
    fn closed_at_once(&self) -> bool;

    fn close(&mut self) -> Result<(), PlayerError>;
}
