//! What Rust and the screens say to each other. The same shapes are written in
//! TypeScript in `src/shared/bridge/library.ts`.

use std::path::PathBuf;
use std::time::Duration;

use forgaya_actions::{
    CheckLibraryError, ChooseFoldersError, FolderError, LibraryCheck, LibraryFolders, StoreError,
};
use forgaya_core::{Episode, Library, Movie, Season, Series, Unclear, UnclearReason};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldersMessage {
    pub main: String,
    pub movies: String,
    pub series: String,
}

#[derive(Debug, Serialize)]
pub struct PickedFolderMessage {
    pub path: String,
    pub subfolders: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LibraryMessage {
    folders: FoldersMessage,
    movies: Vec<MovieMessage>,
    series: Vec<SeriesMessage>,
    unclear: Vec<UnclearMessage>,
}

#[derive(Debug, Serialize)]
struct MovieMessage {
    /// Its first file, which no other movie has.
    path: String,
    title: String,
    year: Option<u16>,
    collection: Option<String>,
}

#[derive(Debug, Serialize)]
struct SeriesMessage {
    title: String,
    year: Option<u16>,
    seasons: Vec<SeasonMessage>,
}

#[derive(Debug, Serialize)]
struct SeasonMessage {
    number: u16,
    episodes: Vec<EpisodeMessage>,
    /// How many zips it is in, when it is there only as zips.
    zips: usize,
}

#[derive(Debug, Serialize)]
struct EpisodeMessage {
    first: u16,
    last: u16,
}

#[derive(Debug, Serialize)]
struct UnclearMessage {
    path: String,
    reason: &'static str,
}

#[derive(Debug, Serialize)]
pub struct CheckMessage {
    added: usize,
    changed: usize,
    removed: usize,
    unreadable: Vec<String>,
    milliseconds: u64,
}

/// What went wrong, for the screens to put in words.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    FolderMissing { path: String },
    FolderUnreadable { path: String },
    SameFolder,
    NoFolders,
    SavedDataUnusable { details: String },
}

impl From<&FoldersMessage> for LibraryFolders {
    fn from(message: &FoldersMessage) -> Self {
        Self {
            main: PathBuf::from(&message.main),
            movies: message.movies.clone(),
            series: message.series.clone(),
        }
    }
}

impl LibraryMessage {
    pub fn new(folders: &LibraryFolders, library: Library) -> Self {
        Self {
            folders: FoldersMessage {
                main: folders.main.display().to_string(),
                movies: folders.movies.clone(),
                series: folders.series.clone(),
            },
            movies: library.movies.into_iter().map(MovieMessage::from).collect(),
            series: library
                .series
                .into_iter()
                .map(SeriesMessage::from)
                .collect(),
            unclear: library
                .unclear
                .into_iter()
                .map(UnclearMessage::from)
                .collect(),
        }
    }
}

impl From<Movie> for MovieMessage {
    fn from(movie: Movie) -> Self {
        Self {
            path: movie
                .versions
                .into_iter()
                .next()
                .map_or_default(|version| version.path),
            title: movie.title,
            year: movie.year,
            collection: movie.collection,
        }
    }
}

impl From<Series> for SeriesMessage {
    fn from(series: Series) -> Self {
        Self {
            title: series.title,
            year: series.year,
            seasons: series.seasons.iter().map(SeasonMessage::from).collect(),
        }
    }
}

impl From<&Season> for SeasonMessage {
    fn from(season: &Season) -> Self {
        Self {
            number: season.number,
            episodes: season.episodes.iter().map(EpisodeMessage::from).collect(),
            zips: season.zips.len(),
        }
    }
}

impl From<&Episode> for EpisodeMessage {
    fn from(episode: &Episode) -> Self {
        Self {
            first: episode.first,
            last: episode.last,
        }
    }
}

impl From<Unclear> for UnclearMessage {
    fn from(unclear: Unclear) -> Self {
        Self {
            path: unclear.path,
            reason: match unclear.reason {
                UnclearReason::NoTitle => "noTitle",
                UnclearReason::BesideMovie => "besideMovie",
                UnclearReason::NoEpisode => "noEpisode",
                UnclearReason::NoSeason => "noSeason",
                UnclearReason::Disc => "disc",
                UnclearReason::Zipped => "zipped",
            },
        }
    }
}

impl CheckMessage {
    pub fn new(check: LibraryCheck, took: Duration) -> Self {
        Self {
            added: check.added,
            changed: check.changed,
            removed: check.removed,
            unreadable: check.unreadable,
            milliseconds: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        }
    }
}

impl From<StoreError> for Problem {
    fn from(error: StoreError) -> Self {
        Self::SavedDataUnusable {
            details: error.to_string(),
        }
    }
}

impl From<FolderError> for Problem {
    fn from(error: FolderError) -> Self {
        match error {
            FolderError::Missing(path) => Self::FolderMissing {
                path: path.display().to_string(),
            },
            FolderError::Unreadable(path) => Self::FolderUnreadable {
                path: path.display().to_string(),
            },
        }
    }
}

impl From<ChooseFoldersError> for Problem {
    fn from(error: ChooseFoldersError) -> Self {
        match error {
            ChooseFoldersError::SameFolder => Self::SameFolder,
            ChooseFoldersError::Folder(error) => error.into(),
            ChooseFoldersError::Store(error) => error.into(),
        }
    }
}

impl From<CheckLibraryError> for Problem {
    fn from(error: CheckLibraryError) -> Self {
        match error {
            CheckLibraryError::NoFolders => Self::NoFolders,
            CheckLibraryError::Folder(error) => error.into(),
            CheckLibraryError::Store(error) => error.into(),
        }
    }
}
