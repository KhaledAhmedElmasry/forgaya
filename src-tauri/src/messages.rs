//! What Rust and the screens say to each other. The same shapes are written in
//! TypeScript in `src/shared/bridge/library.ts`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use forgaya_actions::{
    CatalogError, CheckLibraryError, ChooseFoldersError, FolderError, LibraryCheck, LibraryFolders,
    MatchError, MatchProgress, PosterError, SearchHit, StoreError, VaultError,
};
use forgaya_core::{
    CollectionPart, Episode, KnownMovie, KnownTitle, MatchState, MovieCard, MovieSet, Season,
    Series, TitleKey, TitleKind, Unclear, UnclearReason,
};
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
    pub folders: FoldersMessage,
    pub movies: Vec<MovieCardMessage>,
    pub series: Vec<SeriesMessage>,
    pub unclear: Vec<UnclearMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MovieCardMessage {
    Movie(MovieMessage),
    Set(SetMessage),
}

#[derive(Debug, Serialize)]
pub struct MovieMessage {
    #[serde(flatten)]
    title: TitleMessage,
    /// Its first file, which no other movie has.
    path: String,
}

#[derive(Debug, Serialize)]
pub struct SetMessage {
    /// Tells the sets apart.
    id: String,
    name: String,
    poster: Option<PathBuf>,
    movies: Vec<MovieMessage>,
    /// The parts that the viewer does not have.
    missing: Vec<PartMessage>,
}

#[derive(Debug, Serialize)]
struct PartMessage {
    title: String,
    year: Option<u16>,
    poster: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct SeriesMessage {
    #[serde(flatten)]
    title: TitleMessage,
    seasons: Vec<SeasonMessage>,
}

/// A movie or a series of the viewer, by its real name if that is known.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleMessage {
    key: KeyMessage,
    title: String,
    year: Option<u16>,
    /// The file of its poster on this computer.
    poster: Option<PathBuf>,
    state: &'static str,
    /// The name as it is in the files.
    file_title: String,
}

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

#[derive(Debug, Clone, Serialize)]
pub struct MatchProgressMessage {
    done: usize,
    total: usize,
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
pub struct UnclearMessage {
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
    NoKey,
    KeyRefused,
    KeyStoreUnusable { details: String },
    TmdbUnreachable,
    TmdbStrange { details: String },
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

impl From<&LibraryFolders> for FoldersMessage {
    fn from(folders: &LibraryFolders) -> Self {
        Self {
            main: folders.main.display().to_string(),
            movies: folders.movies.clone(),
            series: folders.series.clone(),
        }
    }
}

/// Where the poster with this name of TMDB is on this computer.
pub fn poster_in(posters: &Path, name: Option<&String>) -> Option<PathBuf> {
    name.map(|name| posters.join(name.trim_start_matches('/')))
}

impl MovieCardMessage {
    pub fn new(card: MovieCard, posters: &Path) -> Self {
        match card {
            MovieCard::Movie(movie) => Self::Movie(MovieMessage::new(movie, posters)),
            MovieCard::Set(set) => Self::Set(SetMessage::new(set, posters)),
        }
    }
}

impl MovieMessage {
    fn new(KnownMovie { movie, known }: KnownMovie, posters: &Path) -> Self {
        Self {
            title: TitleMessage::new((&movie).into(), movie.title, movie.year, known, posters),
            path: movie
                .versions
                .into_iter()
                .next()
                .map_or_default(|version| version.path),
        }
    }
}

impl SetMessage {
    fn new(set: MovieSet, posters: &Path) -> Self {
        Self {
            id: match set.collection {
                Some(id) => format!("tmdb {id}"),
                None => format!("folder {}", set.name),
            },
            poster: poster_in(posters, set.poster.as_ref()),
            name: set.name,
            movies: set
                .movies
                .into_iter()
                .map(|movie| MovieMessage::new(movie, posters))
                .collect(),
            missing: set
                .missing
                .into_iter()
                .map(|part| PartMessage::new(part, posters))
                .collect(),
        }
    }
}

impl PartMessage {
    fn new(part: CollectionPart, posters: &Path) -> Self {
        Self {
            year: part.year(),
            poster: poster_in(posters, part.poster.as_ref()),
            title: part.title,
        }
    }
}

impl SeriesMessage {
    pub fn new(series: Series, known: KnownTitle, posters: &Path) -> Self {
        Self {
            seasons: series.seasons.iter().map(SeasonMessage::from).collect(),
            title: TitleMessage::new((&series).into(), series.title, series.year, known, posters),
        }
    }

    pub fn title(&self) -> &str {
        &self.title.title
    }
}

impl TitleMessage {
    fn new(
        key: TitleKey,
        file_title: String,
        file_year: Option<u16>,
        known: KnownTitle,
        posters: &Path,
    ) -> Self {
        let about = known.about.as_ref();
        Self {
            key: key.into(),
            title: about.map_or_else(|| file_title.clone(), |about| about.title.clone()),
            year: about.and_then(|about| about.year).or(file_year),
            poster: poster_in(posters, about.and_then(|about| about.poster.as_ref())),
            state: match known.state {
                MatchState::Waiting => "waiting",
                MatchState::Sure => "sure",
                MatchState::Picked => "picked",
                MatchState::Unsure => "unsure",
                MatchState::NotFound => "notFound",
                MatchState::Kept => "kept",
            },
            file_title,
        }
    }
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

impl From<MatchProgress> for MatchProgressMessage {
    fn from(progress: MatchProgress) -> Self {
        Self {
            done: progress.done,
            total: progress.total,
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

impl From<CatalogError> for Problem {
    fn from(error: CatalogError) -> Self {
        match error {
            CatalogError::KeyRefused => Self::KeyRefused,
            CatalogError::Unreachable | CatalogError::Stopped => Self::TmdbUnreachable,
            CatalogError::Gone | CatalogError::Strange(_) => Self::TmdbStrange {
                details: error.to_string(),
            },
        }
    }
}

impl From<PosterError> for Problem {
    fn from(error: PosterError) -> Self {
        Self::SavedDataUnusable {
            details: error.to_string(),
        }
    }
}

impl From<MatchError> for Problem {
    fn from(error: MatchError) -> Self {
        match error {
            MatchError::Catalog(error) => error.into(),
            MatchError::Store(error) => error.into(),
            MatchError::Poster(error) => error.into(),
        }
    }
}

impl From<VaultError> for Problem {
    fn from(error: VaultError) -> Self {
        Self::KeyStoreUnusable {
            details: error.to_string(),
        }
    }
}
