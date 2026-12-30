//! What Forgaya asks TrackIt, and how it reads the answers.
//!
//! No test here talks to the real TrackIt. The answers have the shape of
//! `docs/trackit.md`, with made-up titles and addresses in them.

mod scripted;

use std::collections::BTreeMap;
use std::time::Duration;

use forgaya_actions::{
    Account, AccountError, News, Notice, Permission, SignIn, SignedIn, Switch, TitleToSend, Which,
};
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

fn permission() -> Permission {
    Permission {
        code: "a-code".to_owned(),
        verifier: "a-verifier".to_owned(),
        sent_to: "http://127.0.0.1:5000/signed-in".to_owned(),
    }
}

#[test]
fn what_the_browser_brought_becomes_a_sign_in() {
    let body = r#"{"success":true,"data":{"user":{"id":"abc1","email":"viewer@example.com","isVerified":false}}}"#;
    let server = Scripted::with(200, COOKIE, body);

    let signed_in = TrackIt::new(&server.address).sign_in(&permission());

    let expected = SignedIn {
        sign_in: token(),
        email: EMAIL.to_owned(),
        number: Some("abc1".to_owned()),
        is_verified: false,
    };
    assert_eq!(signed_in.unwrap(), expected);
    let asked = server.asked();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].line, "POST /api/auth/app/session");
    assert_eq!(asked[0].cookie, None);
    let sent: serde_json::Value = serde_json::from_str(&asked[0].body).unwrap();
    let expected = serde_json::json!({
        "code": "a-code",
        "codeVerifier": "a-verifier",
        "redirectUri": "http://127.0.0.1:5000/signed-in",
    });
    assert_eq!(sent, expected);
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
        (403, refusal("FORBIDDEN", "Too old"), AccountError::TooLate),
        (429, limit, AccountError::TooManyTries),
        (503, String::new(), AccountError::Unreachable),
        // A TrackIt that does not have the call yet.
        (404, "<html>".to_owned(), AccountError::NotReady),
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

        assert_eq!(trackit.sign_in(&permission()), Err(problem));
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
    let headers = format!("Location: {}/api/auth/app/session\r\n", other.address);
    for status in [301, 307, 308] {
        let server = Scripted::with(status, &headers, "");

        let answer = TrackIt::new(&server.address).sign_in(&permission());

        let problem = AccountError::Strange(format!("status {status}"));
        assert_eq!(answer, Err(problem));
    }
    assert!(other.asked().is_empty());
}

#[test]
fn without_a_connection_it_is_not_reached() {
    let trackit = TrackIt::new("http://127.0.0.1:1");

    assert_eq!(
        trackit.sign_in(&permission()),
        Err(AccountError::Unreachable)
    );
}

#[test]
fn the_password_and_the_sign_in_are_in_no_error_and_no_log() {
    let words = refusal("VALIDATION_ERROR", &format!("{PASSWORD} is too short"));
    let server = Scripted::with(400, "", &words);
    let trackit = TrackIt::new(&server.address);

    let error = trackit.new_codes(&token(), PASSWORD).unwrap_err();

    let told = format!(
        "{error} {error:?} {trackit:?} {:?} {:?}",
        token(),
        permission()
    );
    assert!(!told.contains(PASSWORD), "{told}");
    assert!(!told.contains("abc.def"), "{told}");
    assert!(!told.contains("a-code"), "{told}");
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

fn switch(series: u32, is_on: bool, name: Option<&str>) -> Switch {
    Switch {
        series,
        is_on,
        name: name.map(str::to_owned),
    }
}

#[test]
fn each_series_says_whether_it_tells_of_new_episodes() {
    let item = |more: &str| format!(r#"{{"changedAt":1,{more}}}"#);
    let items = [
        item(r#""tmdbId":202,"mediaType":"tv","notify":true,"title":"Northern Lights""#),
        item(r#""tmdbId":204,"mediaType":"tv","notify":false"#),
        item(r#""tmdbId":101,"mediaType":"movie""#),
    ];
    let body = format!(
        r#"{{"success":true,"data":{{"user":{{"isVerified":true}},"canNotify":true,"items":[{}]}}}}"#,
        items.join(",")
    );
    let server = Scripted::with(200, "", &body);

    let answer = TrackIt::new(&server.address).everything(&token()).unwrap();

    assert!(answer.value.can_notify);
    assert_eq!(answer.value.titles.len(), 3);
    let expected = [
        switch(202, true, Some("Northern Lights")),
        switch(204, false, None),
    ];
    assert_eq!(answer.switches, expected);
}

#[test]
fn a_switch_is_changed_without_any_video() {
    let item = r#"{"tmdbId":202,"mediaType":"tv","changedAt":1,"notify":false}"#;
    for (items, now) in [(item, Some(switch(202, false, None))), ("", None)] {
        let body = format!(r#"{{"success":true,"data":{{"items":[{items}]}}}}"#);
        let server = Scripted::with(200, "", &body);
        let wanted = switch(202, false, Some("Northern Lights"));

        let answer = TrackIt::new(&server.address).switch(&token(), &wanted);

        assert_eq!(answer, Ok(now));
        assert_eq!(server.asked()[0].line, "POST /api/sync");
        let sent: serde_json::Value = serde_json::from_str(&server.asked()[0].body).unwrap();
        let expected = serde_json::json!({ "changes": [{
            "tmdbId": 202,
            "mediaType": "tv",
            "title": "Northern Lights",
            "notify": false,
            "videos": [],
        }] });
        assert_eq!(sent, expected);
    }
}

#[test]
fn the_list_of_new_episodes_is_read() {
    let body = r#"{"success":true,"data":{"unreadCount":71,"notifications":[
        {"_id":"b","type":"new_episode","title":"New Episode: Northern Lights",
         "message":"Season 2, Episode 1 is now available.","link":"/title/tv/202","tmdbId":202,
         "seasonNumber":2,"episodeNumber":1,"episodeName":"Quiet Water","read":false,
         "createdAt":"2026-12-30T08:00:12.034Z"},
        {"_id":"broken"},
        {"_id":"a","type":"system","title":"Welcome","message":"","read":true,
         "createdAt":"2026-12-30T08:00:12.000Z"}]}}"#;
    let server = Scripted::with(200, "", body);

    let notices = TrackIt::new(&server.address).notices(&token()).unwrap();

    assert_eq!(server.asked()[0].line, "GET /api/notifications");
    assert_eq!(
        server.asked()[0].cookie.as_deref(),
        Some("wt_session=abc.def-123")
    );
    assert_eq!(notices.unread, 71);
    let expected = [
        Notice {
            id: "b".to_owned(),
            series: Some(202),
            title: "New Episode: Northern Lights".to_owned(),
            words: "Season 2, Episode 1 is now available.".to_owned(),
            episode: episode(2, 1),
            episode_name: Some("Quiet Water".to_owned()),
            is_read: false,
            made_at: 1_798_617_612_034,
        },
        Notice {
            id: "a".to_owned(),
            series: None,
            title: "Welcome".to_owned(),
            words: String::new(),
            episode: None,
            episode_name: None,
            is_read: true,
            made_at: 1_798_617_612_000,
        },
    ];
    assert_eq!(notices.newest, expected);
}

#[test]
fn notices_are_read_and_deleted_there() {
    let these = Which::These(vec!["a".to_owned(), "b".to_owned()]);
    let ask = |ask: &dyn Fn(&TrackIt)| {
        let server = Scripted::with(200, "", r#"{"success":true}"#);
        ask(&TrackIt::new(&server.address));
        let asked = server.asked();
        let said = asked.iter().map(|it| {
            let body: serde_json::Value = serde_json::from_str(&it.body).unwrap();
            format!("{} {body}", it.line)
        });
        said.collect::<Vec<_>>()
    };

    let read = "POST /api/notifications";
    assert_eq!(
        ask(&|site| site.mark_read(&token(), &these).unwrap()),
        [
            format!(r#"{read} {{"id":"a"}}"#),
            format!(r#"{read} {{"id":"b"}}"#)
        ]
    );
    assert_eq!(
        ask(&|site| site.mark_read(&token(), &Which::All).unwrap()),
        [format!("{read} {{}}")]
    );
    assert_eq!(
        ask(&|site| site.delete(&token(), &these).unwrap()),
        [r#"DELETE /api/notifications {"ids":["a","b"]}"#]
    );
    assert_eq!(
        ask(&|site| site.delete(&token(), &Which::All).unwrap()),
        [r#"DELETE /api/notifications {"all":true}"#]
    );
}
