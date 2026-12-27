use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use forgaya_actions::{FolderReader, LibraryStore, check_library, choose_folders, saved_library};
use forgaya_folders::DiskFolders;
use forgaya_store::SqliteStore;

use crate::messages::{CheckMessage, FoldersMessage, LibraryMessage, PickedFolderMessage, Problem};

/// The library of this app: the viewer's real folders, and what is saved about
/// them in one file.
pub struct AppLibrary {
    saved_in: PathBuf,
    /// Held while the folders are checked or changed, so these never mix.
    /// Reading the saved library does not wait for it.
    changing: Mutex<()>,
}

impl AppLibrary {
    pub fn new(saved_in: PathBuf) -> Self {
        Self {
            saved_in,
            changing: Mutex::new(()),
        }
    }

    /// The library as it was at the last check, or `None` before folders are chosen.
    pub fn saved(&self) -> Result<Option<LibraryMessage>, Problem> {
        let store = SqliteStore::open(&self.saved_in)?;
        let (Some(folders), Some(library)) = (store.folders()?, saved_library(&store)?) else {
            return Ok(None);
        };
        Ok(Some(LibraryMessage::new(&folders, library)))
    }

    /// Lists the folders to choose from in a main folder.
    pub fn look_in(main: &Path) -> Result<PickedFolderMessage, Problem> {
        Ok(PickedFolderMessage {
            path: main.display().to_string(),
            subfolders: DiskFolders.subfolders(main)?,
        })
    }

    pub fn choose(&self, folders: &FoldersMessage) -> Result<(), Problem> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut store = SqliteStore::open(&self.saved_in)?;
        choose_folders(&folders.into(), &DiskFolders, &mut store)?;
        Ok(())
    }

    /// Looks in the folders again and saves what is different.
    pub fn check(&self) -> Result<CheckMessage, Problem> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let start = Instant::now();
        let mut store = SqliteStore::open(&self.saved_in)?;
        let check = check_library(&DiskFolders, &mut store)?;
        Ok(CheckMessage::new(check, start.elapsed()))
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use serde_json::{Value, json};
    use tempfile::TempDir;

    use super::*;

    /// A disk with these files, and the app installed for the first time.
    fn app_with(files: &[&str]) -> (TempDir, AppLibrary) {
        let disk = tempfile::tempdir().unwrap();
        for file in files {
            let path = disk.path().join("Media").join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            File::create(path).unwrap();
        }
        let app = AppLibrary::new(disk.path().join("app data/forgaya.db"));
        (disk, app)
    }

    fn folders(disk: &TempDir) -> FoldersMessage {
        FoldersMessage {
            main: disk.path().join("Media").to_str().unwrap().to_owned(),
            movies: "Films".to_owned(),
            series: "Shows".to_owned(),
        }
    }

    fn json_of(message: &impl serde::Serialize) -> Value {
        serde_json::to_value(message).unwrap()
    }

    #[test]
    fn a_new_app_has_no_library() {
        let (_disk, app) = app_with(&[]);

        assert!(app.saved().unwrap().is_none());
        assert_eq!(app.check().err(), Some(Problem::NoFolders));
    }

    #[test]
    fn the_picked_folder_comes_with_the_folders_in_it() {
        let (disk, _app) = app_with(&["Films/a.mkv", "Shows/Tide/S01E01.mkv", "notes.txt"]);
        let main = disk.path().join("Media");

        let picked = AppLibrary::look_in(&main).unwrap();

        assert_eq!(
            json_of(&picked),
            json!({ "path": main.to_str().unwrap(), "subfolders": ["Films", "Shows"] })
        );
    }

    #[test]
    fn from_choosing_the_folders_to_the_library_on_the_screen() {
        let (disk, app) = app_with(&[
            "Films/Paper Boats (2011).mkv",
            "Films/Lantern/Lantern (2001).mkv",
            "Films/Lantern/Lantern II (2004).mkv",
            "Shows/Tide/Season 1/Tide S01E01-E02.mkv",
            "Shows/Tide/Season 1/episode without a number.mkv",
        ]);

        app.choose(&folders(&disk)).unwrap();
        let check = json_of(&app.check().unwrap());
        let library = json_of(&app.saved().unwrap().unwrap());

        assert_eq!(check["added"], 5);
        assert_eq!(check["unreadable"], json!([]));
        assert!(check["milliseconds"].is_u64());
        assert_eq!(
            library,
            json!({
                "folders": folders(&disk),
                "movies": [
                    {
                        "path": "Lantern/Lantern (2001).mkv",
                        "title": "Lantern", "year": 2001, "collection": "Lantern"
                    },
                    {
                        "path": "Lantern/Lantern II (2004).mkv",
                        "title": "Lantern II", "year": 2004, "collection": "Lantern"
                    },
                    {
                        "path": "Paper Boats (2011).mkv",
                        "title": "Paper Boats", "year": 2011, "collection": null
                    },
                ],
                "series": [{
                    "title": "Tide",
                    "year": null,
                    "seasons": [
                        { "number": 1, "episodes": [{ "first": 1, "last": 2 }], "zips": 0 }
                    ],
                }],
                "unclear": [{
                    "path": "Tide/Season 1/episode without a number.mkv",
                    "reason": "noEpisode"
                }],
            })
        );
    }

    #[test]
    fn the_library_is_there_after_a_restart_even_without_the_drive() {
        let (disk, app) = app_with(&["Films/Paper Boats (2011).mkv", "Shows/Tide/S01E01.mkv"]);
        app.choose(&folders(&disk)).unwrap();
        app.check().unwrap();
        let before = json_of(&app.saved().unwrap());
        fs::rename(disk.path().join("Media"), disk.path().join("Unplugged")).unwrap();

        let restarted = AppLibrary::new(disk.path().join("app data/forgaya.db"));

        assert_eq!(json_of(&restarted.saved().unwrap()), before);
        let problem = json_of(&restarted.check().err().unwrap());
        assert_eq!(problem["kind"], "folderMissing");
        assert_eq!(
            problem["path"],
            disk.path().join("Media").join("Films").to_str().unwrap()
        );
        assert_eq!(json_of(&restarted.saved().unwrap()), before);
    }

    #[test]
    fn a_damaged_file_is_a_problem_and_not_a_crash() {
        let (disk, app) = app_with(&[]);
        fs::create_dir_all(disk.path().join("app data")).unwrap();
        fs::write(
            disk.path().join("app data/forgaya.db"),
            "these are only words, many of them, and no database",
        )
        .unwrap();

        let problem = json_of(&app.saved().err().unwrap());

        assert_eq!(problem["kind"], "savedDataUnusable");
    }
}
