//! Descriptions, wide pictures and episodes, from TMDB to the screen.

use rusqlite::Connection;

use super::*;

/// TMDB with one movie, and one series of a special and two seasons.
fn harbor() -> FakeTmdb {
    let episode = |season: u16, number: u16| {
        json!({
            "episode_number": number, "season_number": season, "runtime": 42,
            "name": format!("Watch {number}"), "air_date": "2008-01-20", "overview": "Something happens.",
            "still_path": format!("/s{season}e{number}.jpg"),
        })
    };
    let series = json!({
        "id": 5, "name": "Harbor Patrol", "original_name": "Harbor Patrol",
        "first_air_date": "2008-01-20", "last_air_date": "2013-09-29", "status": "Ended",
        "poster_path": "/5.jpg", "backdrop_path": "/wide5.jpg", "overview": "Two boats.",
        "season/0": { "episodes": [episode(0, 1)] },
        "season/1": { "episodes": [episode(1, 1), episode(1, 2), episode(1, 3)] },
        "season/2": { "episodes": [episode(2, 1)] },
    });
    let movie = json!({
        "id": 1, "title": "Paper Boats", "original_title": "Paper Boats", "runtime": 139,
        "release_date": "2011-07-12", "poster_path": "/1.jpg", "backdrop_path": "/wide1.jpg",
        "overview": "Two boats of paper.",
    });

    FakeTmdb::start(vec![
        ("/3/authentication", json!({ "success": true })),
        ("/3/search/movie?", json!({ "results": [movie] })),
        ("/3/search/tv?", json!({ "results": [series] })),
        ("/3/movie/1?", movie.clone()),
        ("/3/tv/5?", series.clone()),
        ("/t/p/", json!("a picture")),
    ])
}

fn harbor_app(tmdb: &FakeTmdb) -> (TempDir, AppLibrary) {
    harbor_app_with(
        tmdb,
        &[
            "Films/Paper Boats (2011).mkv",
            "Shows/Harbor Patrol/S00E01.mkv",
            "Shows/Harbor Patrol/S01E02.mkv",
            "Shows/Harbor Patrol/S01E09.mkv",
        ],
    )
}

fn harbor_app_with(tmdb: &FakeTmdb, files: &[&str]) -> (TempDir, AppLibrary) {
    let (disk, _) = app_with(files);
    let app = start(&disk, &tmdb.address);
    app.choose(&folders(&disk)).unwrap();
    app.check().unwrap();
    app.save_key(KEY).unwrap();
    (disk, app)
}

fn pictures(disk: &TempDir) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(disk.path().join("app data/posters"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

const ALL_PICTURES: [&str; 6] = [
    "1.jpg",
    "5.jpg",
    "s0e1.jpg",
    "s1e2.jpg",
    "wide1.jpg",
    "wide5.jpg",
];

/// What the page of the only series asks for when it opens.
fn overviews(app: &AppLibrary) -> Value {
    let key = library(app)["series"][0]["key"].take();
    let key: KeyMessage = serde_json::from_value(key).unwrap();
    json_of(&app.episode_overviews(&key).unwrap())
}

#[test]
fn descriptions_wide_pictures_and_episodes_are_on_the_screen_and_stay() {
    let tmdb = harbor();
    let (disk, app) = harbor_app(&tmdb);

    app.match_titles(&|_| {}).unwrap();

    let shown = library(&app);
    let movie = &shown["movies"][0]["movie"];
    assert_eq!(movie["overview"], "Two boats of paper.");
    assert_eq!(movie["minutes"], 139);
    assert!(fs::exists(movie["backdrop"].as_str().unwrap()).unwrap());
    let series = &shown["series"][0];
    assert_eq!(series["overview"], "Two boats.");
    assert_eq!(series["lastYear"], 2013);
    assert!(series["backdrop"].is_string());
    let special = &series["seasons"][0]["episodes"][0];
    assert_eq!(special["title"], "Watch 1");
    let [second, unknown] = &series["seasons"][1]["episodes"].as_array().unwrap()[..] else {
        panic!("{series}")
    };
    assert_eq!(second["title"], "Watch 2");
    // It would be most of the message, so the page of the series asks for it.
    assert_eq!(second.get("overview"), None);
    let words = |season, episode| json!({ "season": season, "episode": episode, "overview": "Something happens." });
    assert_eq!(overviews(&app), json!([words(0, 1), words(1, 2)]));
    assert_eq!(second["minutes"], 42);
    assert!(fs::exists(second["still"].as_str().unwrap()).unwrap());
    assert_eq!(unknown["title"], Value::Null);
    assert_eq!(pictures(&disk), ALL_PICTURES);
    for picture in ["/w500/5.jpg", "/w1280/wide5.jpg", "/w300/s1e2.jpg"] {
        assert!(tmdb.asked().contains(&format!("/t/p{picture}")));
    }

    // The next start tidies up, and leaves all of it.
    let restarted = start(&disk, &tmdb.address);
    restarted.check().unwrap();
    assert_eq!(library(&restarted), shown);
    assert_eq!(pictures(&disk), ALL_PICTURES);
}

#[test]
fn nothing_of_the_details_is_left_without_a_key() {
    let tmdb = harbor();
    let (disk, app) = harbor_app(&tmdb);
    app.match_titles(&|_| {}).unwrap();

    app.forget_key().unwrap();

    assert_nothing_of_tmdb(&disk, &app);
    let series = &library(&app)["series"][0];
    assert_eq!(series["overview"], Value::Null);
    assert_eq!(series["seasons"][1]["episodes"][0]["title"], Value::Null);
    assert_eq!(overviews(&app), json!([]));
}

#[test]
fn a_picture_that_is_too_old_goes_even_while_its_title_is_new() {
    let tmdb = harbor();
    let (disk, app) = harbor_app(&tmdb);
    app.match_titles(&|_| {}).unwrap();
    File::options()
        .write(true)
        .open(disk.path().join("app data/posters/s1e2.jpg"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();

    start(&disk, &tmdb.address).check().unwrap();

    assert!(!pictures(&disk).contains(&"s1e2.jpg".to_owned()));
}

#[test]
fn an_update_from_version_0_3_keeps_the_names_and_brings_the_details() {
    let tmdb = harbor();
    let (disk, _) = app_with(&[
        "Films/Paper Boats (2011).mkv",
        "Shows/Harbor Patrol/S01E02.mkv",
    ]);
    let data = disk.path().join("app data");
    fs::create_dir_all(data.join("posters")).unwrap();
    fs::write(data.join("posters/1.jpg"), "a picture").unwrap();
    let old = Connection::open(data.join("forgaya.db")).unwrap();
    old.execute_batch(include_str!(
        "../../../../crates/store/tests/version_0_3.sql"
    ))
    .unwrap();
    old.execute_batch(
        "UPDATE catalog_titles SET read_at = unixepoch();
         UPDATE catalog_collections SET read_at = unixepoch(), poster = NULL;",
    )
    .unwrap();
    drop(old);

    let app = start(&disk, &tmdb.address);
    app.choose(&folders(&disk)).unwrap();
    app.check().unwrap();

    let shown = library(&app);
    let movie = &shown["movies"][0]["movie"];
    assert_eq!(movie["title"], "Paper Boats");
    assert_eq!(movie["state"], "sure");
    assert!(movie["poster"].is_string());
    assert_eq!(movie["overview"], Value::Null);
    assert_eq!(shown["series"][0]["title"], "Harbor Patrol");

    app.save_key(KEY).unwrap();
    app.match_titles(&|_| {}).unwrap();

    let shown = library(&app);
    assert_eq!(
        shown["movies"][0]["movie"]["overview"],
        "Two boats of paper."
    );
    let series = &shown["series"][0];
    assert_eq!(
        (&series["lastYear"], &series["state"]),
        (&json!(2013), &json!("picked"))
    );
    let episode = &series["seasons"][0]["episodes"][0];
    assert_eq!(episode["title"], "Watch 2");
    assert!(episode["still"].is_string());
    // The names were there, and so was the poster of the movie.
    let asked = tmdb.asked();
    assert!(
        !asked
            .iter()
            .any(|asked| asked.contains("search/movie") || asked.ends_with("/w500/1.jpg")),
        "{asked:?}"
    );
}

#[test]
fn the_seasons_and_episodes_that_are_missing_are_on_the_screen() {
    let tmdb = harbor();
    let (_disk, app) = harbor_app_with(
        &tmdb,
        &[
            "Films/Paper Boats (2011).mkv",
            "Shows/Harbor Patrol/S01E02.mkv",
        ],
    );
    assert_eq!(library(&app)["series"][0]["missing"], json!([]));

    app.match_titles(&|_| {}).unwrap();

    assert_eq!(
        library(&app)["series"][0]["missing"],
        json!([
            {
                "number": 1,
                "isWhole": false,
                "episodes": [
                    { "number": 1, "title": "Watch 1" },
                    { "number": 3, "title": "Watch 3" },
                ],
            },
            {
                "number": 2,
                "isWhole": true,
                "episodes": [{ "number": 1, "title": "Watch 1" }],
            },
        ])
    );
}

#[test]
fn the_missing_series_of_the_same_story_world_are_on_the_screen_with_their_posters() {
    let tmdb = FakeTmdb::start(vec![
        ("/3/authentication", json!({ "success": true })),
        ("/3/search/movie?", json!({ "results": [] })),
        (
            "/3/search/tv?query=Night%20Watch&",
            json!({ "results": [{
                "id": 6, "name": "Night Watch", "original_name": "Night Watch",
                "first_air_date": "2010-05-01", "poster_path": "/6.jpg",
            }] }),
        ),
        (
            "/3/search/tv?",
            json!({ "results": [{
                "id": 5, "name": "Harbor Patrol", "original_name": "Harbor Patrol",
                "first_air_date": "2008-01-20", "poster_path": "/5.jpg",
            }] }),
        ),
        (
            "/3/tv/5?",
            json!({
                "id": 5, "name": "Harbor Patrol", "original_name": "Harbor Patrol",
                "first_air_date": "2008-01-20", "poster_path": "/5.jpg",
            }),
        ),
        ("/t/p/", json!("a picture")),
    ]);
    let (disk, app) = harbor_app(&tmdb);
    assert_eq!(library(&app)["universes"], json!([]));

    app.match_titles(&|_| {}).unwrap();

    // Another start of the app removes the pictures that nothing shows.
    let app = start(&disk, &tmdb.address);
    app.check().unwrap();
    let mut universes = library(&app)["universes"].take();
    let poster = universes[0]["missing"][0]["poster"].take();
    assert!(fs::exists(poster.as_str().unwrap()).unwrap());
    assert_eq!(
        universes,
        json!([{
            "name": "Harbor",
            "series": [{ "kind": "series", "name": "harborpatrol", "year": null }],
            "missing": [{ "title": "Night Watch", "year": 2010, "poster": null }],
        }])
    );
}
