//! From pressing Play to what the library shows, with real files, a real SQLite file and
//! a player that only pretends. All titles are made up.

use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use forgaya_actions::{Dated, MatchStore, SavedMatch};
use forgaya_core::{CatalogTitle, MatchState, TitleKey, TitleKind, Universes};
use forgaya_tmdb::Addresses;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::fake_player::FakePlayer;
use super::{AppLibrary, AppParts};
use crate::memory_vault::MemoryVault;
use crate::messages::{FoldersMessage, PlayEventMessage, Problem};

struct Viewer {
    disk: TempDir,
    app: AppLibrary,
    vlc: FakePlayer,
}

/// What the screens hear about one video.
struct Events(Receiver<PlayEventMessage>);

impl Events {
    fn next(&self) -> Value {
        let event = self.0.recv_timeout(Duration::from_secs(5));
        serde_json::to_value(event.expect("nothing was said in 5 seconds")).unwrap()
    }

    /// The last one, after which nothing may come.
    fn last(&self) -> Value {
        let mut last = Value::Null;
        while let Ok(event) = self.0.recv_timeout(Duration::from_secs(5)) {
            last = serde_json::to_value(event).unwrap();
        }
        last
    }
}

impl Viewer {
    fn with(files: &[&str]) -> Self {
        let disk = tempfile::tempdir().unwrap();
        let vlc = FakePlayer::default();
        let viewer = Self {
            app: start(&disk, &vlc),
            disk,
            vlc,
        };
        for file in files {
            viewer.add(file);
        }
        viewer.choose("Films");
        viewer
    }

    fn file(&self, path: &str) -> PathBuf {
        let media = self.disk.path().join("Media");
        path.split('/').fold(media, |file, part| file.join(part))
    }

    fn add(&self, path: &str) {
        let file = self.file(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        File::create(file).unwrap();
    }

    fn choose(&self, movies: &str) {
        for folder in [movies, "Shows"] {
            fs::create_dir_all(self.file(folder)).unwrap();
        }
        self.app
            .choose(&FoldersMessage {
                main: self.file("").to_str().unwrap().to_owned(),
                movies: movies.to_owned(),
                series: "Shows".to_owned(),
            })
            .unwrap();
        self.app.check().unwrap();
    }

    fn library(&self) -> Value {
        serde_json::to_value(self.app.saved().unwrap()).unwrap()
    }

    fn movie(&self, index: usize) -> Value {
        self.library()["movies"][index]["movie"].clone()
    }

    fn try_play(&self, request: Value) -> Result<Events, Problem> {
        let request = serde_json::from_value(request).unwrap();
        let (tell, told) = mpsc::channel();
        self.app
            .play(&request, move |event| tell.send(event).unwrap())
            .map(|()| Events(told))
    }

    fn play(&self, video: &Value) -> Events {
        self.try_play(json!({ "video": video, "version": null, "fromStart": false }))
            .unwrap()
    }

    fn mark(&self, videos: &[Value], watched: bool) {
        let videos: Vec<_> = videos
            .iter()
            .map(|video| serde_json::from_value(video.clone()).unwrap())
            .collect();
        self.app.set_watched(&videos, watched).unwrap();
    }

    /// Says that two movies are the same one in the catalog.
    fn match_to(&self, name: &str, id: u32, state: MatchState) {
        let mut store = self.app.store().unwrap();
        let key = TitleKey::new(TitleKind::Movie, name, None);
        let saved = SavedMatch {
            state,
            id: Some(id),
            decided_at: 1,
        };
        store.save_match(&key, saved).unwrap();
        let title = Dated {
            value: CatalogTitle {
                id,
                title: format!("Title {id}"),
                ..CatalogTitle::default()
            },
            read_at: i64::MAX,
        };
        store.save_title(TitleKind::Movie, &title).unwrap();
    }
}

fn start(disk: &TempDir, vlc: &FakePlayer) -> AppLibrary {
    let vlc = vlc.clone();
    AppLibrary::new(AppParts {
        data: disk.path().join("app data"),
        vault: Box::new(MemoryVault::default()),
        tmdb: Addresses {
            answers: "http://127.0.0.1:1/3".to_owned(),
            pictures: "http://127.0.0.1:1/t/p".to_owned(),
        },
        find_player: Box::new(move || Some(Box::new(vlc.clone()))),
        universes: Universes::default(),
    })
}

fn movie(name: &str) -> Value {
    json!({ "title": { "kind": "movie", "name": name, "year": null }, "episode": null })
}

fn tide(season: u16, episode: u16) -> Value {
    json!({
        "title": { "kind": "series", "name": "tide", "year": null },
        "episode": { "season": season, "episode": episode },
    })
}

fn at(second: u64) -> Value {
    json!({ "kind": "at", "position": { "seconds": second, "length": 100 } })
}

#[test]
fn a_movie_goes_on_where_it_was_left_also_after_a_restart() {
    let mut viewer = Viewer::with(&["Films/Boats/Boats.mkv", "Films/Boats/Boats.en.srt"]);

    let events = viewer.play(&movie("boats"));
    let opened = viewer.vlc.last_opened();
    assert_eq!(opened.video, viewer.file("Films/Boats/Boats.mkv"));
    assert_eq!(opened.subtitles, [viewer.file("Films/Boats/Boats.en.srt")]);
    assert_eq!(opened.start_at, Duration::ZERO);
    viewer.vlc.go_to(40);
    assert_eq!(events.next(), at(40));
    viewer.vlc.close();
    assert_eq!(
        events.last(),
        json!({ "kind": "closed", "isFinished": false, "next": null })
    );

    viewer.app = start(&viewer.disk, &viewer.vlc);
    let watch = &viewer.movie(0)["watch"];
    assert_eq!(watch["position"], json!({ "seconds": 40, "length": 100 }));
    assert_eq!(watch["watched"], false);
    assert_eq!(watch["version"], "Boats/Boats.mkv");
    assert!(watch["changedAt"].as_i64().unwrap() > 1_700_000_000);

    viewer.play(&movie("boats"));
    assert_eq!(viewer.vlc.last_opened().start_at, Duration::from_secs(40));
    viewer
        .try_play(json!({ "video": movie("boats"), "version": null, "fromStart": true }))
        .unwrap();
    assert_eq!(viewer.vlc.last_opened().start_at, Duration::ZERO);
    viewer.vlc.close();
}

#[test]
fn after_an_episode_the_next_one_is_offered() {
    let viewer = Viewer::with(&[
        "Shows/Tide/Tide S01E01-E02.mkv",
        "Shows/Tide/Tide S01E03.mkv",
    ]);
    let next = json!({ "season": 1, "episode": 3 });

    let events = viewer.play(&tide(1, 1));
    viewer.vlc.go_to(95);
    viewer.vlc.close();

    assert_eq!(
        events.last(),
        json!({ "kind": "closed", "isFinished": true, "next": next })
    );
    let series = &viewer.library()["series"][0];
    assert_eq!(series["next"], next);
    let watch = &series["seasons"][0]["episodes"][0]["watch"];
    assert_eq!(watch["watched"], true);
    assert_eq!(watch["position"], Value::Null);
}

#[test]
fn a_new_video_takes_the_place_of_the_one_that_plays_and_both_minutes_are_right() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Films/Engines.mkv"]);

    let boats = viewer.play(&movie("boats"));
    viewer.vlc.go_to(30);
    let engines = viewer.play(&movie("engines"));
    assert_eq!(
        boats.last(),
        json!({ "kind": "closed", "isFinished": false, "next": null })
    );
    viewer.vlc.go_to(60);
    // The same one again goes on where it just was.
    let again = viewer.play(&movie("engines"));
    assert_eq!(engines.last()["kind"], "closed");
    assert_eq!(viewer.vlc.last_opened().start_at, Duration::from_secs(60));
    viewer.vlc.go_to(61);
    viewer.vlc.close();
    again.last();

    for (index, second) in [(0, 30), (1, 61)] {
        assert_eq!(viewer.movie(index)["watch"]["position"]["seconds"], second);
    }
}

#[test]
fn a_video_without_a_length_says_so_once_and_saves_nothing() {
    let viewer = Viewer::with(&["Films/Boats.mkv"]);

    let events = viewer.play(&movie("boats"));
    viewer.vlc.has_no_length();
    viewer.vlc.has_no_length();
    viewer.vlc.close();

    assert_eq!(events.next(), json!({ "kind": "noLength" }));
    assert_eq!(events.next()["kind"], "closed");
    assert_eq!(viewer.movie(0)["watch"]["changedAt"], 0);
}

#[test]
fn what_can_not_be_played_is_a_problem_and_leaves_the_open_video_alone() {
    let mut viewer = Viewer::with(&["Films/Boats.mkv", "Films/Engines.mkv"]);
    let events = viewer.play(&movie("boats"));
    fs::remove_file(viewer.file("Films/Engines.mkv")).unwrap();

    let request = |version: Value| json!({ "video": movie("engines"), "version": version, "fromStart": false });
    let path = viewer.file("Films/Engines.mkv").display().to_string();
    assert_eq!(
        viewer.try_play(request(Value::Null)).err(),
        Some(Problem::VideoMissing { path })
    );
    assert_eq!(
        viewer.try_play(request(json!("/etc/passwd"))).err(),
        Some(Problem::VideoMissing {
            path: "/etc/passwd".to_owned()
        })
    );
    assert_eq!(viewer.vlc.times_opened(), 1);
    viewer.vlc.go_to(5);
    assert_eq!(events.next(), at(5));
    viewer.vlc.close();
    events.last();

    viewer.app.parts.find_player = Box::new(|| None);
    let answer = viewer.try_play(json!({
        "video": movie("boats"), "version": null, "fromStart": false
    }));
    assert_eq!(answer.err(), Some(Problem::VlcMissing));
}

#[test]
fn what_was_watched_waits_for_files_that_are_gone() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Shows/Tide/S01E01.mkv"]);
    viewer.mark(&[movie("boats"), tide(1, 1)], true);
    let watch = viewer.movie(0)["watch"].clone();
    assert_eq!(watch["watched"], true);

    fs::remove_file(viewer.file("Films/Boats.mkv")).unwrap();
    viewer.app.check().unwrap();
    assert_eq!(viewer.library()["movies"], json!([]));
    viewer.add("Films/Old/Boats/Boats.mkv");
    viewer.app.check().unwrap();
    assert_eq!(viewer.movie(0)["watch"], watch);

    viewer.choose("Other films");
    assert_eq!(viewer.library()["movies"], json!([]));
    viewer.choose("Films");
    assert_eq!(viewer.movie(0)["watch"], watch);
    assert_eq!(viewer.library()["series"][0]["next"], Value::Null);
}

#[test]
fn marking_by_hand_works_both_ways() {
    let viewer = Viewer::with(&["Shows/Tide/S01E01.mkv", "Shows/Tide/S01E02.mkv"]);
    let next = || viewer.library()["series"][0]["next"].clone();

    viewer.mark(&[tide(1, 1)], true);
    assert_eq!(next(), json!({ "season": 1, "episode": 2 }));
    viewer.mark(&[tide(1, 1), tide(1, 2)], true);
    assert_eq!(next(), Value::Null);
    viewer.mark(&[tide(1, 2)], false);
    assert_eq!(next(), json!({ "season": 1, "episode": 2 }));
}

#[test]
fn a_video_that_is_marked_while_vlc_plays_it_stays_watched() {
    let viewer = Viewer::with(&["Films/Boats.mkv"]);
    let events = viewer.play(&movie("boats"));
    viewer.vlc.go_to(40);
    assert_eq!(events.next(), at(40));

    viewer.mark(&[movie("boats")], true);
    viewer.vlc.go_to(41);
    viewer.vlc.close();
    events.last();

    let watch = &viewer.movie(0)["watch"];
    assert_eq!(watch["watched"], true);
    assert_eq!(watch["position"], Value::Null);
}

#[test]
fn a_title_that_was_put_away_comes_back_when_it_is_played() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Films/The Boats.mkv"]);
    viewer.match_to("Boats", 5, MatchState::Sure);
    viewer.match_to("The Boats", 5, MatchState::Sure);
    let play = |second| {
        let events = viewer.play(&movie("theboats"));
        viewer.vlc.go_to(second);
        viewer.vlc.close();
        events.last();
    };
    play(40);
    assert_eq!(viewer.movie(0)["isPutAway"], false);

    let key = serde_json::from_value(movie("boats")["title"].clone()).unwrap();
    viewer.app.put_away(&key).unwrap();

    let boats = viewer.movie(0);
    assert_eq!(boats["isPutAway"], true);
    // Its page still goes on from there.
    assert_eq!(boats["watch"]["position"]["seconds"], 40);
    play(50);
    assert_eq!(viewer.movie(0)["isPutAway"], false);
}

#[test]
fn two_names_of_one_movie_share_a_card_and_part_again_with_their_own_minutes() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Films/The Boats.mkv"]);
    viewer.match_to("Boats", 5, MatchState::Sure);
    viewer.match_to("The Boats", 5, MatchState::Sure);

    let shown = viewer.library();
    assert_eq!(shown["movies"].as_array().unwrap().len(), 1);
    let boats = &shown["movies"][0]["movie"];
    assert_eq!(boats["versions"][0]["path"], "Boats.mkv");
    assert_eq!(boats["versions"][1]["path"], "The Boats.mkv");

    let play = |version: &str, second| {
        let events = viewer
            .try_play(json!({
                "video": { "title": boats["key"], "episode": null },
                "version": version,
                "fromStart": false,
            }))
            .unwrap();
        viewer.vlc.go_to(second);
        viewer.vlc.close();
        events.last();
    };
    play("Boats.mkv", 20);
    play("The Boats.mkv", 50);
    // The second copy went on from the minute of the first one.
    assert_eq!(viewer.vlc.last_opened().start_at, Duration::from_secs(20));
    let watch = &viewer.movie(0)["watch"];
    assert_eq!(watch["position"]["seconds"], 50);
    assert_eq!(watch["version"], "The Boats.mkv");

    // The viewer says that the first file is another movie.
    viewer.match_to("Boats", 6, MatchState::Picked);
    let shown: Vec<_> = (0..2)
        .map(|index| {
            let movie = viewer.movie(index);
            (
                movie["title"].as_str().unwrap().to_owned(),
                movie["versions"][0]["path"].as_str().unwrap().to_owned(),
                movie["watch"]["position"]["seconds"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Title 5".to_owned(), "The Boats.mkv".to_owned(), 50),
            ("Title 6".to_owned(), "Boats.mkv".to_owned(), 20),
        ]
    );
}

// Episodes often come one at a time, from people who name them in other ways.
#[test]
fn a_year_in_the_name_of_a_new_file_does_not_lose_what_was_watched() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Shows/Tide/Tide S01E01.mkv"]);
    viewer.mark(&[movie("boats"), tide(1, 1)], true);

    viewer.add("Films/Boats (2001) 1080p.mkv");
    viewer.add("Shows/Tide/Tide.2019.S01E02.mkv");
    viewer.app.check().unwrap();

    let library = viewer.library();
    let boats = &library["movies"][0]["movie"];
    assert_eq!(boats["key"]["year"], 2001);
    assert_eq!(boats["watch"]["watched"], true);
    let series = &library["series"][0];
    assert_eq!(series["key"]["year"], 2019);
    assert_eq!(series["next"], json!({ "season": 1, "episode": 2 }));
    let episodes = &series["seasons"][0]["episodes"];
    assert_eq!(episodes[0]["watch"]["watched"], true);

    // Taking the mark away counts too, although it was made under the old name.
    let video = |title: &Value, episode| json!({ "title": title["key"], "episode": episode });
    let first = json!({ "season": 1, "episode": 1 });
    viewer.mark(&[video(boats, Value::Null), video(series, first)], false);
    let library = viewer.library();
    assert_eq!(library["movies"][0]["movie"]["watch"]["watched"], false);
    let episodes = &library["series"][0]["seasons"][0]["episodes"];
    assert_eq!(episodes[0]["watch"]["watched"], false);
}

#[test]
fn a_copy_with_another_name_takes_over_from_the_one_that_was_removed() {
    let viewer = Viewer::with(&["Films/Boats.mkv", "Films/The Boats.mkv"]);
    viewer.match_to("Boats", 5, MatchState::Sure);
    viewer.match_to("The Boats", 5, MatchState::Sure);
    let events = viewer.play(&movie("boats"));
    viewer.vlc.go_to(40);
    viewer.vlc.close();
    events.last();

    fs::remove_file(viewer.file("Films/Boats.mkv")).unwrap();
    viewer.app.check().unwrap();

    let left = viewer.movie(0);
    assert_eq!(left["watch"]["position"]["seconds"], 40);
    let events = viewer.play(&json!({ "title": left["key"], "episode": null }));
    assert_eq!(viewer.vlc.last_opened().start_at, Duration::from_secs(40));
    viewer.vlc.close();
    events.last();
}

#[test]
fn deleting_the_episode_that_was_just_watched_does_not_lead_back_to_a_skipped_one() {
    let viewer = Viewer::with(&[
        "Shows/Tide/S01E01.mkv",
        "Shows/Tide/S01E02.mkv",
        "Shows/Tide/S01E05.mkv",
        "Shows/Tide/S01E06.mkv",
    ]);
    viewer.mark(&[tide(1, 1)], true);
    viewer.mark(&[tide(1, 5)], true);

    fs::remove_file(viewer.file("Shows/Tide/S01E05.mkv")).unwrap();
    viewer.app.check().unwrap();

    let next = &viewer.library()["series"][0]["next"];
    assert_eq!(next, &json!({ "season": 1, "episode": 6 }));
}

#[test]
fn the_next_episode_is_known_even_if_the_series_got_another_name_meanwhile() {
    let viewer = Viewer::with(&["Shows/Tide/Tide S01E01.mkv", "Shows/Tide/Tide S01E02.mkv"]);
    let events = viewer.play(&tide(1, 1));
    viewer.vlc.go_to(95);

    viewer.add("Shows/Tide/Tide.2019.S01E03.mkv");
    viewer.app.check().unwrap();
    viewer.vlc.close();

    assert_eq!(events.last()["next"], json!({ "season": 1, "episode": 2 }));
}

#[test]
fn a_player_that_breaks_after_it_opened_is_the_last_word() {
    let mut viewer = Viewer::with(&["Films/Boats.mkv"]);
    viewer.app.parts.find_player = Box::new(|| Some(Box::new(Broken)));

    let events = viewer.play(&movie("boats"));

    let last = events.last();
    assert_eq!(last["kind"], "failed");
    assert_eq!(last["problem"]["kind"], "vlcFailed");
    assert!(
        last["problem"]["details"]
            .as_str()
            .unwrap()
            .contains("code 1")
    );
}

struct Broken;

impl forgaya_actions::Player for Broken {
    fn open(
        &self,
        _: &forgaya_actions::PlayRequest,
    ) -> Result<Box<dyn forgaya_actions::PlayerSession>, forgaya_actions::PlayerError> {
        Ok(Box::new(Self))
    }
}

impl forgaya_actions::PlayerSession for Broken {
    fn status(&mut self) -> Result<forgaya_actions::PlaybackStatus, forgaya_actions::PlayerError> {
        Err(forgaya_actions::PlayerError::ClosedEarly("code 1".into()))
    }

    fn closed_at_once(&self) -> bool {
        false
    }

    fn close(&mut self) -> Result<(), forgaya_actions::PlayerError> {
        Ok(())
    }
}
