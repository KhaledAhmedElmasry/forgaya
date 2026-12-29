//! The questions Forgaya asks TMDB, and how it reads the answers.
//!
//! No test here talks to the real TMDB. The answers have the shape of TMDB's own
//! documentation (<https://developer.themoviedb.org/reference>), with made-up
//! titles in them.

mod details;
mod server;

use std::net::{Ipv4Addr, TcpListener};
use std::time::{Duration, Instant};

use forgaya_actions::{CatalogError, PictureKind, TitleCatalog};
use forgaya_core::{CatalogTitle, TitleKind};
use forgaya_tmdb::{Addresses, Tmdb, TmdbKey};

use server::{Answer, Server};

const KEY: &str = "0123456789abcdef0123456789abcdef";

fn tmdb(server: &Server) -> Tmdb {
    tmdb_with(server, KEY)
}

fn tmdb_with(server: &Server, key: &str) -> Tmdb {
    let addresses = Addresses {
        answers: format!("{}/3", server.address),
        pictures: format!("{}/t/p", server.address),
    };
    Tmdb::new(TmdbKey::new(key).unwrap(), addresses)
}

const SEARCH_MOVIE: &str = r#"{
  "page": 1,
  "results": [
    {
      "adult": false, "backdrop_path": "/back.jpg", "genre_ids": [18], "id": 550,
      "original_language": "fr", "original_title": "Marée de cuivre", "overview": "A tide.",
      "popularity": 73.4, "poster_path": "/pB8BM7pdSp6B6Ih7QZ4DrQ3PmJK.jpg",
      "release_date": "1999-10-15", "title": "Copper Tide", "video": false,
      "vote_average": 8.433, "vote_count": 26279
    },
    {
      "adult": false, "backdrop_path": null, "genre_ids": [], "id": 551,
      "original_language": "en", "original_title": "Copper Tide", "overview": "",
      "popularity": 0.6, "poster_path": null, "release_date": "", "title": "Copper Tide",
      "video": false, "vote_average": 0, "vote_count": 0
    }
  ],
  "total_pages": 1, "total_results": 2
}"#;

#[test]
fn a_movie_is_searched_by_name_and_year() {
    let server = Server::with(vec![Answer::json(SEARCH_MOVIE)]);

    let hits = tmdb(&server)
        .search(TitleKind::Movie, "Copper Tide & more?", Some(1999))
        .unwrap();

    assert_eq!(
        server.asked(),
        [format!(
            "GET /3/search/movie?query=Copper%20Tide%20%26%20more%3F&include_adult=false\
             &language=en-US&year=1999&api_key={KEY}"
        )]
    );
    let [first, second] = hits.as_slice() else {
        panic!("{hits:?}")
    };
    assert_eq!(first.candidate.id, 550);
    assert_eq!(first.candidate.title, "Copper Tide");
    assert_eq!(first.candidate.original_title, "Marée de cuivre");
    assert_eq!(first.candidate.year, Some(1999));
    assert_eq!(first.candidate.votes, 26_279);
    assert_eq!(
        first.poster.as_deref(),
        Some("/pB8BM7pdSp6B6Ih7QZ4DrQ3PmJK.jpg")
    );
    assert_eq!((second.candidate.year, &second.poster), (None, &None));
}

#[test]
fn a_series_is_searched_by_the_year_it_started() {
    let server = Server::with(vec![Answer::json(
        r#"{"page": 1, "results": [{
            "adult": false, "backdrop_path": null, "genre_ids": [], "id": 1396,
            "origin_country": ["US"], "original_language": "en", "original_name": "Harbor Patrol",
            "overview": "", "popularity": 494.2, "poster_path": "/h.jpg",
            "first_air_date": "2008-01-20", "name": "Harbor Patrol",
            "vote_average": 8.879, "vote_count": 11536
        }], "total_pages": 1, "total_results": 1}"#,
    )]);

    let hits = tmdb(&server)
        .search(TitleKind::Series, "Harbor", Some(2008))
        .unwrap();

    assert!(server.asked()[0].starts_with(
        "GET /3/search/tv?query=Harbor&include_adult=false&language=en-US&first_air_date_year=2008&"
    ));
    assert_eq!(hits[0].candidate.title, "Harbor Patrol");
    assert_eq!(hits[0].candidate.year, Some(2008));
    assert_eq!(hits[0].released.as_deref(), Some("2008-01-20"));
}

#[test]
fn the_details_of_a_movie_bring_its_set_and_its_other_names() {
    let server = Server::with(vec![Answer::json(
        r#"{
          "adult": false, "backdrop_path": null, "budget": 1, "genres": [],
          "belongs_to_collection": {
            "id": 70, "name": "Copper Collection", "poster_path": "/c.jpg", "backdrop_path": null
          },
          "homepage": "", "id": 550, "imdb_id": null, "original_language": "fr",
          "original_title": "Marée de cuivre", "overview": "", "popularity": 1.5,
          "poster_path": "/p.jpg", "release_date": "1999-10-15", "status": "Released",
          "title": "Copper Tide", "vote_average": 8.4, "vote_count": 26279,
          "alternative_titles": {
            "titles": [{"iso_3166_1": "US", "title": "The Copper Sea", "type": ""}]
          }
        }"#,
    )]);

    let details = tmdb(&server).title(TitleKind::Movie, 550).unwrap();

    assert_eq!(
        server.asked(),
        [format!(
            "GET /3/movie/550?language=en-US&append_to_response=alternative_titles&api_key={KEY}"
        )]
    );
    assert_eq!(
        details.about,
        CatalogTitle {
            id: 550,
            title: "Copper Tide".to_owned(),
            year: Some(1999),
            poster: Some("/p.jpg".to_owned()),
            collection: Some(70),
            ..CatalogTitle::default()
        }
    );
    assert_eq!(details.candidate.other_titles, ["The Copper Sea"]);
    assert_eq!(details.candidate.votes, 26_279);
}

#[test]
fn a_movie_without_a_set_has_none() {
    let server = Server::with(vec![Answer::json(
        r#"{"belongs_to_collection": null, "id": 5, "title": "Alone", "original_title": "Alone",
            "poster_path": null, "release_date": "2001-01-01", "vote_count": 2}"#,
    )]);

    let details = tmdb(&server).title(TitleKind::Movie, 5).unwrap();

    assert_eq!(details.about.collection, None);
}

#[test]
fn the_details_of_a_series_tell_its_last_season() {
    let server = Server::with(vec![Answer::json(
        r#"{
          "id": 1396, "name": "Harbor Patrol", "original_name": "Harbor Patrol",
          "first_air_date": "2008-01-20", "poster_path": "/h.jpg", "vote_count": 3,
          "number_of_seasons": 5, "number_of_episodes": 62,
          "seasons": [
            {"air_date": null, "episode_count": 9, "id": 1, "name": "Specials", "season_number": 0},
            {"air_date": "2008-01-20", "episode_count": 7, "id": 2, "season_number": 1},
            {"air_date": "2013-01-20", "episode_count": 7, "id": 3, "season_number": 5}
          ],
          "alternative_titles": {
            "results": [{"iso_3166_1": "DE", "title": "Hafenwache", "type": ""}]
          }
        }"#,
    )]);

    let details = tmdb(&server).title(TitleKind::Series, 1396).unwrap();

    assert!(server.asked()[0].starts_with("GET /3/tv/1396?"));
    assert_eq!(details.candidate.last_season, Some(5));
    assert_eq!(details.candidate.other_titles, ["Hafenwache"]);
    assert_eq!(details.about.title, "Harbor Patrol");
    assert_eq!(details.about.collection, None);
}

// TMDB names the parts of a set `title` in its answers and `name` in its docs.
#[test]
fn a_set_lists_its_parts_and_when_they_came_out() {
    let server = Server::with(vec![Answer::json(
        r#"{
          "id": 70, "name": "Copper Collection", "overview": "", "poster_path": "/c.jpg",
          "backdrop_path": null,
          "parts": [
            {"id": 550, "title": "Copper Tide", "media_type": "movie", "poster_path": "/p.jpg",
             "release_date": "1999-10-15"},
            {"id": 560, "name": "Copper Tide II", "media_type": "movie", "poster_path": null,
             "release_date": ""}
          ]
        }"#,
    )]);

    let collection = tmdb(&server).collection(70).unwrap();

    assert!(server.asked()[0].starts_with("GET /3/collection/70?language=en-US&"));
    assert_eq!(collection.name, "Copper Collection");
    let parts: Vec<_> = collection
        .parts
        .iter()
        .map(|part| (part.id, part.title.as_str(), part.released.as_deref()))
        .collect();
    assert_eq!(
        parts,
        [
            (550, "Copper Tide", Some("1999-10-15")),
            (560, "Copper Tide II", None)
        ]
    );
}

// People fill TMDB in by hand, so one odd entry must not hide all the others.
#[test]
fn an_entry_without_a_name_is_left_out() {
    let odd = r#"{"id": 1, "title": null, "release_date": null, "vote_count": null}, {"id": 2},
        {"id": 3, "title": "Copper Tide", "name": "Copper Tide", "poster_path": null}"#;
    let search = Answer::json(&format!(r#"{{"results": [{odd}]}}"#));
    let set = Answer::json(&format!(
        r#"{{"id": 70, "name": "Copper", "parts": [{odd}]}}"#
    ));
    let server = Server::with(vec![
        search,
        set,
        Answer::json(r#"{"id": 1, "title": null}"#),
    ]);
    let tmdb = tmdb(&server);

    let hits = tmdb.search(TitleKind::Movie, "Copper", None).unwrap();
    let parts = tmdb.collection(70).unwrap().parts;

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].candidate.id, 3);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].id, 3);
    assert!(matches!(
        tmdb.title(TitleKind::Movie, 1),
        Err(CatalogError::Strange(_))
    ));
}

#[test]
fn other_names_and_seasons_may_be_odd_too() {
    let server = Server::with(vec![Answer::json(
        r#"{"id": 5, "name": "Harbor", "seasons": [{"season_number": null}, {"season_number": 2}],
            "alternative_titles": {"results": [{"title": null}, {"title": "Hafen"}]}}"#,
    )]);

    let details = tmdb(&server).title(TitleKind::Series, 5).unwrap();

    assert_eq!(details.candidate.last_season, Some(2));
    assert_eq!(details.candidate.other_titles, ["Hafen"]);
}

#[test]
fn the_long_key_goes_in_a_header_and_never_in_the_address() {
    let server = Server::with(vec![Answer::json(r#"{"success": true, "status_code": 1}"#)]);

    tmdb_with(&server, "eyJ.made.up").check_key().unwrap();

    assert_eq!(
        server.asked(),
        ["GET /3/authentication | Bearer eyJ.made.up"]
    );
}

#[test]
fn a_poster_comes_without_the_key() {
    let picture = Answer {
        status: 200,
        headers: "Content-Type: image/jpeg\r\n",
        body: vec![0xff, 0xd8, 0x00, 0x01],
    };
    let server = Server::with(vec![picture]);

    let answer = tmdb(&server)
        .picture(PictureKind::Poster, "/pB8_-1.jpg")
        .unwrap();

    assert_eq!(answer, [0xff, 0xd8, 0x00, 0x01]);
    assert_eq!(server.asked(), ["GET /t/p/w342/pB8_-1.jpg"]);
}

#[test]
fn a_strange_poster_name_is_not_asked_for() {
    let server = Server::with(vec![Answer::status(200)]);

    for name in [
        "/../../secret.jpg",
        "poster.jpg",
        "/a/b.jpg",
        "/a.exe",
        "/",
        "/a.jpg?x",
    ] {
        assert!(
            matches!(
                tmdb(&server).picture(PictureKind::Still, name),
                Err(CatalogError::Strange(_))
            ),
            "{name}"
        );
    }
    assert_eq!(server.asked(), [] as [&str; 0]);
}

#[test]
fn each_problem_is_told_apart() {
    for (status, problem) in [
        (401, CatalogError::KeyRefused),
        (404, CatalogError::Gone),
        (503, CatalogError::Unreachable),
    ] {
        let server = Server::with(vec![Answer::status(status)]);
        assert_eq!(tmdb(&server).collection(1), Err(problem), "{status}");
    }

    let server = Server::with(vec![Answer::json("<html>a login page of a hotel</html>")]);
    assert!(matches!(
        tmdb(&server).collection(1),
        Err(CatalogError::Strange(_))
    ));

    let closed = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let nobody = Tmdb::new(
        TmdbKey::new(KEY).unwrap(),
        Addresses {
            answers: address.clone(),
            pictures: address,
        },
    );
    assert_eq!(nobody.check_key(), Err(CatalogError::Unreachable));
}

#[test]
fn no_problem_ever_contains_the_key() {
    for answer in [Answer::status(401), Answer::status(418), Answer::json("no")] {
        let server = Server::with(vec![answer]);
        let tmdb = tmdb(&server);

        let problem = tmdb.title(TitleKind::Movie, 1).unwrap_err();

        assert!(!format!("{problem} {problem:?} {tmdb:?}").contains(KEY));
    }
}

#[test]
fn it_waits_as_long_as_tmdb_asks_and_tries_again() {
    let busy = Answer {
        headers: "Retry-After: 1\r\n",
        ..Answer::status(429)
    };
    let server = Server::with(vec![busy, Answer::json(SEARCH_MOVIE)]);
    let start = Instant::now();

    let hits = tmdb(&server)
        .search(TitleKind::Movie, "Copper", None)
        .unwrap();

    assert_eq!(hits.len(), 2);
    assert!(start.elapsed() >= Duration::from_secs(1));
    assert_eq!(server.asked().len(), 2);
}

#[test]
fn it_never_asks_before_the_time_tmdb_gave_and_nobody_waits_for_a_minute() {
    let busy = Answer {
        headers: "Retry-After: 60\r\n",
        ..Answer::status(429)
    };
    let server = Server::with(vec![busy, Answer::json(SEARCH_MOVIE)]);
    let start = Instant::now();

    let answer = tmdb(&server).search(TitleKind::Movie, "Copper", None);

    assert_eq!(answer, Err(CatalogError::Unreachable));
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(server.asked().len(), 1);
}

// Otherwise all matching would stop at this one title, each time.
#[test]
fn an_answer_that_is_much_too_large_is_only_strange() {
    let huge = Answer {
        status: 200,
        headers: "",
        body: vec![b' '; 11 * 1024 * 1024],
    };
    let server = Server::with(vec![huge]);

    for problem in [
        tmdb(&server)
            .picture(PictureKind::Poster, "/a.jpg")
            .map(drop),
        tmdb(&server).collection(1).map(drop),
    ] {
        assert!(
            matches!(problem, Err(CatalogError::Strange(_))),
            "{problem:?}"
        );
    }
}

#[test]
fn the_key_does_not_follow_to_another_address() {
    let other = Server::with(vec![Answer::json(r#"{"success": true}"#)]);
    let moved = Answer {
        headers: format!("Location: {}/3/elsewhere\r\n", other.address).leak(),
        ..Answer::status(302)
    };
    let server = Server::with(vec![moved]);

    for key in [KEY, "eyJ.made.up"] {
        tmdb_with(&server, key).check_key().unwrap();
    }

    assert_eq!(other.asked(), ["GET /3/elsewhere", "GET /3/elsewhere"]);
}
