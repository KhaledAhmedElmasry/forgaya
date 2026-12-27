use forgaya_actions::WantedVideo;
use forgaya_core::{EpisodePlace, PlaybackPosition, VideoKey, Watch};
use serde::{Deserialize, Serialize};

use super::{KeyMessage, Problem};

/// The place of an episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceMessage {
    pub season: u16,
    pub episode: u16,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchMessage {
    watched: bool,
    position: Option<PositionMessage>,
    /// The copy that was played last.
    version: Option<String>,
    /// Seconds since 1970, or 0 for what was never touched.
    changed_at: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PositionMessage {
    seconds: u64,
    length: u64,
}

/// How the screens say which movie or episode they mean.
#[derive(Debug, Deserialize)]
pub struct VideoKeyMessage {
    title: KeyMessage,
    episode: Option<PlaceMessage>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayRequestMessage {
    video: VideoKeyMessage,
    version: Option<String>,
    pub from_start: bool,
}

/// What VLC does with a video. The last one is `Closed` or `Failed`.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PlayEventMessage {
    At {
        position: PositionMessage,
    },
    NoLength,
    Closed {
        is_finished: bool,
        next: Option<PlaceMessage>,
    },
    Failed {
        problem: Problem,
    },
}

impl From<&VideoKeyMessage> for VideoKey {
    fn from(video: &VideoKeyMessage) -> Self {
        Self {
            title: (&video.title).into(),
            episode: video.episode.map(|place| EpisodePlace {
                season: place.season,
                episode: place.episode,
            }),
        }
    }
}

impl From<&PlayRequestMessage> for WantedVideo {
    fn from(request: &PlayRequestMessage) -> Self {
        Self {
            video: (&request.video).into(),
            version: request.version.clone(),
        }
    }
}

impl From<PlaybackPosition> for PositionMessage {
    fn from(position: PlaybackPosition) -> Self {
        Self {
            seconds: position.elapsed().as_secs(),
            length: position.length().as_secs(),
        }
    }
}

impl From<Watch> for WatchMessage {
    fn from(watch: Watch) -> Self {
        Self {
            watched: watch.watched,
            position: watch.position.map(PositionMessage::from),
            version: watch.version,
            changed_at: watch.changed_at,
        }
    }
}

impl From<EpisodePlace> for PlaceMessage {
    fn from(place: EpisodePlace) -> Self {
        Self {
            season: place.season,
            episode: place.episode,
        }
    }
}
