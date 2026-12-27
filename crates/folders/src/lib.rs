//! The disk part of Forgaya: lists the videos, subtitles and zips in a folder.
//!
//! It only looks. It never opens, moves or changes a file.

use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use forgaya_actions::{FolderContents, FolderError, FolderReader};
use forgaya_core::{FileKind, FoundFile};
use rayon::prelude::*;

/// Folders on a drive of this computer, or on a shared one.
#[derive(Debug, Clone, Copy, Default)]
pub struct DiskFolders;

impl FolderReader for DiskFolders {
    fn subfolders(&self, folder: &Path) -> Result<Vec<String>, FolderError> {
        let listing = list(folder, "").map_err(|error| failure(folder, &error))?;
        let mut names = listing.folders;
        names.sort_by_cached_key(|name| name.to_lowercase());
        Ok(names)
    }

    /// Reads all the folders of one level at the same time, then goes a level down.
    fn read(&self, folder: &Path) -> Result<FolderContents, FolderError> {
        let top = list(folder, "").map_err(|error| failure(folder, &error))?;
        let mut contents = FolderContents::default();
        let mut level = vec![top];

        while !level.is_empty() {
            let mut below = Vec::new();
            for listing in level {
                contents.files.extend(listing.files);
                contents.unreadable.extend(listing.unreadable);
                below.extend(listing.folders);
            }

            level = below
                .into_par_iter()
                .map(|path| {
                    list(&folder.join(&path), &path).unwrap_or_else(|_| Listing {
                        unreadable: vec![path],
                        ..Listing::default()
                    })
                })
                .collect();
        }

        Ok(contents)
    }
}

/// What is directly in one folder. All paths start at the folder that is read.
#[derive(Default)]
struct Listing {
    files: Vec<FoundFile>,
    folders: Vec<String>,
    unreadable: Vec<String>,
}

fn list(folder: &Path, path_of_folder: &str) -> io::Result<Listing> {
    let mut listing = Listing::default();

    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let path = |name: &str| {
            if path_of_folder.is_empty() {
                name.to_owned()
            } else {
                format!("{path_of_folder}/{name}")
            }
        };

        let Some(name) = name.to_str() else {
            listing.unreadable.push(path(&name.to_string_lossy()));
            continue;
        };
        if belongs_to_the_system(name) {
            continue;
        }

        // A link is neither, so it is not followed. It could lead back up, and
        // the scan would never end.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            listing.folders.push(path(name));
        } else if kind.is_file() && FileKind::of(name).is_some() {
            match found_file(&entry, path(name)) {
                Ok(file) => listing.files.push(file),
                Err(_) => listing.unreadable.push(path(name)),
            }
        }
    }

    Ok(listing)
}

fn found_file(entry: &DirEntry, path: String) -> io::Result<FoundFile> {
    let about = entry.metadata()?;
    let since_1970 = about
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);

    Ok(FoundFile {
        path,
        size: about.len(),
        modified: i64::try_from(since_1970.as_millis()).unwrap_or(i64::MAX),
    })
}

fn belongs_to_the_system(name: &str) -> bool {
    name.starts_with('.')
        || name.eq_ignore_ascii_case("$RECYCLE.BIN")
        || name.eq_ignore_ascii_case("System Volume Information")
}

fn failure(folder: &Path, error: &io::Error) -> FolderError {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => {
            FolderError::Missing(folder.to_owned())
        }
        _ => FolderError::Unreadable(folder.to_owned()),
    }
}
