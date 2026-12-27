use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use forgaya_actions::{
    FileChanges, FolderContents, FolderError, FolderReader, LibraryFolders, LibraryStore,
    MediaKind, StoreError,
};
use forgaya_core::FoundFile;

/// A drive kept in memory. Folders are the keys of `contents`.
#[derive(Default)]
pub struct FakeDrive {
    pub contents: HashMap<PathBuf, FolderContents>,
}

impl FakeDrive {
    pub fn with(movies: &[FoundFile], series: &[FoundFile]) -> Self {
        let folder = |files: &[FoundFile]| FolderContents {
            files: files.to_vec(),
            unreadable: Vec::new(),
        };
        Self {
            contents: HashMap::from([
                (folders().path(MediaKind::Movies), folder(movies)),
                (folders().path(MediaKind::Series), folder(series)),
            ]),
        }
    }

    pub fn movies(&mut self) -> &mut FolderContents {
        self.contents
            .get_mut(&folders().path(MediaKind::Movies))
            .unwrap()
    }
}

impl FolderReader for FakeDrive {
    fn subfolders(&self, folder: &Path) -> Result<Vec<String>, FolderError> {
        let mut names: Vec<_> = self
            .contents
            .keys()
            .filter(|path| path.parent() == Some(folder))
            .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
            .collect();
        if names.is_empty() {
            return Err(FolderError::Missing(folder.to_owned()));
        }
        names.sort();
        Ok(names)
    }

    fn read(&self, folder: &Path) -> Result<FolderContents, FolderError> {
        self.contents
            .get(folder)
            .cloned()
            .ok_or_else(|| FolderError::Missing(folder.to_owned()))
    }
}

/// A store kept in memory, which also counts how often it was written to.
#[derive(Default)]
pub struct FakeStore {
    pub folders: Option<LibraryFolders>,
    pub files: HashMap<MediaKind, BTreeMap<String, FoundFile>>,
    pub writes: usize,
}

impl LibraryStore for FakeStore {
    fn folders(&self) -> Result<Option<LibraryFolders>, StoreError> {
        Ok(self.folders.clone())
    }

    fn change_folders(&mut self, folders: &LibraryFolders) -> Result<(), StoreError> {
        self.writes += 1;
        self.folders = Some(folders.clone());
        self.files.clear();
        Ok(())
    }

    fn files(&self, kind: MediaKind) -> Result<Vec<FoundFile>, StoreError> {
        Ok(self
            .files
            .get(&kind)
            .map_or_default(|files| files.values().cloned().collect()))
    }

    fn save_changes(&mut self, changes: &[(MediaKind, FileChanges)]) -> Result<(), StoreError> {
        self.writes += 1;
        for (kind, changes) in changes {
            let files = self.files.entry(*kind).or_default();
            for path in &changes.removed {
                files.remove(path);
            }
            for file in &changes.saved {
                files.insert(file.path.clone(), file.clone());
            }
        }
        Ok(())
    }
}

pub fn folders() -> LibraryFolders {
    LibraryFolders {
        main: PathBuf::from("/media"),
        movies: "Films".to_owned(),
        series: "Shows".to_owned(),
    }
}

pub fn file(path: &str) -> FoundFile {
    FoundFile {
        path: path.to_owned(),
        size: 900_000_000,
        modified: 1,
    }
}
