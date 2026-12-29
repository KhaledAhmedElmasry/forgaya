//! What the catalog said, in a real SQLite file that is closed and opened again.

use std::path::Path;
use std::thread;

use forgaya_actions::{Dated, LibraryFolders, LibraryStore, MatchStore, SavedMatch, SavedUniverse};
use forgaya_core::{
    CatalogEpisode, CatalogTitle, Collection, CollectionPart, EpisodePlace, GuideEpisode,
    MatchState, TitleKey, TitleKind,
};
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
            overview: Some("A tide comes in.".to_owned()),
            backdrop: Some(format!("/wide{id}.jpg")),
            minutes: Some(91),
            last_year: Some(2004),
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

fn episodes(read_at: i64, places: &[(u16, u16)]) -> Dated<Vec<CatalogEpisode>> {
    let episode = |&(season, number)| CatalogEpisode {
        season,
        number,
        title: Some(format!("Part {number}, read at {read_at}")),
        overview: Some("Something happens.".to_owned()),
        still: Some(format!("/s{season}e{number}.jpg")),
        minutes: Some(42),
    };
    Dated {
        value: places.iter().map(episode).collect(),
        read_at,
    }
}

/// The saved episodes of a series, with the time when each was read.
fn saved_episodes(store: &SqliteStore, series: u32) -> Vec<(u16, u16, i64)> {
    let catalog = store.catalog().unwrap();
    let saved = catalog.episodes.get(&series).into_iter().flatten();
    saved
        .map(|episode| (episode.value.season, episode.value.number, episode.read_at))
        .collect()
}

fn guide(read_at: i64, places: &[(u16, u16)]) -> Dated<Vec<GuideEpisode>> {
    let episodes = places.iter().map(|&(season, number)| GuideEpisode {
        season,
        number,
        title: (number > 1).then(|| format!("Part {number}")),
        released: (number > 1).then(|| "2020-01-02".to_owned()),
    });
    Dated {
        value: episodes.collect(),
        read_at,
    }
}

#[test]
fn a_newer_guide_of_a_series_replaces_the_old_one() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let others = guide(8, &[(1, 1)]);
    // A series that the catalog removed has a guide with nothing in it.
    let empty = guide(9, &[]);
    store.save_guide(4, &others).unwrap();
    store.save_guide(6, &empty).unwrap();
    store
        .save_guide(5, &guide(7, &[(1, 1), (1, 2), (3, 1)]))
        .unwrap();
    let newer = guide(10, &[(1, 1), (1, 2), (2, 1)]);

    store.save_guide(5, &newer).unwrap();

    let saved = open(disk.path()).catalog().unwrap().guides;
    assert_eq!(saved, [(4, others), (5, newer), (6, empty)].into());
}

fn universe(read_at: i64, ids: &[u32]) -> Dated<SavedUniverse> {
    let series = ids.iter().map(|&id| CollectionPart {
        id,
        title: format!("Series {id}"),
        released: (id > 1).then(|| "2020-01-02".to_owned()),
        poster: (id > 1).then(|| format!("/{id}.jpg")),
    });
    Dated {
        value: SavedUniverse {
            asked: 5,
            series: series.collect(),
        },
        read_at,
    }
}

#[test]
fn a_newer_answer_about_a_story_world_replaces_the_old_one() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let empty = universe(9, &[]);
    store.save_universe("Lanterns", &empty).unwrap();
    store
        .save_universe("Tides", &universe(7, &[1, 2, 3]))
        .unwrap();
    // The order is the one of the list.
    let newer = universe(10, &[4, 1]);

    store.save_universe("Tides", &newer).unwrap();

    let saved = open(disk.path()).catalog().unwrap().universes;
    assert_eq!(
        saved,
        [("Lanterns".to_owned(), empty), ("Tides".to_owned(), newer)].into()
    );
}

#[test]
fn the_episodes_of_a_series_come_back() {
    let disk = tempfile::tempdir().unwrap();
    let bare = CatalogEpisode {
        season: 0,
        number: 9,
        ..CatalogEpisode::default()
    };
    let read = episodes(7, &[(0, 1), (1, 1), (1, 2)]);
    {
        let mut store = open(disk.path());
        store.save_episodes(5, &read).unwrap();
        let bare = Dated {
            value: vec![bare.clone()],
            read_at: 8,
        };
        store.save_episodes(6, &bare).unwrap();
    }

    let known = open(disk.path()).catalog().unwrap().knowledge().episodes;

    assert_eq!(known.len(), 2);
    assert_eq!(known[&5], read.value);
    assert_eq!(known[&6], [bare]);
}

#[test]
fn the_descriptions_of_one_series_come_alone() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let series = |name: &str, year| TitleKey {
        kind: TitleKind::Series,
        name: name.to_owned(),
        year,
    };
    // Two folders of the same series, a remake, and a movie with the name of the series.
    let movie = TitleKey {
        kind: TitleKind::Movie,
        ..series("tide", None)
    };
    for (key, id) in [
        (series("tide", None), 5),
        (series("thetide", None), 5),
        (series("tide", Some(2020)), 6),
        (movie, 6),
    ] {
        store
            .save_match(&key, saved(MatchState::Sure, Some(id)))
            .unwrap();
    }
    let mut of_five = episodes(1, &[(2, 1), (1, 1), (1, 2)]);
    of_five.value[2].overview = None;
    store.save_episodes(5, &of_five).unwrap();
    store.save_episodes(6, &episodes(1, &[(4, 7)])).unwrap();

    let places = |key: &TitleKey| -> Vec<_> {
        let found = store.episode_overviews(key).unwrap();
        assert!(found.iter().all(|(_, words)| words == "Something happens."));
        let place = |(place, _): &(EpisodePlace, String)| (place.season, place.episode);
        found.iter().map(place).collect()
    };
    assert_eq!(places(&series("tide", None)), [(1, 1), (2, 1)]);
    assert_eq!(places(&series("thetide", None)), [(1, 1), (2, 1)]);
    assert_eq!(places(&series("tide", Some(2020))), [(4, 7)]);
    assert_eq!(places(&series("harbor", None)), []);
}

#[test]
fn an_episode_that_is_read_again_leaves_the_others_as_they_are() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    store
        .save_episodes(5, &episodes(1, &[(1, 1), (1, 2)]))
        .unwrap();

    store
        .save_episodes(5, &episodes(9, &[(1, 2), (1, 3)]))
        .unwrap();

    assert_eq!(saved_episodes(&store, 5), [(1, 1, 1), (1, 2, 9), (1, 3, 9)]);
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
    store.save_episodes(1, &episodes(99, &[(1, 1)])).unwrap();
    store.save_episodes(1, &episodes(100, &[(1, 2)])).unwrap();
    store.save_guide(1, &guide(99, &[(1, 1)])).unwrap();
    store.save_guide(2, &guide(100, &[(1, 1)])).unwrap();
    store.save_universe("Old", &universe(99, &[1])).unwrap();
    store.save_universe("New", &universe(100, &[2])).unwrap();

    store.forget_catalog_before(100).unwrap();

    let catalog = store.catalog().unwrap();
    assert_eq!(catalog.matches.len(), 1);
    assert_eq!(
        catalog.titles.keys().collect::<Vec<_>>(),
        [&(TitleKind::Movie, 2)]
    );
    assert_eq!(catalog.collections.keys().collect::<Vec<_>>(), [&71]);
    assert_eq!(saved_episodes(&store, 1), [(1, 2, 100)]);
    assert_eq!(catalog.guides, [(2, guide(100, &[(1, 1)]))].into());
    assert_eq!(
        catalog.universes,
        [("New".to_owned(), universe(100, &[2]))].into()
    );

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

#[test]
fn names_of_version_0_3_stay_and_are_known_to_lack_their_details() {
    let disk = tempfile::tempdir().unwrap();
    let old = rusqlite::Connection::open(disk.path().join("forgaya.db")).unwrap();
    old.execute_batch(include_str!("version_0_3.sql")).unwrap();
    drop(old);

    let mut store = open(disk.path());

    let catalog = store.catalog().unwrap();
    let (movie, series) = ((TitleKind::Movie, 1), (TitleKind::Series, 5));
    let boats = Dated {
        value: CatalogTitle {
            id: 1,
            title: "Paper Boats".to_owned(),
            year: Some(2011),
            poster: Some("/1.jpg".to_owned()),
            collection: Some(70),
            ..CatalogTitle::default()
        },
        read_at: 1_790_000_000,
    };
    assert_eq!(catalog.titles[&movie], boats);
    assert_eq!(catalog.titles[&series].value.title, "Harbor Patrol");
    assert_eq!(catalog.matches.len(), 3);
    assert_eq!(catalog.collections[&70].value.parts.len(), 1);
    assert_eq!(catalog.incomplete, [movie, series].into());
    assert!(catalog.episodes.is_empty());
    assert_eq!(store.folders().unwrap().unwrap().series, "Shows");

    // Reading it again brings all there is, even when that is nothing.
    store.save_title(TitleKind::Movie, &boats).unwrap();
    assert_eq!(store.catalog().unwrap().incomplete, [series].into());
}

// The screens ask for several things at once when the app starts.
#[test]
fn many_can_open_new_or_old_data_at_the_same_time() {
    for round in 0..20 {
        let disk = tempfile::tempdir().unwrap();
        let old = [
            include_str!("version_0_2.sql"),
            include_str!("version_0_3.sql"),
        ];
        if let Some(old) = old.get(round % 3) {
            let connection = rusqlite::Connection::open(disk.path().join("forgaya.db")).unwrap();
            connection.execute_batch(old).unwrap();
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
    store
        .save_episodes(5, &episodes(i64::MAX, &[(1, 1)]))
        .unwrap();
    store.save_guide(5, &guide(i64::MAX, &[(1, 1)])).unwrap();
    store
        .save_universe("Tides", &universe(i64::MAX, &[1]))
        .unwrap();

    store.forget_all_but_choices().unwrap();

    let left = store.catalog().unwrap();
    let mut matches: Vec<_> = left.matches.keys().map(|key| key.name.as_str()).collect();
    matches.sort_unstable();
    assert_eq!(matches, ["kept", "picked"]);
    assert!(left.titles.is_empty());
    assert!(left.episodes.is_empty());
    assert!(left.guides.is_empty());
    assert!(left.universes.is_empty());
}
