use std::collections::HashMap;
use std::path::{Path, PathBuf};

use forgaya_core::FoundFile;
use thiserror::Error;

use super::{
    FileChanges, FolderContents, FolderError, FolderReader, LibraryStore, MediaKind, StoreError,
};

/// What was different in the folders since the last check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LibraryCheck {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
    /// Folders and files that could not be read, as full paths.
    pub unreadable: Vec<String>,
}

#[derive(Debug, Error)]
pub enum CheckLibraryError {
    #[error("no folders are chosen yet")]
    NoFolders,
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// Compares the folders with what is saved, and saves only the differences.
///
/// If a folder is not there, such as on a drive that is not connected, nothing
/// is forgotten. The same goes for the files under a folder that can not be read.
pub fn check_library(
    reader: &dyn FolderReader,
    store: &mut dyn LibraryStore,
) -> Result<LibraryCheck, CheckLibraryError> {
    let folders = store.folders()?.ok_or(CheckLibraryError::NoFolders)?;

    let mut check = LibraryCheck::default();
    let mut changes = Vec::new();
    for kind in [MediaKind::Movies, MediaKind::Series] {
        let folder = folders.path(kind);
        let found = reader.read(&folder)?;
        check.unreadable.extend(
            found
                .unreadable
                .iter()
                .map(|path| full_path(&folder, path).display().to_string()),
        );
        changes.push((kind, compare(store.files(kind)?, found, &mut check)));
    }

    if changes.iter().any(|(_, changes)| !changes.is_empty()) {
        store.save_changes(&changes)?;
    }
    Ok(check)
}

fn compare(saved: Vec<FoundFile>, found: FolderContents, check: &mut LibraryCheck) -> FileChanges {
    let mut saved: HashMap<_, _> = saved
        .into_iter()
        .map(|file| (file.path.clone(), file))
        .collect();

    let mut changes = FileChanges::default();
    for file in found.files {
        match saved.remove(&file.path) {
            Some(known) if known == file => continue,
            Some(_) => check.changed += 1,
            None => check.added += 1,
        }
        changes.saved.push(file);
    }

    changes.removed = saved
        .into_keys()
        .filter(|path| !found.unreadable.iter().any(|folder| is_in(path, folder)))
        .collect();
    check.removed += changes.removed.len();
    changes
}

/// Joins the parts one by one, so Windows shows no mix of `\` and `/`.
fn full_path(folder: &Path, path: &str) -> PathBuf {
    path.split('/')
        .fold(folder.to_owned(), |full, part| full.join(part))
}

fn is_in(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
