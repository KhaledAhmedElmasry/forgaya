//! The library of this app: the viewer's real folders, and what is saved about them.

mod playing;
mod titles;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError, RwLock};
use std::time::Instant;

use forgaya_actions::{
    FolderReader, KeyVault, LibraryFolders, LibraryStore, MatchStore, NowPlaying, Player,
    ProgressStore, check_library, choose_folders, saved_library,
};
use forgaya_core::{
    Knowledge, Library, MissingEpisodes, TitleKind, Universes, arrange_movies, join_same_titles,
};
use forgaya_folders::DiskFolders;
use forgaya_store::{PosterFiles, SqliteStore};
use forgaya_tmdb::Addresses;
use time::OffsetDateTime;

use crate::messages::{
    CheckMessage, FoldersMessage, LibraryMessage, PickedFolderMessage, Problem, Shown,
    UnclearMessage,
};

/// Gives the player that is installed now, or `None`.
pub type FindPlayer = Box<dyn Fn() -> Option<Box<dyn Player + Send>> + Send + Sync>;

/// What is different between the real app and one in a test.
pub struct AppParts {
    /// The folder where everything is saved.
    pub data: PathBuf,
    pub vault: Box<dyn KeyVault>,
    pub tmdb: Addresses,
    pub find_player: FindPlayer,
    /// The story worlds whose series are looked for.
    pub universes: Universes,
}

pub struct AppLibrary {
    parts: AppParts,
    posters: PosterFiles,
    /// Held while the folders are checked or changed, so these never mix.
    /// Reading the saved library does not wait for it.
    changing: Mutex<()>,
    /// Shared by a search or a choice of the viewer, which save something of TMDB,
    /// and taken alone to remove what came from it. So nothing is left behind.
    using_tmdb: RwLock<()>,
    /// Held while titles are matched, or while everything from TMDB is removed.
    matching: Mutex<()>,
    /// Counts the runs of matching. A new one makes the one before it stop.
    runs: AtomicU64,
    tidied: Once,
    now_playing: Arc<NowPlaying>,
}

impl AppLibrary {
    pub fn new(parts: AppParts) -> Self {
        Self {
            posters: PosterFiles::new(posters_folder(&parts.data)),
            parts,
            changing: Mutex::default(),
            using_tmdb: RwLock::default(),
            matching: Mutex::default(),
            runs: AtomicU64::default(),
            tidied: Once::new(),
            now_playing: Arc::default(),
        }
    }

    /// The library as it was at the last check, or `None` before folders are chosen.
    pub fn saved(&self) -> Result<Option<LibraryMessage>, Problem> {
        let store = self.store()?;
        let Some((folders, library, knowledge)) = known_library(&store)? else {
            return Ok(None);
        };
        let progress = store.progress()?;
        let (mut library, same) = join_same_titles(library, &knowledge, &progress);
        let progress = progress.joined(&same);
        let posters = self.posters.list()?;
        let today = OffsetDateTime::now_utc().date().to_string();

        let movies = std::mem::take(&mut library.movies);
        let shown = Shown {
            knowledge: &knowledge,
            progress: &progress,
            posters: &posters,
            missing: &MissingEpisodes::of(&library, &knowledge, &today),
        };

        let universes = self
            .parts
            .universes
            .in_library(&library, &knowledge, &today)
            .into_iter()
            .map(|universe| shown.universe(universe))
            .collect();
        let mut series: Vec<_> = library
            .series
            .iter()
            .map(|series| shown.series(series))
            .collect();
        series.sort_by_cached_key(|series| series.title().to_lowercase());

        Ok(Some(LibraryMessage {
            folders: (&folders).into(),
            movies: arrange_movies(movies, &knowledge, &today)
                .into_iter()
                .map(|card| shown.card(card))
                .collect(),
            series,
            universes,
            unclear: library
                .unclear
                .into_iter()
                .map(UnclearMessage::from)
                .collect(),
        }))
    }

    /// The file of the poster of a series, by its number in TMDB.
    pub fn poster_of(&self, series: u32) -> Option<PathBuf> {
        let catalog = self.store().ok()?.catalog().ok()?;
        let about = catalog.titles.get(&(TitleKind::Series, series))?;
        let posters = self.posters.list().ok()?;
        posters.file(about.value.poster.as_ref())
    }

    /// Lists the folders to choose from in a main folder.
    pub fn look_in(main: &Path) -> Result<PickedFolderMessage, Problem> {
        Ok(PickedFolderMessage {
            path: main.display().to_string(),
            subfolders: DiskFolders.subfolders(main)?,
        })
    }

    pub fn choose(&self, folders: &FoldersMessage) -> Result<(), Problem> {
        let _changing = locked(&self.changing);
        choose_folders(&folders.into(), &DiskFolders, &mut self.store()?)?;
        Ok(())
    }

    /// Looks in the folders again and saves what is different.
    pub fn check(&self) -> Result<CheckMessage, Problem> {
        let _changing = locked(&self.changing);
        self.tidy_once()?;
        let start = Instant::now();
        let check = check_library(&DiskFolders, &mut self.store()?)?;
        Ok(CheckMessage::new(check, start.elapsed()))
    }

    fn store(&self) -> Result<SqliteStore, Problem> {
        Ok(SqliteStore::open(&self.saved_in())?)
    }

    fn saved_in(&self) -> PathBuf {
        saved_data(&self.parts.data)
    }

    /// Makes a run of matching that is going on stop, and waits for it.
    fn next_run(&self) -> (u64, MutexGuard<'_, ()>) {
        let run = self.runs.fetch_add(1, Ordering::SeqCst) + 1;
        (run, locked(&self.matching))
    }
}

/// The library as its files are named, and what the catalog knows about it. It is
/// `None` before folders are chosen.
fn known_library(
    store: &SqliteStore,
) -> Result<Option<(LibraryFolders, Library, Knowledge)>, Problem> {
    let (Some(folders), Some(library)) = (store.folders()?, saved_library(store)?) else {
        return Ok(None);
    };
    Ok(Some((folders, library, store.catalog()?.knowledge())))
}

/// The file with everything that is saved.
pub fn saved_data(data: &Path) -> PathBuf {
    data.join("forgaya.db")
}

/// Where the posters are, for the window to show them.
pub fn posters_folder(data: &Path) -> PathBuf {
    data.join("posters")
}

/// Seconds since 1970.
fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn locked(mutex: &Mutex<()>) -> MutexGuard<'_, ()> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod fake_player;
#[cfg(test)]
mod fake_tmdb;
#[cfg(test)]
mod playing_tests;
#[cfg(test)]
mod tests;
