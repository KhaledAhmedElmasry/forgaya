//! Reads real folders on the real disk.

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use forgaya_actions::{FolderContents, FolderError, FolderReader};
use forgaya_core::FoundFile;
use forgaya_folders::DiskFolders;
use tempfile::TempDir;

fn disk(files: &[&str]) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    for file in files {
        let path = folder.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        File::create(path).unwrap();
    }
    folder
}

fn paths(contents: &FolderContents) -> Vec<&str> {
    let mut paths: Vec<_> = contents.files.iter().map(|f| f.path.as_str()).collect();
    paths.sort_unstable();
    paths
}

#[test]
fn it_finds_files_at_any_depth_with_paths_from_the_folder() {
    let disk = disk(&[
        "Paper Boats (2011).mkv",
        "Tide/Season 1/S01E01/Tide S01E01.mkv",
        "Tide/Season 1/S01E01/Subs/english.srt",
        "Old Riders/S01.zip",
    ]);

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(
        paths(&contents),
        [
            "Old Riders/S01.zip",
            "Paper Boats (2011).mkv",
            "Tide/Season 1/S01E01/Subs/english.srt",
            "Tide/Season 1/S01E01/Tide S01E01.mkv",
        ]
    );
    assert_eq!(contents.unreadable, [] as [&str; 0]);
}

#[test]
fn it_ignores_every_other_file_and_the_folders_of_the_system() {
    let disk = disk(&[
        "film.mkv",
        "poster.jpg",
        "read me.txt",
        "film.mkv.part",
        ".hidden/film.mkv",
        "$RECYCLE.BIN/old.mkv",
        "System Volume Information/old.mkv",
    ]);

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(paths(&contents), ["film.mkv"]);
}

#[test]
fn it_gives_the_size_and_the_time_of_a_file() {
    let disk = disk(&[]);
    let path = disk.path().join("film.mkv");
    fs::write(&path, "twelve bytes").unwrap();
    let time = UNIX_EPOCH + Duration::from_millis(1_700_000_000_250);
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(time)
        .unwrap();

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(
        contents.files,
        [FoundFile {
            path: "film.mkv".to_owned(),
            size: 12,
            modified: 1_700_000_000_250,
        }]
    );
}

#[test]
fn names_in_other_languages_are_kept_as_they_are() {
    let disk = disk(&["مسلسل البحر/الحلقة ١.mkv", "Amélie/Amélie.mkv"]);

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(
        paths(&contents),
        ["Amélie/Amélie.mkv", "مسلسل البحر/الحلقة ١.mkv"]
    );
}

#[test]
fn a_folder_that_is_not_there_is_missing() {
    let disk = disk(&["film.mkv"]);

    let missing = disk.path().join("Nowhere");
    assert_eq!(
        DiskFolders.read(&missing),
        Err(FolderError::Missing(missing.clone()))
    );
    assert_eq!(
        DiskFolders.subfolders(&missing),
        Err(FolderError::Missing(missing))
    );

    assert!(DiskFolders.read(&disk.path().join("film.mkv")).is_err());
}

#[test]
fn the_folders_to_choose_from_are_sorted_as_people_sort() {
    let disk = disk(&[
        "series/a.mkv",
        "Movies/a.mkv",
        "Anime/a.mkv",
        ".cache/a.mkv",
        "$RECYCLE.BIN/a.mkv",
        "film.mkv",
    ]);

    assert_eq!(
        DiskFolders.subfolders(disk.path()).unwrap(),
        ["Anime", "Movies", "series"]
    );
}

// A link can lead back to a folder above it, and the scan would never end.
#[cfg(unix)]
#[test]
fn links_to_folders_are_not_followed() {
    let disk = disk(&["Films/film.mkv"]);
    std::os::unix::fs::symlink(disk.path(), disk.path().join("Films/loop")).unwrap();

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(paths(&contents), ["Films/film.mkv"]);
}

#[cfg(unix)]
#[test]
fn a_locked_folder_is_named_and_the_rest_is_still_read() {
    let disk = disk(&["Locked/Deep/film.mkv", "Open/film.mkv"]);
    let locked = disk.path().join("Locked/Deep");
    set_mode(&locked, 0o000);
    if fs::read_dir(&locked).is_ok() {
        eprintln!("skipped: this user may read every folder");
        return;
    }

    let contents = DiskFolders.read(disk.path()).unwrap();
    let itself = DiskFolders.read(&locked);
    set_mode(&locked, 0o755);

    assert_eq!(paths(&contents), ["Open/film.mkv"]);
    assert_eq!(contents.unreadable, ["Locked/Deep"]);
    assert_eq!(itself, Err(FolderError::Unreadable(locked)));
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

// Linux allows names that are not text. Windows calls such names rare, and so do we.
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_not_text_is_reported() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let disk = disk(&["Films/film.mkv"]);
    let name = OsStr::from_bytes(b"bad\xff.mkv");
    File::create(disk.path().join("Films").join(name)).unwrap();

    let contents = DiskFolders.read(disk.path()).unwrap();

    assert_eq!(paths(&contents), ["Films/film.mkv"]);
    assert_eq!(contents.unreadable, ["Films/bad\u{fffd}.mkv"]);
}
