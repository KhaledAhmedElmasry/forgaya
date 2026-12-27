//! The library of this app: the viewer's real folders, and what is saved about them.

mod titles;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, Once, PoisonError, RwLock};
use std::time::Instant;

use forgaya_actions::{
    FolderReader, KeyVault, LibraryStore, MatchStore, check_library, choose_folders, saved_library,
};
use forgaya_core::{TitleKey, arrange_movies};
use forgaya_folders::DiskFolders;
use forgaya_store::{PosterFiles, SqliteStore};
use forgaya_tmdb::Addresses;
use time::OffsetDateTime;

use crate::messages::{
    CheckMessage, FoldersMessage, LibraryMessage, MovieCardMessage, PickedFolderMessage, Problem,
    SeriesMessage, UnclearMessage,
};

/// What is different between the real app and one in a test.
pub struct AppParts {
    /// The folder where everything is saved.
    pub data: PathBuf,
    pub vault: Box<dyn KeyVault>,
    pub tmdb: Addresses,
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
        }
    }

    /// The library as it was at the last check, or `None` before folders are chosen.
    pub fn saved(&self) -> Result<Option<LibraryMessage>, Problem> {
        let store = self.store()?;
        let (Some(folders), Some(library)) = (store.folders()?, saved_library(&store)?) else {
            return Ok(None);
        };
        let knowledge = store.catalog()?.knowledge();
        let posters = self.posters.list()?;
        let today = OffsetDateTime::now_utc().date().to_string();

        let mut series: Vec<_> = library
            .series
            .into_iter()
            .map(|series| {
                let known = knowledge.about(&TitleKey::from(&series));
                SeriesMessage::new(series, &known, &posters)
            })
            .collect();
        series.sort_by_cached_key(|series| series.title().to_lowercase());

        Ok(Some(LibraryMessage {
            folders: (&folders).into(),
            movies: arrange_movies(library.movies, &knowledge, &today)
                .into_iter()
                .map(|card| MovieCardMessage::new(card, &posters))
                .collect(),
            series,
            unclear: library
                .unclear
                .into_iter()
                .map(UnclearMessage::from)
                .collect(),
        }))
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
        Ok(SqliteStore::open(&self.parts.data.join("forgaya.db"))?)
    }

    /// Makes a run of matching that is going on stop, and waits for it.
    fn next_run(&self) -> (u64, MutexGuard<'_, ()>) {
        let run = self.runs.fetch_add(1, Ordering::SeqCst) + 1;
        (run, locked(&self.matching))
    }
}

/// Where the posters are, for the window to show them.
pub fn posters_folder(data: &Path) -> PathBuf {
    data.join("posters")
}

fn locked(mutex: &Mutex<()>) -> MutexGuard<'_, ()> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod fake_tmdb;
#[cfg(test)]
mod tests;
