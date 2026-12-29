//! Stories with the real code of TrackIt, running on this computer with an empty database.
//! `docs/development.md` says how to start it. They run when `FORGAYA_REAL_TRACKIT` is
//! its address, and never ask anything but this computer.

#[path = "../agreed/mod.rs"]
mod agreed;
#[allow(dead_code, reason = "these stories need only a part of what it can do")]
#[path = "../whole/computer.rs"]
mod computer;
mod random;
mod website;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use forgaya_actions::{Account, AccountError, SyncError};
use forgaya_core::{MatchState, TitleKind, VideoKey};
use forgaya_trackit::TrackIt;
use serde_json::json;

use computer::{Computer, PASSWORD, episode, movie};
use website::Website;

const BOATS: u32 = 101;
const TIDE: u32 = 202;

/// It is `None` when nobody started a TrackIt for these tests.
fn address() -> Option<String> {
    let address = std::env::var("FORGAYA_REAL_TRACKIT").ok()?;
    let port = address.strip_prefix("http://127.0.0.1:");
    assert!(
        port.is_some_and(|port| port.parse::<u16>().is_ok()),
        "FORGAYA_REAL_TRACKIT has to be on this computer, such as http://127.0.0.1:3000"
    );
    Some(address)
}

/// One that no run before this one has used.
fn new_email() -> String {
    static EMAILS: AtomicUsize = AtomicUsize::new(0);
    let number = EMAILS.fetch_add(1, Ordering::SeqCst);
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    format!("viewer-{}-{number}@example.com", since.as_millis())
}

/// An account of its own for each story, and the website open in a browser.
struct Viewer {
    address: String,
    email: String,
    website: Website,
}

impl Viewer {
    fn new() -> Option<Self> {
        let (address, email) = (address()?, new_email());
        let new = TrackIt::new(&address).sign_up(&email, PASSWORD);
        assert_eq!(new.ok().unwrap().recovery_codes.len(), 10);
        Some(Self {
            website: Website::open(&address, &email, PASSWORD),
            address,
            email,
        })
    }

    /// A computer with a movie and a series.
    fn computer(&self) -> Computer {
        let mut computer = self.computer_without_an_account();
        computer.sign_in(&self.email);
        computer
    }

    fn computer_without_an_account(&self) -> Computer {
        let mut computer = Computer::new(&self.address);
        computer.add_movies(&["Paper Boats.mkv"]);
        let files: Vec<_> = (1..=9)
            .map(|number| format!("Tide/Tide S01E0{number}.mkv"))
            .collect();
        computer.add_episodes(&files.iter().map(String::as_str).collect::<Vec<_>>());
        computer.match_to(TitleKind::Movie, "Paper Boats", BOATS, MatchState::Sure);
        computer.match_to(TitleKind::Series, "Tide", TIDE, MatchState::Sure);
        computer
    }
}

/// The website has the time of this computer, so Forgaya needs it too.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    since.as_secs().try_into().unwrap()
}

fn boats() -> VideoKey {
    movie("Paper Boats")
}

fn tide(number: u16) -> VideoKey {
    episode("Tide", 1, number)
}

#[test]
fn it_answers_as_agreed() {
    let Some(address) = address() else { return };

    agreed::answers_as_agreed(&address, PASSWORD, new_email);
}

#[test]
fn an_account_is_made_and_used_and_left() {
    let Some(viewer) = Viewer::new() else { return };
    let trackit = TrackIt::new(&viewer.address);

    let taken = trackit.sign_up(&viewer.email.to_uppercase(), PASSWORD);
    assert_eq!(taken.err(), Some(AccountError::EmailTaken));
    let refused = trackit.sign_up("someone@example.com", "short");
    let words = "Password must be at least 8 characters long".to_owned();
    assert_eq!(refused.err(), Some(AccountError::Refused(words)));
    let wrong = trackit.sign_in(&viewer.email, "made-up-password2");
    assert_eq!(wrong, Err(AccountError::WrongPassword));

    let sign_in = trackit.sign_in(&viewer.email, PASSWORD).unwrap();
    let everything = trackit.everything(&sign_in).unwrap();
    assert!(!everything.value.is_verified);
    assert!(everything.value.titles.is_empty());

    trackit.sign_out(&sign_in).unwrap();
    let ended = trackit.everything(&sign_in).err();
    assert_eq!(ended, Some(AccountError::Ended));
}

#[test]
fn what_was_watched_before_the_first_sign_in_is_shown_on_the_website() {
    let Some(viewer) = Viewer::new() else { return };
    let mut computer = viewer.computer_without_an_account();
    let now = now();
    computer.play(&boats(), 40, now - 500);
    computer.mark(&tide(1), true, now - 400);
    computer.mark(&tide(2), true, now - 400);
    computer.play(&tide(3), 30, now - 300);
    viewer.website.add("tv", TIDE);
    viewer.website.tick_episode(TIDE, 1, 5);

    computer.sign_in(&viewer.email);
    computer.sync(now);

    let boats = viewer.website.title("movie", BOATS);
    assert_eq!(boats["status"], "currently_watching");
    assert_eq!(boats["minimalSnapshot"]["title"], "Title 101");
    assert_eq!(boats["minimalSnapshot"]["yearRange"], "2015 - 2019");
    assert_eq!(
        boats["positions"],
        json!([{ "seconds": 40, "length": 100, "at": now - 500 }])
    );
    let tide_there = viewer.website.title("tv", TIDE);
    assert_eq!(
        tide_there["watchedEpisodes"],
        json!([{ "season": 1, "ranges": [[1, 2], [5, 5]] }])
    );
    assert_eq!(tide_there["positions"][0]["episode"], 3);
    assert_eq!(computer.known(&tide(5)), (true, None));

    // Doing it again changes nothing, not even when the title changed.
    assert!(!computer.sync(now));
    assert_eq!(viewer.website.title("tv", TIDE), tide_there);
}

#[test]
fn a_title_without_a_year_and_a_poster_is_taken() {
    let Some(viewer) = Viewer::new() else { return };
    let trackit = TrackIt::new(&viewer.address);
    let sign_in = trackit.sign_in(&viewer.email, PASSWORD).unwrap();
    let title = forgaya_actions::TitleToSend {
        number: (TitleKind::Movie, BOATS),
        title: "Paper Boats".to_owned(),
        poster: None,
        years: None,
        videos: vec![forgaya_core::VideoToSend {
            episode: None,
            at: now(),
            watched: Some(true),
            place: forgaya_core::PlaceToSend::Nowhere,
        }],
        remove: false,
    };

    let answer = trackit.send(&sign_in, &[title]).unwrap();

    assert_eq!(answer.value.len(), 1);
    let boats = viewer.website.title("movie", BOATS);
    assert_eq!(boats["status"], "watched");
    assert_eq!(boats["minimalSnapshot"]["yearRange"], "");
}

#[test]
fn ticks_on_the_website_and_marks_here_follow_each_other() {
    let Some(viewer) = Viewer::new() else { return };
    let (mut home, mut work) = (viewer.computer(), viewer.computer());
    home.mark(&boats(), true, now());
    home.mark(&tide(1), true, now());
    home.play(&tide(2), 40, now());
    home.sync(now());
    work.sync(now());
    assert_eq!(viewer.website.title("movie", BOATS)["status"], "watched");
    assert_eq!(work.known(&boats()), (true, None));
    assert_eq!(work.known(&tide(2)), (false, Some(40)));

    // Everything the other way round, with the buttons of the website.
    viewer.website.tick_movie(BOATS);
    viewer.website.tick_episode(TIDE, 1, 1);
    viewer.website.tick_episode(TIDE, 1, 2);
    for computer in [&mut home, &mut work] {
        assert!(computer.sync(now()));
        assert_eq!(computer.known(&boats()), (false, None));
        assert_eq!(computer.known(&tide(1)), (false, None));
        assert_eq!(computer.known(&tide(2)), (true, None));
    }

    work.mark(&tide(2), false, now());
    work.play(&tide(2), 70, now());
    work.sync(now());
    home.sync(now());
    assert_eq!(home.known(&tide(2)), (false, Some(70)));
    let there = viewer.website.title("tv", TIDE);
    assert_eq!(there["watchedEpisodes"], json!([]));
    assert_eq!(there["positions"][0]["seconds"], 70);
}

#[test]
fn a_video_that_is_watched_again_keeps_its_mark_and_its_minute() {
    let Some(viewer) = Viewer::new() else { return };
    let (mut home, mut work) = (viewer.computer(), viewer.computer());
    home.play(&boats(), 95, now());
    home.play(&boats(), 15, now());

    home.sync(now());
    work.sync(now());

    assert_eq!(viewer.website.title("movie", BOATS)["status"], "watched");
    assert_eq!(work.known(&boats()), (true, Some(15)));
}

#[test]
fn a_title_that_is_removed_there_stays_away_until_it_is_watched_again() {
    let Some(viewer) = Viewer::new() else { return };
    let mut computer = viewer.computer();
    computer.mark(&tide(1), true, now());
    computer.sync(now());

    viewer.website.remove("tv", TIDE);
    for _ in 0..2 {
        assert!(!computer.sync(now()));
        assert!(viewer.website.title("tv", TIDE).is_null());
    }
    assert_eq!(computer.known(&tide(1)), (true, None));

    computer.play(&tide(2), 20, now());
    computer.sync(now());
    let there = viewer.website.title("tv", TIDE);
    assert_eq!(there["watchedEpisodes"][0]["ranges"], json!([[1, 1]]));
    assert_eq!(there["positions"][0]["episode"], 2);
}

#[test]
fn a_title_that_is_removed_and_added_again_there_gets_its_marks_back() {
    let Some(viewer) = Viewer::new() else { return };
    let mut computer = viewer.computer();
    computer.mark(&tide(1), true, now());
    computer.sync(now());
    if viewer.website.synced()[0]["addedAt"].is_null() {
        eprintln!("left out: this TrackIt does not say when a title was added");
        return;
    }

    // It has to be another second.
    thread::sleep(Duration::from_millis(1_100));
    viewer.website.remove("tv", TIDE);
    viewer.website.add("tv", TIDE);
    computer.sync(now());

    assert_eq!(computer.known(&tide(1)), (true, None));
    let there = viewer.website.title("tv", TIDE);
    assert_eq!(there["watchedEpisodes"][0]["ranges"], json!([[1, 1]]));
}

#[test]
fn thousands_of_marks_go_at_the_first_sign_in() {
    let Some(viewer) = Viewer::new() else { return };
    let mut computer = Computer::new(&viewer.address);
    computer.watch_thousands(now());
    computer.sign_in(&viewer.email);

    let start = Instant::now();
    computer.sync(now());
    eprintln!("2,650 marks took {:?}", start.elapsed());

    let items = viewer.website.synced();
    assert_eq!(items.len(), 151);
    let harbor = viewer.website.title("tv", 7);
    let ranges = harbor["watchedEpisodes"].as_array().unwrap();
    let watched: u64 = ranges
        .iter()
        .flat_map(|season| season["ranges"].as_array().unwrap())
        .map(|range| range[1].as_u64().unwrap() - range[0].as_u64().unwrap() + 1)
        .sum();
    assert_eq!(watched, 2_500);
    let mut other = Computer::new(&viewer.address);
    other.watch_thousands(now());
    other.sign_in(&viewer.email);
    assert!(!other.sync(now()));
}

#[test]
fn many_change_the_same_title_at_once_and_nothing_is_lost() {
    let Some(viewer) = Viewer::new() else { return };
    let mut computers = [viewer.computer(), viewer.computer(), viewer.computer()];
    computers[0].mark(&tide(9), true, now());
    computers[0].sync(now());

    thread::scope(|scope| {
        for (first, computer) in [1, 3, 5].into_iter().zip(&mut computers) {
            scope.spawn(move || {
                for number in [first, first + 1] {
                    computer.mark(&tide(number), true, now());
                    computer.sync(now());
                }
            });
        }
        scope.spawn(|| {
            for number in [7, 8] {
                viewer.website.tick_episode(TIDE, 1, number);
            }
        });
    });
    for computer in &mut computers {
        computer.sync(now());
    }

    let there = viewer.website.title("tv", TIDE);
    assert_eq!(there["watchedEpisodes"][0]["ranges"], json!([[1, 9]]));
    for computer in &computers {
        assert!((1..=9).all(|number| computer.known(&tide(number)).0));
    }
}

/// Stop the database and start it again while this runs. It takes 60 seconds.
#[test]
#[ignore = "somebody has to stop the database meanwhile, as docs/development.md says"]
fn the_database_can_go_and_come_back() {
    let viewer = Viewer::new().expect("FORGAYA_REAL_TRACKIT is not set");
    let (mut home, mut work) = (viewer.computer(), viewer.computer());
    let (mut worked, mut failed) = (0, 0);

    let start = Instant::now();
    let mut second = 0;
    while start.elapsed() < Duration::from_mins(1) {
        second = second % 80 + 1;
        home.play(&tide(1), second, now());
        work.play(&boats(), second, now());
        work.mark(&tide(2), second.is_multiple_of(2), now());
        for computer in [&mut home, &mut work] {
            let trackit = computer.trackit();
            match computer.try_sync(&trackit, now()).result {
                Ok(()) => worked += 1,
                Err(SyncError::Account(AccountError::Unreachable)) => failed += 1,
                Err(problem) => panic!("it should only be out of reach: {problem:?}"),
            }
        }
    }
    eprintln!("{worked} syncs worked, and {failed} did not reach the database");
    assert!(failed > 0, "nobody stopped the database");

    for _ in 0..2 {
        home.sync(now());
        work.sync(now());
    }
    for video in [boats(), tide(1), tide(2)] {
        assert_eq!(home.known(&video), work.known(&video), "{video:?}");
    }
    assert_eq!(home.known(&tide(1)).1, Some(second));
    assert_eq!(home.known(&boats()).1, Some(second));
}
