use std::path::PathBuf;
use std::time::Duration;

use forgaya_core::PlaybackPosition;

/// A video to open, and where to start it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayRequest {
    pub video: PathBuf,
    pub start_at: Duration,
}

/// What an open player is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStatus {
    /// The player is open but has not said where it is in the video.
    Loading,
    /// The player is at this position, playing or paused.
    At(PlaybackPosition),
    /// The player was closed.
    Closed,
}

#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    #[error("the player could not be started: {0}")]
    CouldNotStart(#[source] std::io::Error),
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
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError>;
    fn close(&mut self) -> Result<(), PlayerError>;
}
