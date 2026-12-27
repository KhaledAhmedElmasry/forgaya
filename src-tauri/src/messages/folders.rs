use std::path::PathBuf;
use std::time::Duration;

use forgaya_actions::{LibraryCheck, LibraryFolders};
use forgaya_core::{Unclear, UnclearReason};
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
