//! The saved data of Forgaya, in one SQLite file.

mod account;
mod catalog;
mod episodes;
mod guides;
mod news;
mod posters;
mod progress;
mod schema;
mod universes;

pub use posters::{PosterFiles, SavedPosters};

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use forgaya_actions::{FileChanges, LibraryFolders, LibraryStore, MediaKind, StoreError};
use forgaya_core::FoundFile;
use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

#[derive(Debug, Error)]
enum Failure {
    #[error("it was made by a newer Forgaya")]
    NewerApp,
    #[error("the folder name {0:?} is not text")]
    NotText(PathBuf),
    #[error(transparent)]
    Folder(#[from] std::io::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

impl From<Failure> for StoreError {
    fn from(failure: Failure) -> Self {
        Self(Box::new(failure))
    }
}

pub struct SqliteStore {
    connection: Connection,
}

impl SqliteStore {
    /// Opens the file, or makes it if it is not there.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Ok(Self {
            connection: connect(path)?,
        })
    }
}

/// Several parts of the app may open the data at the same moment.
static OPENING: Mutex<()> = Mutex::new(());

fn connect(path: &Path) -> Result<Connection, Failure> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }

    // The first one makes the data or brings it up to date, and the others wait.
    let _opening = OPENING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut connection = Connection::open(path)?;
    // The screens can read while a check writes, and a crash loses no saved data.
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    schema::upgrade(&mut connection)?;
    Ok(connection)
}

impl LibraryStore for SqliteStore {
    fn folders(&self) -> Result<Option<LibraryFolders>, StoreError> {
        Ok(read_folders(&self.connection)?)
    }

    fn change_folders(&mut self, folders: &LibraryFolders) -> Result<(), StoreError> {
        Ok(write_folders(&mut self.connection, folders)?)
    }

    fn files(&self, kind: MediaKind) -> Result<Vec<FoundFile>, StoreError> {
        Ok(read_files(&self.connection, kind)?)
    }

    fn save_changes(&mut self, changes: &[(MediaKind, FileChanges)]) -> Result<(), StoreError> {
        Ok(write_changes(&mut self.connection, changes)?)
    }
}

fn read_folders(connection: &Connection) -> Result<Option<LibraryFolders>, Failure> {
    let folders = connection
        .query_row("SELECT main, movies, series FROM folders", [], |row| {
            Ok(LibraryFolders {
                main: PathBuf::from(row.get::<_, String>(0)?),
                movies: row.get(1)?,
                series: row.get(2)?,
            })
        })
        .optional()?;
    Ok(folders)
}

fn write_folders(connection: &mut Connection, folders: &LibraryFolders) -> Result<(), Failure> {
    let main = folders
        .main
        .to_str()
        .ok_or_else(|| Failure::NotText(folders.main.clone()))?;

    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT OR REPLACE INTO folders (id, main, movies, series) VALUES (1, ?1, ?2, ?3)",
        params![main, folders.movies, folders.series],
    )?;
    transaction.execute("DELETE FROM files", [])?;
    transaction.commit()?;
    Ok(())
}

fn read_files(connection: &Connection, kind: MediaKind) -> Result<Vec<FoundFile>, Failure> {
    let files = connection
        .prepare_cached("SELECT path, size, modified FROM files WHERE kind = ?1 ORDER BY path")?
        .query_map([name_of(kind)], |row| {
            Ok(FoundFile {
                path: row.get(0)?,
                size: row.get(1)?,
                modified: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(files)
}

fn write_changes(
    connection: &mut Connection,
    changes: &[(MediaKind, FileChanges)],
) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    {
        let mut save = transaction.prepare_cached(
            "INSERT OR REPLACE INTO files (kind, path, size, modified) VALUES (?1, ?2, ?3, ?4)",
        )?;
        let mut remove =
            transaction.prepare_cached("DELETE FROM files WHERE kind = ?1 AND path = ?2")?;

        for (kind, changes) in changes {
            let kind = name_of(*kind);
            for path in &changes.removed {
                remove.execute(params![kind, path])?;
            }
            for file in &changes.saved {
                save.execute(params![kind, file.path, file.size, file.modified])?;
            }
        }
    }
    transaction.commit()?;
    Ok(())
}

fn name_of(kind: MediaKind) -> &'static str {
    match kind {
        MediaKind::Movies => "movies",
        MediaKind::Series => "series",
    }
}
