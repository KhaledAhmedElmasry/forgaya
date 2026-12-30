use std::fs::{self, File};
use std::thread;
use std::time::Duration;

use forgaya_actions::{Dated, PosterFolder};
use forgaya_core::{CatalogTitle, TitleKind, Universes};
use serde_json::{Value, json};
use tempfile::TempDir;

mod details;

use super::fake_tmdb::FakeTmdb;
use super::*;
use crate::memory_vault::MemoryVault;
use crate::messages::{KeyMessage, TitleKindMessage};

/// A disk with these files, and the app installed for the first time.
fn app_with(files: &[&str]) -> (TempDir, AppLibrary) {
    let disk = tempfile::tempdir().unwrap();
    for file in files {
        let path = disk.path().join("Media").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        File::create(path).unwrap();
    }
    let app = start(&disk, "http://127.0.0.1:1");
    (disk, app)
}

/// Starts the app with what it saved before. TMDB is at `tmdb`.
fn start(disk: &TempDir, tmdb: &str) -> AppLibrary {
    AppLibrary::new(AppParts {
        data: disk.path().join("app data"),
        vault: Box::new(MemoryVault::default()),
        tmdb: Addresses {
            answers: format!("{tmdb}/3"),
            pictures: format!("{tmdb}/t/p"),
        },
        find_player: Box::new(|| None),
        universes: Universes::from_list("# Harbor\n2008 Harbor Patrol\n2010 Night Watch\n"),
    })
}

fn folders(disk: &TempDir) -> FoldersMessage {
    FoldersMessage {
        main: disk.path().join("Media").to_str().unwrap().to_owned(),
        movies: "Films".to_owned(),
        series: "Shows".to_owned(),
    }
}

/// A movie that TMDB was not asked about yet.
fn file_only(title: &str, year: u16, path: &str) -> Value {
    json!({
        "key": {
            "kind": "movie",
            "name": title.to_lowercase().replace(' ', ""),
            "year": year,
        },
        "path": path,
        "title": title,
        "year": year,
        "poster": null,
        "backdrop": null,
        "overview": null,
        "state": "waiting",
        "fileTitle": title,
        "isPutAway": false,
        "tmdbId": null,
        "minutes": null,
        "watch": untouched(),
        "versions": [{ "path": path, "size": 0 }],
    })
}

/// What was never played.
fn untouched() -> Value {
    json!({ "watched": false, "position": null, "version": null, "changedAt": 0 })
}

/// The library without what is different on every run: the times of the files.
fn without_times(mut library: Value) -> Value {
    fn clear(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                fields.remove("addedAt");
                fields.values_mut().for_each(clear);
            }
            Value::Array(values) => values.iter_mut().for_each(clear),
            _ => {}
        }
    }
    clear(&mut library);
    library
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
    let library = without_times(json_of(&app.saved().unwrap().unwrap()));

    assert_eq!(check["added"], 5);
    assert_eq!(check["unreadable"], json!([]));
    assert!(check["milliseconds"].is_u64());
    assert_eq!(
        library,
        json!({
            "folders": folders(&disk),
            "movies": [
                { "set": {
                    "id": "folder Lantern",
                    "name": "Lantern",
                    "poster": null,
                    "movies": [
                        file_only("Lantern", 2001, "Lantern/Lantern (2001).mkv"),
                        file_only("Lantern II", 2004, "Lantern/Lantern II (2004).mkv"),
                    ],
                    "missing": [],
                } },
                { "movie": file_only("Paper Boats", 2011, "Paper Boats (2011).mkv") },
            ],
            "series": [{
                "key": { "kind": "series", "name": "tide", "year": null },
                "title": "Tide",
                "year": null,
                "poster": null,
                "backdrop": null,
                "overview": null,
                "state": "waiting",
                "fileTitle": "Tide",
                "isPutAway": false,
        "tmdbId": null,
                "lastYear": null,
                "next": { "season": 1, "episode": 1 },
                "missing": [],
                "seasons": [{
                    "number": 1,
                    "episodes": [{
                        "first": 1,
                        "last": 2,
                        "title": null,
                        "still": null,
                        "minutes": null,
                        "watch": untouched(),
                        "versions": [{ "path": "Tide/Season 1/Tide S01E01-E02.mkv", "size": 0 }],
                    }],
                    "zips": 0,
                }],
            }],
            "universes": [],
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

    let restarted = start(&disk, "http://127.0.0.1:1");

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

const KEY: &str = "0123456789abcdef0123456789abcdef";

/// TMDB with a set of three made-up movies, and two movies of one name.
fn tmdb() -> FakeTmdb {
    let lantern = |id: u32, title: &str, date: &str| {
        json!({
            "id": id, "title": title, "original_title": title, "release_date": date,
            "poster_path": format!("/{id}.jpg"), "vote_count": 100,
            "belongs_to_collection": { "id": 70, "name": "Lantern Collection" },
        })
    };
    let loose = |id: u32, date: &str| {
        json!({
            "id": id, "title": "Loose Ends", "original_title": "Loose Ends",
            "release_date": date, "poster_path": format!("/{id}.jpg"), "vote_count": 100,
        })
    };
    let first = lantern(1, "Lantern", "2001-03-01");
    let second = lantern(2, "Lantern II: The Wick", "2004-03-01");
    let third = lantern(3, "Lantern III", "2007-03-01");

    FakeTmdb::start(vec![
        ("/3/authentication", json!({ "success": true })),
        (
            "/3/search/movie?query=Lantern%20II&",
            json!({ "results": [] }),
        ),
        (
            "/3/search/movie?query=Lantern&",
            json!({ "results": [first, third] }),
        ),
        (
            "/3/search/movie?query=Loose%20Ends&",
            json!({ "results": [loose(8, "2001-01-01"), loose(9, "2014-01-01")] }),
        ),
        ("/3/search/tv?", json!({ "results": [] })),
        ("/3/movie/1?", first.clone()),
        ("/3/movie/2?", second.clone()),
        ("/3/movie/8?", loose(8, "2001-01-01")),
        ("/3/movie/9?", loose(9, "2014-01-01")),
        (
            "/3/collection/70?",
            json!({
                "id": 70, "name": "Lantern Collection", "poster_path": "/70.jpg",
                "parts": [first, second, third],
            }),
        ),
        ("/t/p/w342/", json!("a picture")),
    ])
}

/// The app after its folders were chosen and scanned.
fn scanned(tmdb: &FakeTmdb) -> (TempDir, AppLibrary) {
    let (disk, _) = app_with(&[
        "Films/Lantern (2001).mkv",
        "Films/Lantern II (2004).mkv",
        "Films/Loose Ends.mkv",
        "Shows/Tide/S01E01.mkv",
    ]);
    let app = start(&disk, &tmdb.address);
    app.choose(&folders(&disk)).unwrap();
    app.check().unwrap();
    (disk, app)
}

fn library(app: &AppLibrary) -> Value {
    json_of(&app.saved().unwrap().unwrap())
}

#[test]
fn a_key_is_checked_before_it_is_saved() {
    let refusing = FakeTmdb::start(vec![]).refusing();
    let (_disk, app) = scanned(&refusing);

    assert_eq!(app.save_key(KEY), Err(Problem::KeyRefused));
    assert_eq!(app.save_key("  "), Err(Problem::KeyRefused));
    assert!(!app.has_key().unwrap());
    assert_eq!(app.match_titles(&|_| {}).err(), Some(Problem::NoKey));

    let tmdb = tmdb();
    let (_disk, app) = scanned(&tmdb);
    app.save_key(&format!(" {KEY}\n")).unwrap();
    assert!(app.has_key().unwrap());
}

#[test]
fn names_and_posters_come_from_tmdb_and_stay_without_it() {
    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();

    let end = json_of(&app.match_titles(&|_| {}).unwrap());

    assert_eq!(end, json!({ "done": 4, "total": 4 }));
    let shown = library(&app);
    // It is of a set, but the file after it could be the part that is missing.
    let lantern = &shown["movies"][0]["movie"];
    assert_eq!(lantern["title"], "Lantern");
    assert_eq!(lantern["state"], "sure");
    assert_eq!(shown["movies"][1]["movie"]["title"], "Lantern II");
    assert_eq!(shown["movies"][1]["movie"]["state"], "notFound");
    assert_eq!(shown["movies"][2]["movie"]["state"], "unsure");
    assert_eq!(shown["series"][0]["state"], "notFound");

    let poster = lantern["poster"].as_str().unwrap();
    assert_eq!(fs::read_to_string(poster).unwrap(), "\"a picture\"");

    drop(tmdb);
    let offline = start(&disk, "http://127.0.0.1:1");
    assert_eq!(library(&offline), shown);
}

#[test]
fn the_viewer_finds_and_picks_a_title_and_then_the_set_is_right() {
    let tmdb = tmdb();
    let (_disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();
    let key: KeyMessage =
        serde_json::from_value(library(&app)["movies"][1]["movie"]["key"].clone()).unwrap();

    let hits = json_of(&app.search(TitleKindMessage::Movie, "Lantern").unwrap());
    assert_eq!(hits[1]["id"], 3);
    assert_eq!(hits[1]["title"], "Lantern III");
    assert_eq!(hits[1]["year"], 2007);
    assert!(fs::exists(hits[1]["poster"].as_str().unwrap()).unwrap());

    app.pick(&key, 2).unwrap();

    let set = &library(&app)["movies"][0]["set"];
    assert_eq!(set["id"], "tmdb 70");
    assert_eq!(set["name"], "Lantern");
    assert_eq!(set["movies"][1]["title"], "Lantern II: The Wick");
    assert_eq!(set["movies"][1]["fileTitle"], "Lantern II");
    assert_eq!(set["movies"][1]["state"], "picked");
    assert_eq!(set["missing"][0]["title"], "Lantern III");
    assert_eq!(set["missing"][0]["year"], 2007);
    assert!(set["missing"][0]["poster"].is_string());
}

#[test]
fn a_file_name_can_be_kept() {
    let tmdb = tmdb();
    let (_disk, app) = scanned(&tmdb);
    let key: KeyMessage =
        serde_json::from_value(library(&app)["movies"][2]["movie"]["key"].clone()).unwrap();

    app.keep_name(&key).unwrap();

    let movie = &library(&app)["movies"][2]["movie"];
    assert_eq!(
        (&movie["title"], &movie["state"]),
        (&json!("Loose Ends"), &json!("kept"))
    );
}

// TMDB's terms: who stops using it has to delete what came from it.
#[test]
fn without_a_key_everything_from_tmdb_goes_but_the_choices_stay() {
    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();
    let second: KeyMessage =
        serde_json::from_value(library(&app)["movies"][1]["movie"]["key"].clone()).unwrap();
    app.pick(&second, 2).unwrap();
    let posters = disk.path().join("app data/posters");
    assert!(fs::read_dir(&posters).unwrap().count() > 0);

    app.forget_key().unwrap();

    assert!(!app.has_key().unwrap());
    assert_eq!(fs::read_dir(&posters).unwrap().count(), 0);
    let shown = library(&app);
    assert_eq!(shown["movies"][0]["movie"]["title"], "Lantern");
    assert_eq!(shown["movies"][0]["movie"]["poster"], Value::Null);
    // What the rules found is from TMDB too, so nothing asks for help about it.
    assert_eq!(shown["movies"][0]["movie"]["state"], "waiting");
    assert_eq!(shown["movies"][1]["movie"]["state"], "picked");
    assert_eq!(shown["movies"][2]["movie"]["state"], "waiting");

    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();
    let set = &library(&app)["movies"][0]["set"];
    assert_eq!(set["movies"][0]["state"], "sure");
    assert_eq!(set["movies"][1]["title"], "Lantern II: The Wick");
    assert_eq!(set["movies"][1]["state"], "picked");
}

#[test]
fn posters_that_are_no_longer_shown_go_at_the_next_start() {
    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();
    app.search(TitleKindMessage::Movie, "Loose Ends").unwrap();
    let there = |name: &str| fs::exists(disk.path().join("app data/posters").join(name)).unwrap();
    assert!(there("8.jpg") && there("1.jpg"));

    start(&disk, &tmdb.address).check().unwrap();

    assert!(!there("8.jpg") && there("1.jpg"));
}

// The window that shows it or a virus scanner can hold a picture for a moment.
#[cfg(windows)]
#[test]
fn a_picture_that_is_in_use_does_not_stop_a_check_of_the_folders() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    app.posters.save("/1.jpg", b"a picture").unwrap();
    let unused = disk.path().join("app data/posters/unused.jpg");
    fs::write(&unused, "a picture").unwrap();
    let in_use = File::options().read(true).share_mode(0).open(&unused);

    start(&disk, &tmdb.address).check().unwrap();

    drop(in_use);
    start(&disk, &tmdb.address).check().unwrap();
    assert!(!unused.exists());
}

fn key_of(movie: &Value) -> KeyMessage {
    serde_json::from_value(movie["key"].clone()).unwrap()
}

#[test]
fn a_choice_made_while_titles_are_matched_stays() {
    const SEARCH: &str = "/3/search/movie?query=Loose%20Ends&";
    let tmdb = tmdb();
    let (_disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();
    let key = key_of(&library(&app)["movies"][2]["movie"]);

    tmdb.hold(SEARCH);
    thread::scope(|scope| {
        let matching = scope.spawn(|| app.match_titles(&|_| {}).unwrap());
        tmdb.wait_for(SEARCH);
        app.pick(&key, 9).unwrap();
        tmdb.release();
        matching.join().unwrap();
    });

    let movie = &library(&app)["movies"][2]["movie"];
    assert_eq!(
        (&movie["state"], &movie["year"]),
        (&json!("picked"), &json!(2014))
    );
}

/// Nothing of TMDB may be left, whatever was going on when the key was removed.
fn assert_nothing_of_tmdb(disk: &TempDir, app: &AppLibrary) {
    let posters = disk.path().join("app data/posters");
    let left: Vec<_> = fs::read_dir(posters).into_iter().flatten().collect();
    assert!(left.is_empty(), "{left:?}");
    let catalog = app.store().unwrap().catalog().unwrap();
    assert!(catalog.titles.is_empty(), "{:?}", catalog.titles);
    assert!(catalog.collections.is_empty(), "{:?}", catalog.collections);
    assert!(catalog.episodes.is_empty(), "{:?}", catalog.episodes);
}

#[test]
fn removing_the_key_waits_for_a_choice_and_a_search_that_are_going_on() {
    type Work = fn(&AppLibrary);
    let work: [(&str, Work); 3] = [
        ("/3/movie/9?", |app| {
            let key = key_of(&library(app)["movies"][2]["movie"]);
            app.pick(&key, 9).unwrap();
        }),
        ("/3/search/movie?query=Loose%20Ends&", |app| {
            app.search(TitleKindMessage::Movie, "Loose Ends").unwrap();
        }),
        ("/t/p/w342/", |app| {
            app.match_titles(&|_| {}).unwrap();
        }),
    ];

    for (question, work) in work {
        let tmdb = tmdb();
        let (disk, app) = scanned(&tmdb);
        app.save_key(KEY).unwrap();

        tmdb.hold(question);
        thread::scope(|scope| {
            scope.spawn(|| work(&app));
            tmdb.wait_for(question);
            let forgetting = scope.spawn(|| app.forget_key().unwrap());
            // Long enough to finish, if it does not wait.
            thread::sleep(Duration::from_millis(100));
            tmdb.release();
            forgetting.join().unwrap();
        });

        assert_nothing_of_tmdb(&disk, &app);
    }
}

// The key can also be removed in the settings of Windows.
#[test]
fn what_is_too_old_goes_even_without_a_key() {
    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    let old = Dated {
        value: CatalogTitle {
            id: 1,
            poster: Some("/1.jpg".to_owned()),
            ..CatalogTitle::default()
        },
        read_at: 0,
    };
    app.store()
        .unwrap()
        .save_title(TitleKind::Movie, &old)
        .unwrap();
    app.posters.save("/1.jpg", b"old").unwrap();

    start(&disk, &tmdb.address).check().unwrap();

    assert_nothing_of_tmdb(&disk, &app);
}

// A picture that fails once stays broken on the screen, even when it comes later.
#[test]
fn a_poster_is_shown_only_once_it_is_on_the_disk() {
    let tmdb = tmdb();
    let (disk, app) = scanned(&tmdb);
    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();
    assert!(library(&app)["movies"][0]["movie"]["poster"].is_string());

    fs::remove_file(disk.path().join("app data/posters/1.jpg")).unwrap();

    assert_eq!(library(&app)["movies"][0]["movie"]["poster"], Value::Null);
}
