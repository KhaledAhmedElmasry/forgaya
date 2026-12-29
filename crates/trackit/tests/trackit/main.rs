//! What Forgaya asks TrackIt, and how it reads the answers.
//!
//! No test here talks to the real TrackIt. The answers have the shape of
//! `docs/trackit.md`, with made-up titles and addresses in them.

mod scripted;

use std::collections::BTreeMap;
use std::time::Duration;

use forgaya_actions::{Account, AccountError, SignIn, TitleToSend};
use forgaya_core::{
    AccountPlace, AccountTitle, AccountVideo, EpisodePlace, PlaceToSend, PlaybackPosition,
    TitleKind, VideoToSend,
};
use forgaya_trackit::TrackIt;

use scripted::Scripted;

const EMAIL: &str = "viewer@example.com";
const PASSWORD: &str = "made-up-password";
const COOKIE: &str =
    "Set-Cookie: theme=dark; Path=/\r\nSet-Cookie: wt_session=abc.def-123; Path=/; HttpOnly\r\n";

fn position(seconds: u64, length: u64) -> PlaybackPosition {
    PlaybackPosition::new(Duration::from_secs(seconds), Duration::from_secs(length)).unwrap()
}

#[allow(clippy::unnecessary_wraps, reason = "a movie is `None`")]
fn episode(season: u16, episode: u16) -> Option<EpisodePlace> {
    Some(EpisodePlace { season, episode })
}

fn token() -> SignIn {
    SignIn::new("abc.def-123".to_owned())
}

fn refusal(code: &str, message: &str) -> String {
    format!(r#"{{"success":false,"error":{{"code":"{code}","message":"{message}"}}}}"#)
}

#[test]
fn signing_in_sends_the_password_once_and_brings_the_cookie() {
    let server = Scripted::with(200, COOKIE, r#"{"success":true,"data":{}}"#);

    let sign_in = TrackIt::new(&server.address).sign_in(EMAIL, PASSWORD);

    assert_eq!(sign_in.unwrap(), token());
    let asked = server.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].line, "POST /api/auth/login");
    assert_eq!(asked[0].cookie, None);
    let sent: serde_json::Value = serde_json::from_str(&asked[0].body).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({ "email": EMAIL, "password": PASSWORD })
    );
}

#[test]
fn a_new_account_brings_its_recovery_codes() {
    let body = r#"{"success":true,"data":{"recoveryCodes":["one-1","two-2"],"user":{}}}"#;
    let server = Scripted::with(201, COOKIE, body);

    let new = TrackIt::new(&server.address).sign_up(EMAIL, PASSWORD);
    let new = new.ok().unwrap();

    assert_eq!(server.asked()[0].line, "POST /api/auth/signup");
    assert_eq!(new.sign_in, token());
    assert_eq!(new.recovery_codes, ["one-1", "two-2"]);
}

#[test]
fn new_codes_are_asked_for_with_the_password() {
    let body = r#"{"success":true,"data":{"recoveryCodes":["one-1","two-2"]}}"#;
    let server = Scripted::with(200, "", body);

    let codes = TrackIt::new(&server.address).new_codes(&token(), PASSWORD);

    assert_eq!(codes.unwrap(), ["one-1", "two-2"]);
    let asked = &server.asked()[0];
    assert_eq!(asked.line, "POST /api/auth/recovery-codes");
    assert_eq!(asked.cookie.as_deref(), Some("wt_session=abc.def-123"));
    let sent: serde_json::Value = serde_json::from_str(&asked.body).unwrap();
    assert_eq!(sent, serde_json::json!({ "password": PASSWORD }));
}

// The old codes end with the new ones, so it counts whether that can have happened.
#[test]
fn without_new_codes_it_is_told_whether_the_old_ones_still_work() {
    for (status, body, problem) in [
        (
            403,
            refusal("WRONG_PASSWORD", "No"),
            AccountError::WrongPassword,
        ),
        (
            429,
            refusal("RATE_LIMIT_EXCEEDED", "Slow down"),
            AccountError::TooManyTries,
        ),
        (401, refusal("UNAUTHORIZED", "No"), AccountError::Ended),
        // A TrackIt that does not have the call yet.
        (404, "<html>".to_owned(), AccountError::NotReady),
        (
            503,
            refusal("SERVICE_UNAVAILABLE", ""),
            AccountError::MaybeDone,
        ),
        (500, "<html>".to_owned(), AccountError::MaybeDone),
        (200, "<html>".to_owned(), AccountError::MaybeDone),
        (
            400,
            refusal("VALIDATION_ERROR", "Password is required"),
            AccountError::Refused("Password is required".to_owned()),
        ),
    ] {
        let server = Scripted::with(status, "", &body);

        let codes = TrackIt::new(&server.address).new_codes(&token(), PASSWORD);

        assert_eq!(codes, Err(problem), "{status} {body}");
    }

    let nowhere = TrackIt::new("http://127.0.0.1:1").new_codes(&token(), PASSWORD);
    assert_eq!(nowhere, Err(AccountError::Unreachable));
}

#[test]
fn signing_out_ends_that_sign_in() {
    let server = Scripted::with(200, "", r#"{"success":true}"#);

    TrackIt::new(&server.address).sign_out(&token()).unwrap();

    let asked = &server.asked()[0];
    assert_eq!(asked.line, "POST /api/auth/logout");
    assert_eq!(asked.cookie.as_deref(), Some("wt_session=abc.def-123"));
}

#[test]
fn everything_in_the_account_is_read() {
    let server = Scripted::with(
        200,
        "",
        r#"{"success":true,"data":{
          "user":{"email":"viewer@example.com","isVerified":true},
          "items":[
            {"tmdbId":101,"mediaType":"movie","addedAt":1798000000,"changedAt":1798400000,"watched":false,
             "watchedEpisodes":[],
             "positions":[{"seconds":1660,"length":7260,"at":1798399990}]},
            {"tmdbId":102,"mediaType":"movie","changedAt":5,"watched":true,
             "watchedEpisodes":[],"positions":[]},
            {"tmdbId":202,"mediaType":"tv","changedAt":1798300000,"watched":false,
             "watchedEpisodes":[{"season":0,"ranges":[[2,2]]},{"season":1,"ranges":[[1,2],[7,7]]}],
             "positions":[
               {"season":1,"episode":6,"seconds":90,"length":2700,"at":1798299990},
               {"season":1,"episode":8,"seconds":90,"length":0,"at":1}]},
            {"tmdbId":303,"mediaType":"podcast","changedAt":1}
          ]}}"#,
    );

    let answer = TrackIt::new(&server.address).everything(&token()).unwrap();

    assert_eq!(server.asked()[0].line, "GET /api/sync");
    assert_eq!(
        server.asked()[0].cookie.as_deref(),
        Some("wt_session=abc.def-123")
    );
    assert_eq!(answer.renewed, None);
    assert!(answer.value.is_verified);
    let titles: BTreeMap<_, _> = answer.value.titles.into_iter().collect();
    let watched = AccountVideo {
        watched: true,
        place: None,
    };
    let at = |seconds, length, at| AccountVideo {
        watched: false,
        place: Some(AccountPlace {
            position: position(seconds, length),
            at,
        }),
    };
    let title = |added_at, changed_at, videos: Vec<_>| AccountTitle {
        videos: videos.into_iter().collect(),
        added_at,
        changed_at,
    };
    assert_eq!(
        titles,
        BTreeMap::from([
            (
                (TitleKind::Movie, 101),
                title(
                    Some(1_798_000_000),
                    1_798_400_000,
                    vec![(None, at(1660, 7260, 1_798_399_990))]
                )
            ),
            (
                (TitleKind::Movie, 102),
                title(None, 5, vec![(None, watched)])
            ),
            (
                (TitleKind::Series, 202),
                title(
                    None,
                    1_798_300_000,
                    vec![
                        (episode(0, 2), watched),
                        (episode(1, 1), watched),
                        (episode(1, 2), watched),
                        (episode(1, 6), at(90, 2700, 1_798_299_990)),
                        (episode(1, 7), watched),
                    ]
                )
            ),
        ])
    );
}

#[test]
fn what_changed_is_sent_and_what_did_not_is_left_out() {
    let server = Scripted::with(200, "", r#"{"success":true,"data":{"items":[]}}"#);
    let video = |episode, at, watched, place| VideoToSend {
        episode,
        at,
        watched,
        place,
    };
    let titles = [
        TitleToSend {
            number: (TitleKind::Series, 202),
            title: "Northern Lights".to_owned(),
            poster: Some("/aurora.jpg".to_owned()),
            years: Some("2015 - 2019".to_owned()),
            videos: vec![
                video(episode(1, 6), 10, Some(true), PlaceToSend::Nowhere),
                video(episode(1, 7), 20, None, PlaceToSend::At(position(61, 2700))),
            ],
            remove: false,
        },
        TitleToSend {
            number: (TitleKind::Movie, 101),
            title: "Paper Boats".to_owned(),
            poster: None,
            years: None,
            videos: vec![video(None, 30, Some(false), PlaceToSend::Unchanged)],
            remove: true,
        },
    ];

    let answer = TrackIt::new(&server.address).send(&token(), &titles);

    assert!(answer.unwrap().value.is_empty());
    let asked = &server.asked()[0];
    assert_eq!(asked.line, "POST /api/sync");
    assert_eq!(asked.cookie.as_deref(), Some("wt_session=abc.def-123"));
    let sent: serde_json::Value = serde_json::from_str(&asked.body).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({ "changes": [
            {
                "tmdbId": 202, "mediaType": "tv", "title": "Northern Lights",
                "posterPath": "/aurora.jpg", "yearRange": "2015 - 2019",
                "videos": [
                    { "season": 1, "episode": 6, "at": 10, "watched": true, "position": null },
                    { "season": 1, "episode": 7, "at": 20,
                      "position": { "seconds": 61, "length": 2700 } },
                ],
            },
            {
                "tmdbId": 101, "mediaType": "movie", "title": "Paper Boats",
                "posterPath": null, "yearRange": "",
                "videos": [{ "at": 30, "watched": false }], "remove": true,
            },
        ] })
    );
}

#[test]
fn trackit_says_whether_it_can_remove_a_title() {
    let user = r#""user":{"email":"","isVerified":false},"items":[]"#;
    for (more, can_remove) in [
        ("", false),
        (r#","canRemove":false"#, false),
        (r#","canRemove":true"#, true),
    ] {
        let body = format!(r#"{{"success":true,"data":{{{user}{more}}}}}"#);
        let server = Scripted::with(200, "", &body);

        let answer = TrackIt::new(&server.address).everything(&token());

        assert_eq!(answer.unwrap().value.can_remove, can_remove, "{more}");
    }
}

#[test]
fn a_renewed_sign_in_is_told() {
    let body = r#"{"success":true,"data":{"user":{"email":"","isVerified":false},"items":[]}}"#;
    let new = Scripted::with(200, "Set-Cookie: wt_session=new; Path=/\r\n", body);
    let same = Scripted::with(200, COOKIE, body);

    let renewed = |server: &Scripted| {
        let answer = TrackIt::new(&server.address).everything(&token());
        answer.unwrap().renewed
    };

    assert_eq!(renewed(&new), Some(SignIn::new("new".to_owned())));
    assert_eq!(renewed(&same), None);
}

#[test]
fn each_problem_with_an_account_is_told_apart() {
    let limit = refusal("RATE_LIMIT_EXCEEDED", "Slow down");
    for (status, body, problem) in [
        (
            401,
            refusal("UNAUTHORIZED", "No"),
            AccountError::WrongPassword,
        ),
        (409, refusal("CONFLICT", "Taken"), AccountError::EmailTaken),
        (
            400,
            refusal("VALIDATION_ERROR", "Use at least\\n8 letters"),
            AccountError::Refused("Use at least8 letters".to_owned()),
        ),
        (429, limit, AccountError::TooManyTries),
        (503, String::new(), AccountError::Unreachable),
        (
            404,
            "<html>".to_owned(),
            AccountError::Strange("status 404".to_owned()),
        ),
        (
            500,
            refusal("OTHER", "x"),
            AccountError::Strange("status 500".to_owned()),
        ),
        (
            200,
            "<html>".to_owned(),
            AccountError::Strange("no sign-in came with it".to_owned()),
        ),
    ] {
        let server = Scripted::with(status, "", &body);
        let trackit = TrackIt::new(&server.address);

        assert_eq!(trackit.sign_in(EMAIL, PASSWORD), Err(problem.clone()));
        assert_eq!(trackit.sign_up(EMAIL, PASSWORD).err(), Some(problem));
    }
}

#[test]
fn only_trackit_itself_can_end_a_sign_in() {
    for (status, body, problem) in [
        (401, refusal("UNAUTHORIZED", "No"), AccountError::Ended),
        // Such as the page of a hotel, or of a proxy.
        (
            401,
            "<html>".to_owned(),
            AccountError::Strange("status 401".to_owned()),
        ),
        (
            503,
            refusal("SERVICE_UNAVAILABLE", ""),
            AccountError::Unreachable,
        ),
        (429, String::new(), AccountError::Unreachable),
        (404, "<html>".to_owned(), AccountError::NotReady),
        (
            200,
            "<html>".to_owned(),
            AccountError::Strange("not what was asked for".to_owned()),
        ),
        (
            200,
            r#"{"success":true}"#.to_owned(),
            AccountError::Strange("not what was asked for".to_owned()),
        ),
    ] {
        let server = Scripted::with(status, "", &body);
        let trackit = TrackIt::new(&server.address);

        assert_eq!(trackit.everything(&token()).err(), Some(problem.clone()));
        assert_eq!(trackit.send(&token(), &[]).err(), Some(problem));
    }
}

#[test]
fn nothing_is_sent_on_to_another_address() {
    let other = Scripted::with(200, COOKIE, "{}");
    let headers = format!("Location: {}/api/auth/login\r\n", other.address);
    for status in [301, 307, 308] {
        let server = Scripted::with(status, &headers, "");

        let answer = TrackIt::new(&server.address).sign_in(EMAIL, PASSWORD);

        let problem = AccountError::Strange(format!("status {status}"));
        assert_eq!(answer, Err(problem));
    }
    assert!(other.asked().is_empty());
}

#[test]
fn without_a_connection_it_is_not_reached() {
    let trackit = TrackIt::new("http://127.0.0.1:1");

    assert_eq!(
        trackit.sign_in(EMAIL, PASSWORD),
        Err(AccountError::Unreachable)
    );
}

#[test]
fn the_password_and_the_sign_in_are_in_no_error_and_no_log() {
    let words = refusal("VALIDATION_ERROR", &format!("{PASSWORD} is too short"));
    let server = Scripted::with(400, "", &words);
    let trackit = TrackIt::new(&server.address);

    let error = trackit.sign_in(EMAIL, PASSWORD).unwrap_err();

    let told = format!("{error} {error:?} {trackit:?} {:?}", token());
    assert!(!told.contains(PASSWORD), "{told}");
    assert!(!told.contains("abc.def"), "{told}");
}

fn everything_with(items: &[serde_json::Value]) -> Result<Vec<u32>, AccountError> {
    let answer = serde_json::json!({
        "success": true,
        "data": { "user": { "email": EMAIL, "isVerified": true }, "items": items },
    });
    let server = Scripted::with(200, "", &answer.to_string());
    let everything = TrackIt::new(&server.address).everything(&token())?;
    let mut titles: Vec<_> = everything
        .value
        .titles
        .into_keys()
        .map(|(_, id)| id)
        .collect();
    titles.sort_unstable();
    Ok(titles)
}

fn series(id: u32, seasons: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "tmdbId": id, "mediaType": "tv", "changedAt": 1, "watchedEpisodes": seasons,
    })
}

// Otherwise one odd title would keep all the others from syncing, for ever.
#[test]
fn a_title_that_can_not_be_read_is_left_out_alone() {
    let titles = everything_with(&[
        series(
            1,
            &serde_json::json!([{ "season": 1, "ranges": [[1, 65_536]] }]),
        ),
        series(2, &serde_json::json!([{ "season": 1 }])),
        serde_json::json!("not a title"),
        series(3, &serde_json::json!([{ "season": 1, "ranges": [[1, 5]] }])),
    ]);

    assert_eq!(titles.unwrap(), [3]);
}

#[test]
fn a_title_with_more_episodes_than_any_series_has_is_left_out() {
    let endless = serde_json::json!([{ "season": 1, "ranges": vec![[0, 65_535]; 50_000] }]);

    let titles = everything_with(&[
        series(1, &endless),
        series(3, &serde_json::json!([{ "season": 1, "ranges": [[1, 5]] }])),
    ]);

    assert_eq!(titles.unwrap(), [3]);
}
