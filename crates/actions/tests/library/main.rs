//! Choosing folders and checking them, with a drive and a store kept in memory.

mod fakes;

use std::path::PathBuf;

use forgaya_actions::{
    CheckLibraryError, ChooseFoldersError, FolderContents, FolderError, LibraryCheck,
    LibraryFolders, LibraryStore, MediaKind, check_library, choose_folders, saved_library,
};

use fakes::{FakeDrive, FakeStore, file, folders};

/// A store that already knows these folders and what is on the drive.
fn checked(drive: &FakeDrive) -> FakeStore {
    let mut store = FakeStore::default();
    choose_folders(&folders(), drive, &mut store).unwrap();
    check_library(drive, &mut store).unwrap();
    store
}

fn movie_titles(store: &FakeStore) -> Vec<String> {
    let library = saved_library(store).unwrap().unwrap();
    library
        .movies
        .into_iter()
        .map(|movie| movie.title)
        .collect()
}

#[test]
fn chosen_folders_are_saved() {
    let mut store = FakeStore::default();

    choose_folders(&folders(), &FakeDrive::with(&[], &[]), &mut store).unwrap();

    assert_eq!(store.folders, Some(folders()));
}

#[test]
fn movies_and_series_need_two_folders() {
    let mut store = FakeStore::default();
    let same = LibraryFolders {
        series: "Films".to_owned(),
        ..folders()
    };

    let answer = choose_folders(&same, &FakeDrive::with(&[], &[]), &mut store);

    assert!(matches!(answer, Err(ChooseFoldersError::SameFolder)));
    assert_eq!(store.folders, None);
}

// The names come from a screen, so one that points out of the main folder is refused.
#[test]
fn only_a_folder_directly_in_the_main_folder_can_be_chosen() {
    let drive = FakeDrive::with(&[], &[]);

    for wrong in ["Nowhere", "", ".", "..", "../Films", "Films/Old"] {
        let mut store = FakeStore::default();
        let chosen = LibraryFolders {
            movies: wrong.to_owned(),
            ..folders()
        };

        let answer = choose_folders(&chosen, &drive, &mut store);

        assert!(
            matches!(
                answer,
                Err(ChooseFoldersError::Folder(FolderError::Missing(_)))
            ),
            "{wrong:?} gave {answer:?}"
        );
        assert_eq!(store.folders, None);
    }
}

#[test]
fn other_folders_start_with_an_empty_library() {
    let mut drive = FakeDrive::with(&[file("Paper Boats (2011).mkv")], &[]);
    let mut store = checked(&drive);
    drive
        .contents
        .insert(PathBuf::from("/media/Other"), FolderContents::default());
    let other = LibraryFolders {
        movies: "Other".to_owned(),
        ..folders()
    };

    choose_folders(&other, &drive, &mut store).unwrap();

    assert_eq!(movie_titles(&store), [] as [&str; 0]);
}

#[test]
fn choosing_the_same_folders_again_keeps_the_library() {
    let drive = FakeDrive::with(&[file("Paper Boats (2011).mkv")], &[]);
    let mut store = checked(&drive);

    choose_folders(&folders(), &drive, &mut store).unwrap();

    assert_eq!(movie_titles(&store), ["Paper Boats"]);
}

#[test]
fn there_is_no_library_before_folders_are_chosen() {
    let mut store = FakeStore::default();

    assert!(saved_library(&store).unwrap().is_none());
    assert!(matches!(
        check_library(&FakeDrive::default(), &mut store),
        Err(CheckLibraryError::NoFolders)
    ));
}

#[test]
fn the_first_check_finds_everything() {
    let drive = FakeDrive::with(
        &[file("Paper Boats (2011).mkv")],
        &[file("Tide/S01E01.mkv"), file("Tide/S01E02.mkv")],
    );
    let mut store = FakeStore::default();
    choose_folders(&folders(), &drive, &mut store).unwrap();

    let check = check_library(&drive, &mut store).unwrap();

    assert_eq!(
        check,
        LibraryCheck {
            added: 3,
            ..LibraryCheck::default()
        }
    );
    let library = saved_library(&store).unwrap().unwrap();
    assert_eq!(library.movies[0].title, "Paper Boats");
    assert_eq!(library.series[0].seasons[0].episodes.len(), 2);
}

#[test]
fn a_check_that_finds_nothing_new_writes_nothing() {
    let drive = FakeDrive::with(
        &[file("Paper Boats (2011).mkv")],
        &[file("Tide/S01E01.mkv")],
    );
    let mut store = checked(&drive);
    let writes = store.writes;

    let check = check_library(&drive, &mut store).unwrap();

    assert_eq!(check, LibraryCheck::default());
    assert_eq!(store.writes, writes);
}

#[test]
fn a_check_counts_new_changed_and_removed_files() {
    let mut drive = FakeDrive::with(
        &[
            file("Gone (2001).mkv"),
            file("Kept (2002).mkv"),
            file("Cut (2003).mkv"),
        ],
        &[],
    );
    let mut store = checked(&drive);
    let mut longer = file("Cut (2003).mkv");
    longer.size += 1;
    let mut newer = file("Kept (2002).mkv");
    newer.modified += 1;
    drive.movies().files = vec![longer.clone(), newer.clone(), file("New (2004).mkv")];

    let check = check_library(&drive, &mut store).unwrap();

    assert_eq!((check.added, check.changed, check.removed), (1, 2, 1));
    let saved = store.files(MediaKind::Movies).unwrap();
    assert_eq!(saved, [longer, newer, file("New (2004).mkv")]);
}

#[test]
fn an_unplugged_drive_does_not_empty_the_library() {
    let drive = FakeDrive::with(
        &[file("Paper Boats (2011).mkv")],
        &[file("Tide/S01E01.mkv")],
    );
    let mut store = checked(&drive);

    let answer = check_library(&FakeDrive::default(), &mut store);

    assert!(matches!(
        answer,
        Err(CheckLibraryError::Folder(FolderError::Missing(_)))
    ));
    assert_eq!(movie_titles(&store), ["Paper Boats"]);
}

#[test]
fn files_under_a_folder_that_can_not_be_read_are_kept() {
    let mut drive = FakeDrive::with(
        &[
            file("Locked/Locked (2001).mkv"),
            file("Locked Too/Locked Too (2002).mkv"),
            file("Gone (2003).mkv"),
        ],
        &[],
    );
    let mut store = checked(&drive);
    drive.movies().files.clear();
    drive.movies().unreadable = vec!["Locked".to_owned(), "Deep/Down".to_owned()];

    let check = check_library(&drive, &mut store).unwrap();

    assert_eq!(check.removed, 2);
    assert_eq!(movie_titles(&store), ["Locked"]);
    let films = folders().path(MediaKind::Movies);
    let full = |path: PathBuf| path.display().to_string();
    assert_eq!(
        check.unreadable,
        [
            full(films.join("Locked")),
            full(films.join("Deep").join("Down"))
        ]
    );
}
