use forgaya_core::{EpisodePlace, Watch};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Serialize)]
pub struct PositionMessage {
    seconds: u64,
    length: u64,
}

impl From<Watch> for WatchMessage {
    fn from(watch: Watch) -> Self {
        Self {
            watched: watch.watched,
            position: watch.position.map(|position| PositionMessage {
                seconds: position.elapsed().as_secs(),
                length: position.length().as_secs(),
            }),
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
