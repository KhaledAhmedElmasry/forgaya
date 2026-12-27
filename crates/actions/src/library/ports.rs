use std::path::{Path, PathBuf};

use forgaya_core::FoundFile;
use thiserror::Error;

/// The two kinds of folders in a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaKind {
    Movies,
    Series,
}

/// The folders the viewer chose: a main folder, and the names of the two
/// folders in it that hold the movies and the series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFolders {
    pub main: PathBuf,
    pub movies: String,
    pub series: String,
}

impl LibraryFolders {
    #[must_use]
    pub fn path(&self, kind: MediaKind) -> PathBuf {
        self.main.join(match kind {
            MediaKind::Movies => &self.movies,
            MediaKind::Series => &self.series,
        })
    }

    /// The full path of a file in the library, which has `/` between its parts.
    #[must_use]
    pub fn file(&self, kind: MediaKind, path: &str) -> PathBuf {
        path.split('/').fold(self.path(kind), |mut file, part| {
            file.push(part);
            file
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderContents {
    /// The videos, subtitles and zips, with paths relative to the folder.
    pub files: Vec<FoundFile>,
    /// The folders and files under it that could not be read, also as relative paths.
    pub unreadable: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FolderError {
    /// It was moved or renamed, or its drive is not connected.
    #[error("the folder {0} is not there")]
    Missing(PathBuf),
    #[error("the folder {0} can not be read")]
    Unreadable(PathBuf),
}

/// Reads the viewer's folders. It never changes anything in them.
pub trait FolderReader {
    /// The names of the folders directly in a folder, sorted.
    fn subfolders(&self, folder: &Path) -> Result<Vec<String>, FolderError>;

    /// Everything in a folder and in the folders under it.
    fn read(&self, folder: &Path) -> Result<FolderContents, FolderError>;
}

/// What to write so that the store matches one folder again.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileChanges {
    /// New files, and files whose size or time is different.
    pub saved: Vec<FoundFile>,
    pub removed: Vec<String>,
}

impl FileChanges {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.saved.is_empty() && self.removed.is_empty()
    }
}

#[derive(Debug, Error)]
#[error("the saved library can not be used: {0}")]
pub struct StoreError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

/// Remembers the chosen folders and the files found in them.
pub trait LibraryStore {
    fn folders(&self) -> Result<Option<LibraryFolders>, StoreError>;

    /// Saves the chosen folders and forgets every file of the old ones.
    fn change_folders(&mut self, folders: &LibraryFolders) -> Result<(), StoreError>;

    fn files(&self, kind: MediaKind) -> Result<Vec<FoundFile>, StoreError>;

    /// Writes all the changes, or none of them if one fails.
    fn save_changes(&mut self, changes: &[(MediaKind, FileChanges)]) -> Result<(), StoreError>;
}
