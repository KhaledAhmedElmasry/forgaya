use std::path::PathBuf;

use forgaya_actions::{MatchProgress, SearchHit};
use forgaya_core::{EpisodePlace, TitleKey, TitleKind};
use serde::{Deserialize, Serialize};

use super::playing::PlaceMessage;

/// How the screens say which title they mean.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMessage {
    kind: TitleKindMessage,
    name: String,
    year: Option<u16>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TitleKindMessage {
    Movie,
    Series,
}

/// A title of TMDB that the viewer can pick.
#[derive(Debug, Serialize)]
pub struct HitMessage {
    pub id: u32,
    pub title: String,
    pub year: Option<u16>,
    pub poster: Option<PathBuf>,
}

/// What happens in one episode.
#[derive(Debug, Serialize)]
pub struct OverviewMessage {
    #[serde(flatten)]
    place: PlaceMessage,
    overview: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchProgressMessage {
    done: usize,
    total: usize,
}

impl From<TitleKey> for KeyMessage {
    fn from(key: TitleKey) -> Self {
        Self {
            kind: match key.kind {
                TitleKind::Movie => TitleKindMessage::Movie,
                TitleKind::Series => TitleKindMessage::Series,
            },
            name: key.name,
            year: key.year,
        }
    }
}

impl From<&KeyMessage> for TitleKey {
    fn from(key: &KeyMessage) -> Self {
        Self {
            kind: key.kind.into(),
            name: key.name.clone(),
            year: key.year,
        }
    }
}

impl From<TitleKindMessage> for TitleKind {
    fn from(kind: TitleKindMessage) -> Self {
        match kind {
            TitleKindMessage::Movie => Self::Movie,
            TitleKindMessage::Series => Self::Series,
        }
    }
}

impl HitMessage {
    pub fn new(hit: SearchHit, poster: Option<PathBuf>) -> Self {
        Self {
            id: hit.candidate.id,
            title: hit.candidate.title,
            year: hit.candidate.year,
            poster,
        }
    }
}

impl From<(EpisodePlace, String)> for OverviewMessage {
    fn from((place, overview): (EpisodePlace, String)) -> Self {
        Self {
            place: place.into(),
            overview,
        }
    }
}

impl From<MatchProgress> for MatchProgressMessage {
    fn from(progress: MatchProgress) -> Self {
        Self {
            done: progress.done,
            total: progress.total,
        }
    }
}
