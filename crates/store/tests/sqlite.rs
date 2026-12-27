//! Writes real SQLite files on the disk, closes them and opens them again.

use std::path::{Path, PathBuf};

use forgaya_actions::{FileChanges, LibraryFolders, LibraryStore, MediaKind};
use forgaya_core::FoundFile;
use forgaya_store::SqliteStore;
use rusqlite::Connection;

fn open(folder: &Path) -> SqliteStore {
    SqliteStore::open(&folder.join("data/forgaya.db")).unwrap()
}

fn folders(movies: &str) -> LibraryFolders {
    LibraryFolders {
        main: PathBuf::from("/media/أفلام"),
        movies: movies.to_owned(),
        series: "Shows".to_owned(),
    }
}

fn file(path: &str, size: u64) -> FoundFile {
    FoundFile {
        path: path.to_owned(),
        size,
        modified: 1_700_000_000_250,
    }
}

fn saved(files: &[FoundFile]) -> FileChanges {
    FileChanges {
        saved: files.to_vec(),
        removed: Vec::new(),
    }
}

#[test]
fn a_new_store_is_empty() {
    let disk = tempfile::tempdir().unwrap();
    let store = open(disk.path());

    assert_eq!(store.folders().unwrap(), None);
    assert_eq!(store.files(MediaKind::Movies).unwrap(), []);
}

#[test]
fn everything_is_still_there_after_closing_the_app() {
    let disk = tempfile::tempdir().unwrap();
    let movies = [
        file("Amélie.mkv", 1),
        file("Paper Boats.mkv", 9_000_000_000),
    ];
    let series = [file("Tide/S01E01.mkv", 3)];
    {
        let mut store = open(disk.path());
        store.change_folders(&folders("Films")).unwrap();
        store
            .save_changes(&[
                (MediaKind::Movies, saved(&movies)),
                (MediaKind::Series, saved(&series)),
            ])
            .unwrap();
    }

    let store = open(disk.path());

    assert_eq!(store.folders().unwrap(), Some(folders("Films")));
    assert_eq!(store.files(MediaKind::Movies).unwrap(), movies);
    assert_eq!(store.files(MediaKind::Series).unwrap(), series);
}

#[test]
fn a_file_is_replaced_or_removed_in_its_own_kind_only() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let same_paths = saved(&[file("a.mkv", 1), file("b.mkv", 1)]);
    store
        .save_changes(&[
            (MediaKind::Movies, same_paths.clone()),
            (MediaKind::Series, same_paths),
        ])
        .unwrap();

    store
        .save_changes(&[(
            MediaKind::Movies,
            FileChanges {
                saved: vec![file("a.mkv", 2)],
                removed: vec!["b.mkv".to_owned()],
            },
        )])
        .unwrap();

    assert_eq!(store.files(MediaKind::Movies).unwrap(), [file("a.mkv", 2)]);
    assert_eq!(
        store.files(MediaKind::Series).unwrap(),
        [file("a.mkv", 1), file("b.mkv", 1)]
    );
}

#[test]
fn if_one_change_fails_none_is_saved() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let too_large = file("b.mkv", u64::MAX);

    let answer = store.save_changes(&[
        (MediaKind::Movies, saved(&[file("a.mkv", 1)])),
        (MediaKind::Series, saved(&[too_large])),
    ]);

    assert!(answer.is_err());
    assert_eq!(store.files(MediaKind::Movies).unwrap(), []);
}

#[test]
fn other_folders_forget_the_files_of_the_old_ones() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    store.change_folders(&folders("Films")).unwrap();
    store
        .save_changes(&[(MediaKind::Movies, saved(&[file("a.mkv", 1)]))])
        .unwrap();

    store.change_folders(&folders("Movies")).unwrap();

    assert_eq!(store.folders().unwrap(), Some(folders("Movies")));
    assert_eq!(store.files(MediaKind::Movies).unwrap(), []);
}

// An older app must not write into data it does not understand.
#[test]
fn data_from_a_newer_app_is_refused_and_not_touched() {
    let disk = tempfile::tempdir().unwrap();
    let path = disk.path().join("forgaya.db");
    drop(SqliteStore::open(&path).unwrap());
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 9999)
        .unwrap();

    let answer = SqliteStore::open(&path);

    let message = answer.err().unwrap().to_string();
    assert!(message.contains("newer"), "{message}");
}

#[test]
fn a_file_that_is_not_a_store_is_an_error_and_is_kept() {
    let disk = tempfile::tempdir().unwrap();
    let path = disk.path().join("forgaya.db");
    std::fs::write(&path, "these are only words, many of them, and no database").unwrap();

    assert!(SqliteStore::open(&path).is_err());
    assert!(std::fs::read_to_string(&path).unwrap().starts_with("these"));
}
