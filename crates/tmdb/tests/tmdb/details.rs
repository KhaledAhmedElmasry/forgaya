//! Descriptions, wide pictures and the episodes of a series.

use forgaya_actions::{CatalogError, PictureKind, SeriesDetails, TitleCatalog};
use forgaya_core::{CatalogEpisode, CatalogTitle, GuideEpisode, TitleKind};

use super::server::{Answer, Server};
use super::{KEY, tmdb};

/// A series in the shape of TMDB's documentation, with this in the place of its status
/// and its seasons.
fn series_with(status: &str, seasons: &str) -> Answer {
    let list = r#""seasons": [{"air_date": "2008-01-20", "episode_count": 7, "id": 1,
        "name": "Season 1", "overview": "", "poster_path": null, "season_number": 1,
        "vote_average": 8.3}],"#;
    // A test can bring a list of its own.
    let list = if seasons.contains(r#""seasons":"#) {
        ""
    } else {
        list
    };
    Answer::json(&format!(
        r#"{{
          "adult": false, "backdrop_path": "/wide.jpg", "created_by": [], "episode_run_time": [],
          "first_air_date": "2008-01-20", "genres": [], "homepage": "", "id": 5,
          "in_production": false, "languages": ["en"], "last_air_date": "2013-09-29",
          "last_episode_to_air": {{"id": 62161, "name": "The Pier", "overview": "",
            "episode_number": 16, "runtime": 56, "season_number": 5, "still_path": "/x.jpg"}},
          "name": "Harbor Patrol", "next_episode_to_air": null, "networks": [],
          "number_of_episodes": 62, "number_of_seasons": 5, "original_name": "Harbor Patrol",
          "overview": "Two boats keep a harbor safe.", "popularity": 1.5, "poster_path": "/h.jpg",
          {list}
          "status": {status}, "tagline": "", "type": "Scripted", "vote_count": 20 {seasons}
        }}"#
    ))
}

#[test]
fn a_movie_comes_with_its_description_wide_picture_and_length() {
    let server = Server::with(vec![Answer::json(
        r#"{"id": 550, "title": "Copper Tide", "backdrop_path": "/wide.jpg",
            "overview": "A tide.", "runtime": 139, "status": "Released"}"#,
    )]);

    let about = tmdb(&server).title(TitleKind::Movie, 550).unwrap().about;

    assert_eq!(about.overview.as_deref(), Some("A tide."));
    assert_eq!(about.backdrop.as_deref(), Some("/wide.jpg"));
    assert_eq!((about.minutes, about.last_year), (Some(139), None));
}

#[test]
fn a_description_or_a_length_that_is_not_filled_in_is_none() {
    for odd in [
        r#""overview": "", "runtime": 0, "backdrop_path": null"#,
        r#""overview": null, "runtime": null"#,
        r#""overview": "  ", "runtime": 9999999"#,
    ] {
        let answer = format!(r#"{{"id": 5, "title": "Alone", {odd}}}"#);
        let server = Server::with(vec![Answer::json(&answer)]);

        let about = tmdb(&server).title(TitleKind::Movie, 5).unwrap().about;

        let expected = CatalogTitle {
            id: 5,
            title: "Alone".to_owned(),
            ..CatalogTitle::default()
        };
        assert_eq!(about, expected, "{odd}");
    }
}

#[test]
fn only_a_series_that_has_ended_has_a_last_year() {
    for (status, last_year) in [
        (r#""Ended""#, Some(2013)),
        (r#""Canceled""#, Some(2013)),
        (r#""Returning Series""#, None),
        ("null", None),
    ] {
        let server = Server::with(vec![series_with(status, "")]);

        let about = tmdb(&server).title(TitleKind::Series, 5).unwrap().about;

        assert_eq!(about.last_year, last_year, "{status}");
        assert_eq!(about.year, Some(2008));
    }
}

#[test]
fn a_series_comes_with_the_seasons_that_were_asked_for_in_one_question() {
    let server = Server::with(vec![series_with(
        r#""Ended""#,
        r#", "season/0": {"_id": "a", "episodes": [], "name": "Specials", "season_number": 0},
        "season/2": {
          "_id": "5256c89f19c2956ff6046d47", "air_date": "2009-03-08",
          "episodes": [
            {"air_date": "2009-03-08", "episode_number": 1, "episode_type": "standard",
             "id": 63056, "name": "Low Water", "overview": "The tide goes out.",
             "production_code": "", "runtime": 48, "season_number": 2, "show_id": 5,
             "still_path": "/low.jpg", "vote_average": 8.1, "vote_count": 9,
             "crew": [{"job": "Director", "name": "Someone"}], "guest_stars": []},
            {"episode_number": 2, "name": "High Water", "overview": "", "runtime": null,
             "season_number": 2, "still_path": null}
          ],
          "name": "Season 2", "overview": "", "id": 3624, "poster_path": null, "season_number": 2
        }"#,
    )]);

    let details = tmdb(&server).series(5, &[0, 2]).unwrap();

    assert_eq!(
        server.asked(),
        [format!(
            "GET /3/tv/5?language=en-US&append_to_response=season%2F0%2Cseason%2F2&api_key={KEY}"
        )]
    );
    assert_eq!(
        details,
        SeriesDetails {
            about: CatalogTitle {
                id: 5,
                title: "Harbor Patrol".to_owned(),
                year: Some(2008),
                poster: Some("/h.jpg".to_owned()),
                collection: None,
                overview: Some("Two boats keep a harbor safe.".to_owned()),
                backdrop: Some("/wide.jpg".to_owned()),
                minutes: None,
                last_year: Some(2013),
            },
            episodes: vec![
                CatalogEpisode {
                    season: 2,
                    number: 1,
                    title: Some("Low Water".to_owned()),
                    overview: Some("The tide goes out.".to_owned()),
                    still: Some("/low.jpg".to_owned()),
                    minutes: Some(48),
                },
                CatalogEpisode {
                    season: 2,
                    number: 2,
                    title: Some("High Water".to_owned()),
                    ..CatalogEpisode::default()
                },
            ],
        }
    );
}

// TMDB takes at most 20 in one question.
#[test]
fn a_long_series_is_asked_for_in_several_questions() {
    let season =
        |number: u16| format!(r#", "season/{number}": {{"episodes": [{{"episode_number": 1}}]}}"#);
    let server = Server::with(vec![
        series_with("null", &season(20)),
        series_with("null", &season(21)),
    ]);
    let seasons: Vec<_> = (1..=21).collect();

    let details = tmdb(&server).series(5, &seasons).unwrap();

    let asked = server.asked();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].matches("season%2F").count(), 20);
    assert_eq!(asked[1].matches("season%2F").count(), 1);
    let places: Vec<_> = details
        .episodes
        .iter()
        .map(|episode| (episode.season, episode.number))
        .collect();
    assert_eq!(places, [(20, 1), (21, 1)]);
}

#[test]
fn a_series_can_be_asked_for_without_any_season() {
    let server = Server::with(vec![series_with("null", "")]);

    let details = tmdb(&server).series(5, &[]).unwrap();

    assert_eq!(
        server.asked(),
        [format!("GET /3/tv/5?language=en-US&api_key={KEY}")]
    );
    assert_eq!(details.about.title, "Harbor Patrol");
}

// People fill TMDB in by hand, so one odd entry must not hide all the others.
#[test]
fn an_odd_season_or_episode_is_left_out() {
    let server = Server::with(vec![series_with(
        "null",
        r#", "season/1": {"success": false, "status_code": 34, "status_message": "Not found."},
        "season/2": null, "season/x": {"episodes": [{"episode_number": 1}]},
        "season/3": {"episodes": null},
        "season/4": {"episodes": [
            null, {}, {"episode_number": null, "name": "Lost"}, {"episode_number": -1},
            {"episode_number": 3, "name": null, "runtime": "long"},
            {"episode_number": 4, "name": "Slack Tide", "overview": null}
        ]}"#,
    )]);

    let episodes = tmdb(&server).series(5, &[1, 2, 3, 4]).unwrap().episodes;

    assert_eq!(
        episodes,
        [CatalogEpisode {
            season: 4,
            number: 4,
            title: Some("Slack Tide".to_owned()),
            ..CatalogEpisode::default()
        }]
    );
}

#[test]
fn a_series_that_is_gone_or_has_no_name_is_a_problem() {
    let server = Server::with(vec![Answer::status(404), Answer::json(r#"{"id": 5}"#)]);
    let tmdb = tmdb(&server);

    assert_eq!(tmdb.series(5, &[1]), Err(CatalogError::Gone));
    assert!(matches!(
        tmdb.series(5, &[1]),
        Err(CatalogError::Strange(_))
    ));
}

#[test]
fn each_kind_of_picture_has_its_own_size() {
    let picture = Answer {
        status: 200,
        headers: "",
        body: vec![1],
    };
    let server = Server::with(vec![picture]);
    let tmdb = tmdb(&server);

    for kind in [
        PictureKind::Poster,
        PictureKind::Backdrop,
        PictureKind::Still,
    ] {
        assert_eq!(tmdb.picture(kind, "/a.jpg"), Ok(vec![1]));
    }

    assert_eq!(
        server.asked(),
        [
            "GET /t/p/w342/a.jpg",
            "GET /t/p/w1280/a.jpg",
            "GET /t/p/w300/a.jpg",
        ]
    );
}

// The seasons of a series are long, and shrink to about a tenth.
#[test]
fn answers_may_come_compressed() {
    // `{"id":5,"title":"Alone"}`
    let body = include_bytes!("alone.json.gz").to_vec();
    let server = Server::with(vec![Answer {
        status: 200,
        headers: "Content-Encoding: gzip\r\n",
        body,
    }]);

    let details = tmdb(&server).title(TitleKind::Movie, 5).unwrap();

    assert_eq!(details.about.title, "Alone");
}

// Everyone who worked on an episode is named in it, so this is much more than any
// other answer.
#[test]
fn twenty_long_seasons_fit_in_one_answer() {
    let padding = " ".repeat(11 * 1024 * 1024);
    let server = Server::with(vec![series_with("null", &padding)]);

    assert!(tmdb(&server).series(5, &[1]).is_ok());
}

#[test]
fn the_guide_of_a_series_has_all_its_episodes_and_their_dates() {
    let server = Server::with(vec![series_with(
        r#""Returning Series""#,
        r#", "seasons": [{"season_number": 0}, {"season_number": 1}, {"season_number": 2}],
        "season/1": {"episodes": [
            {"episode_number": 1, "name": "Low Water", "air_date": "2009-03-08"},
            {"episode_number": 2, "name": "", "air_date": ""}]},
        "season/2": {"episodes": [{"episode_number": 1, "air_date": null}]}"#,
    )]);

    let guide = tmdb(&server).guide(5).unwrap();

    let episode = |season, number, title: Option<&str>, released: Option<&str>| GuideEpisode {
        season,
        number,
        title: title.map(str::to_owned),
        released: released.map(str::to_owned),
    };
    assert_eq!(
        guide,
        [
            episode(1, 1, Some("Low Water"), Some("2009-03-08")),
            episode(1, 2, None, None),
            episode(2, 1, None, None),
        ]
    );
    let asked = server.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("season%2F1%2C") && asked[0].contains("season%2F20&"));
}

// Some shows call their seasons by the year.
#[test]
fn the_guide_asks_again_only_for_seasons_that_were_not_in_the_first_answer() {
    let season =
        |number: u16| format!(r#""season/{number}": {{"episodes": [{{"episode_number": 1}}]}}"#);
    let server = Server::with(vec![
        series_with(
            "null",
            &format!(
                r#", "seasons": [{{"season_number": 1}}, {{"season_number": 2024}}], {}"#,
                season(1)
            ),
        ),
        series_with("null", &format!(", {}", season(2024))),
    ]);

    let guide = tmdb(&server).guide(5).unwrap();

    let seasons: Vec<_> = guide.iter().map(|episode| episode.season).collect();
    assert_eq!(seasons, [1, 2024]);
    let asked = server.asked();
    assert_eq!(asked.len(), 2);
    assert!(asked[1].contains("append_to_response=season%2F2024&"));
}
