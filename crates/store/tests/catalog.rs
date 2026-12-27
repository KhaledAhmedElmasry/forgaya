//! What the catalog said, in a real SQLite file that is closed and opened again.

use std::path::Path;
use std::thread;

use forgaya_actions::{Dated, LibraryFolders, LibraryStore, MatchStore, SavedMatch};
use forgaya_core::{CatalogTitle, Collection, CollectionPart, MatchState, TitleKey, TitleKind};
use forgaya_store::SqliteStore;

fn open(folder: &Path) -> SqliteStore {
    SqliteStore::open(&folder.join("forgaya.db")).unwrap()
}

fn saved(state: MatchState, id: Option<u32>) -> SavedMatch {
    SavedMatch {
        state,
        id,
        decided_at: 1_700_000_000,
    }
}

fn title(id: u32, read_at: i64) -> Dated<CatalogTitle> {
    Dated {
        value: CatalogTitle {
            id,
            title: format!("Title {id}"),
            year: Some(1999),
            poster: Some(format!("/{id}.jpg")),
            collection: Some(70),
            ..CatalogTitle::default()
        },
        read_at,
    }
}

fn collection(id: u32, read_at: i64, parts: &[u32]) -> Dated<Collection> {
    Dated {
        value: Collection {
            id,
            name: format!("Set {id}"),
            poster: None,
            parts: parts
                .iter()
                .map(|id| CollectionPart {
                    id: *id,
                    title: format!("Part {id}"),
                    released: (id % 2 == 0).then(|| "2004-03-01".to_owned()),
                    poster: Some(format!("/{id}.jpg")),
                })
                .collect(),
        },
        read_at,
    }
}

#[test]
fn every_state_and_every_detail_comes_back() {
    let disk = tempfile::tempdir().unwrap();
    let matches = [
        (
            TitleKey::new(TitleKind::Movie, "Tide", Some(1999)),
            saved(MatchState::Sure, Some(1)),
        ),
        (
            TitleKey::new(TitleKind::Series, "Tide", Some(1999)),
            saved(MatchState::Picked, Some(2)),
        ),
        (
            TitleKey::new(TitleKind::Movie, "Tide", None),
            saved(MatchState::Unsure, None),
        ),
        (
            TitleKey::new(TitleKind::Movie, "Birthday", None),
            saved(MatchState::Kept, None),
        ),
        (
            TitleKey::new(TitleKind::Movie, "مسلسل", None),
            saved(MatchState::NotFound, None),
        ),
    ];
    let bare = Dated {
        value: CatalogTitle {
            id: 9,
            title: "Bare".to_owned(),
            ..CatalogTitle::default()
        },
        read_at: 5,
    };
    {
        let mut store = open(disk.path());
        for (key, saved) in &matches {
            store.save_match(key, *saved).unwrap();
        }
        store.save_title(TitleKind::Movie, &title(1, 10)).unwrap();
        store.save_title(TitleKind::Series, &title(1, 11)).unwrap();
        store.save_title(TitleKind::Movie, &bare).unwrap();
        store
            .save_collection(&collection(70, 12, &[3, 1, 2]))
            .unwrap();
        store.save_collection(&collection(71, 12, &[])).unwrap();
    }

    let catalog = open(disk.path()).catalog().unwrap();

    assert_eq!(catalog.matches, matches.into_iter().collect());
    assert_eq!(catalog.titles.len(), 3);
    assert_eq!(catalog.titles[&(TitleKind::Movie, 1)], title(1, 10));
    assert_eq!(catalog.titles[&(TitleKind::Series, 1)], title(1, 11));
    assert_eq!(catalog.titles[&(TitleKind::Movie, 9)], bare);
    assert_eq!(catalog.collections[&70], collection(70, 12, &[3, 1, 2]));
    assert_eq!(catalog.collections[&71], collection(71, 12, &[]));
}

#[test]
fn a_newer_answer_replaces_the_old_one() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let key = TitleKey::new(TitleKind::Movie, "Tide", None);
    store
        .save_match(&key, saved(MatchState::Unsure, None))
        .unwrap();
    store.save_collection(&collection(70, 1, &[1, 2])).unwrap();

    store
        .save_match(&key, saved(MatchState::Picked, Some(4)))
        .unwrap();
    store.save_collection(&collection(70, 2, &[2, 3])).unwrap();

    let catalog = store.catalog().unwrap();
    assert_eq!(catalog.matches[&key], saved(MatchState::Picked, Some(4)));
    assert_eq!(catalog.collections[&70], collection(70, 2, &[2, 3]));
}

// The rules may still be looking for a title while the viewer chooses it.
#[test]
fn what_the_viewer_chose_is_not_replaced_by_the_rules() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let key = TitleKey::new(TitleKind::Movie, "Tide", None);
    let picked = saved(MatchState::Picked, Some(4));
    let kept = saved(MatchState::Kept, None);

    for choice in [picked, kept, picked] {
        store.save_match(&key, choice).unwrap();
        for state in [MatchState::Sure, MatchState::Unsure, MatchState::NotFound] {
            store.save_match(&key, saved(state, Some(9))).unwrap();
            assert_eq!(store.catalog().unwrap().matches[&key], choice, "{state:?}");
        }
    }
}

#[test]
fn old_answers_are_forgotten_but_the_choices_stay() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let key = TitleKey::new(TitleKind::Movie, "Tide", None);
    store
        .save_match(&key, saved(MatchState::Picked, Some(1)))
        .unwrap();
    store.save_title(TitleKind::Movie, &title(1, 99)).unwrap();
    store.save_title(TitleKind::Movie, &title(2, 100)).unwrap();
    store.save_collection(&collection(70, 99, &[1])).unwrap();
    store.save_collection(&collection(71, 100, &[1])).unwrap();

    store.forget_catalog_before(100).unwrap();

    let catalog = store.catalog().unwrap();
    assert_eq!(catalog.matches.len(), 1);
    assert_eq!(
        catalog.titles.keys().collect::<Vec<_>>(),
        [&(TitleKind::Movie, 2)]
    );
    assert_eq!(catalog.collections.keys().collect::<Vec<_>>(), [&71]);

    // Nothing of the old set may come back when the set is read again.
    store.save_collection(&collection(70, 101, &[5])).unwrap();
    assert_eq!(
        store.catalog().unwrap().collections[&70],
        collection(70, 101, &[5])
    );
}

// Moving the library to another drive must not cost the viewer their choices.
#[test]
fn choosing_other_folders_keeps_the_matches() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let key = TitleKey::new(TitleKind::Movie, "Tide", None);
    store
        .save_match(&key, saved(MatchState::Picked, Some(1)))
        .unwrap();

    store
        .change_folders(&LibraryFolders {
            main: "/other".into(),
            movies: "Films".to_owned(),
            series: "Shows".to_owned(),
        })
        .unwrap();

    assert_eq!(store.catalog().unwrap().matches.len(), 1);
}

#[test]
fn data_of_version_0_2_is_carried_over() {
    let disk = tempfile::tempdir().unwrap();
    let path = disk.path().join("forgaya.db");
    let old = rusqlite::Connection::open(&path).unwrap();
    old.execute_batch(include_str!("version_0_2.sql")).unwrap();
    drop(old);

    let store = open(disk.path());

    assert_eq!(store.folders().unwrap().unwrap().movies, "Films");
    assert_eq!(store.catalog().unwrap().matches.len(), 0);
}

// The screens ask for several things at once when the app starts.
#[test]
fn many_can_open_new_or_old_data_at_the_same_time() {
    for round in 0..20 {
        let disk = tempfile::tempdir().unwrap();
        if round % 2 == 0 {
            let old = rusqlite::Connection::open(disk.path().join("forgaya.db")).unwrap();
            old.execute_batch(include_str!("version_0_2.sql")).unwrap();
        }

        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| open(disk.path()).catalog().unwrap());
            }
        });
    }
}

#[test]
fn only_the_choices_of_the_viewer_stay_when_the_rest_is_forgotten() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let key = |title: &str| TitleKey::new(TitleKind::Movie, title, None);
    for (title, state, id) in [
        ("Found", MatchState::Sure, Some(1)),
        ("Picked", MatchState::Picked, Some(2)),
        ("Unsure", MatchState::Unsure, None),
        ("Lost", MatchState::NotFound, None),
        ("Kept", MatchState::Kept, None),
    ] {
        store.save_match(&key(title), saved(state, id)).unwrap();
    }
    let about = CatalogTitle {
        id: 1,
        title: "Found".to_owned(),
        ..CatalogTitle::default()
    };
    let dated = Dated {
        value: about,
        read_at: i64::MAX,
    };
    store.save_title(TitleKind::Movie, &dated).unwrap();

    store.forget_all_but_choices().unwrap();

    let left = store.catalog().unwrap();
    let mut matches: Vec<_> = left.matches.keys().map(|key| key.name.as_str()).collect();
    matches.sort_unstable();
    assert_eq!(matches, ["kept", "picked"]);
    assert!(left.titles.is_empty());
}
