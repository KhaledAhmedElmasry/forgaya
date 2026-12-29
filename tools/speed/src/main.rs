//! Makes a large made-up library in a new folder and measures how fast Forgaya answers.
//! It measures only Rust: the screens come on top.
//!
//! `cargo run --release -p forgaya-speed -- <new folder> [movies] [series] [episodes]`

mod made_up;
mod made_up_catalog;

// The answers that the screens wait for are made in the app itself, which is a program
// and not a library. So these are its own files, and what is measured is what runs.
#[allow(
    dead_code,
    reason = "this tool asks only a part of what the app can do"
)]
#[path = "../../../src-tauri/src/app_library/mod.rs"]
mod app_library;
#[path = "../../../src-tauri/src/memory_vault.rs"]
mod memory_vault;
#[allow(
    dead_code,
    unused_imports,
    reason = "this tool asks only a part of what the app can do"
)]
#[path = "../../../src-tauri/src/messages/mod.rs"]
mod messages;

use std::error::Error;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use std::{env, fs};

use app_library::{AppLibrary, AppParts, posters_folder};
use forgaya_actions::{
    LibraryFolders, LibraryStore, MediaKind, PlayRequest, PlaybackStatus, Player, PlayerError,
    PlayerSession, ProgressStore, check_library, choose_folders, saved_library,
};
use forgaya_core::{
    EpisodePlace, Library, PlaybackPosition, Series, TitleKey, Universes, VideoKey, sort_library,
};
use forgaya_folders::DiskFolders;
use forgaya_store::SqliteStore;
use forgaya_tmdb::Addresses;
use made_up::Size;
use memory_vault::MemoryVault;
use serde_json::{Value, json};
use time::OffsetDateTime;

type Answer<T> = Result<T, Box<dyn Error>>;

/// Each answer is timed this often, and the middle one counts.
const TIMES: usize = 9;

fn main() -> Answer<()> {
    let mut arguments = env::args().skip(1);
    let folder = PathBuf::from(arguments.next().ok_or("give a new folder to work in")?);
    let mut number = |usual| arguments.next().map_or(Ok(usual), |number| number.parse());
    let size = Size {
        movies: number(2_000)?,
        series: number(200)?,
        episodes: number(20_000)?,
    };
    // It fails if the folder is there, so nobody's own files get mixed in.
    fs::create_dir(&folder)?;
    let (media, data) = (folder.join("Media"), folder.join("data"));
    made_up::make(&media, &size)?;

    let mut store = SqliteStore::open(&data.join("forgaya.db"))?;
    measure_scans(&media, &mut store)?;
    let library = saved_library(&store)?.ok_or("the library was not saved")?;
    println!(
        "{} movies, {} series with {} episodes",
        library.movies.len(),
        library.series.len(),
        library
            .series
            .iter()
            .map(|one| places(one).count())
            .sum::<usize>(),
    );

    let now = OffsetDateTime::now_utc().unix_timestamp();
    made_up_catalog::save(&library, &mut store, &posters_folder(&data), now)?;
    measure_answers(&data, &library)?;
    measure_saving(&mut store, &library, now)
}

fn measure_scans(media: &Path, store: &mut SqliteStore) -> Answer<()> {
    let folders = LibraryFolders {
        main: media.to_owned(),
        movies: "Movies".to_owned(),
        series: "Series".to_owned(),
    };
    choose_folders(&folders, &DiskFolders, store)?;
    let (first, check) = timed(|| check_library(&DiskFolders, store))?;
    show("the first scan", first);
    println!("             of {} videos and subtitles", check.added);

    let (again, check) = timed(|| check_library(&DiskFolders, store))?;
    assert_eq!((check.added, check.changed, check.removed), (0, 0, 0));
    show("a scan with nothing new", again);

    let one = store.files(MediaKind::Movies)?.remove(0);
    fs::remove_file(media.join("Movies").join(one.path))?;
    let (removed, check) = timed(|| check_library(&DiskFolders, store))?;
    assert_eq!(check.removed, 1);
    show("a scan with one file less", removed);

    let movies = store.files(MediaKind::Movies)?;
    let series = store.files(MediaKind::Series)?;
    let sorted = middle(|| Ok(sort_library(&movies, &series)))?;
    show("sorting it, at the start and after a change", sorted);
    Ok(())
}

/// What the screens ask, as they ask it.
fn measure_answers(data: &Path, library: &Library) -> Answer<()> {
    let (opened, player_opens) = channel();
    let app = AppLibrary::new(AppParts {
        data: data.to_owned(),
        vault: Box::<MemoryVault>::default(),
        tmdb: Addresses {
            answers: String::new(),
            pictures: String::new(),
        },
        find_player: Box::new(move || Some(Box::new(ShortPlayer(opened.clone())))),
        universes: Universes::real().clone(),
    });

    show(
        "the library for the screens, when it is sorted",
        middle(|| app.saved().map_err(problem))?,
    );
    let message = app.saved().map_err(problem)?;
    let mut text = String::new();
    let written = middle(|| {
        text = serde_json::to_string(&message)?;
        Ok(())
    })?;
    show("writing it as a message", written);
    #[allow(clippy::cast_precision_loss, reason = "it is only shown")]
    let megabytes = text.len() as f64 / 1e6;
    println!("             of {megabytes:.1} MB");

    let series = library.series.iter().max_by_key(|one| places(one).count());
    let series = series.ok_or("there is no series")?;
    let key: messages::KeyMessage = serde_json::from_value(series_key(series))?;
    let words = middle(|| app.episode_overviews(&key).map_err(problem))?;
    show("the descriptions for the page of the longest series", words);

    let videos: Vec<_> = places(series).map(|place| video(series, place)).collect();
    let mut watched = false;
    let marks: Vec<messages::VideoKeyMessage> = serde_json::from_value(json!(videos))?;
    let marked = middle(|| {
        watched = !watched;
        app.set_watched(&marks, watched).map_err(problem)
    })?;
    show(&format!("marking {} episodes", marks.len()), marked);
    // Whoever opens this library in the window finds a series that is not finished.
    app.set_watched(&marks[marks.len() / 3..], false)
        .map_err(problem)?;

    let last = videos.last().ok_or("the series is empty")?;
    let request = json!({ "video": last, "version": null, "fromStart": true });
    let request: messages::PlayRequestMessage = serde_json::from_value(request)?;
    let played = middle_of(|| {
        let start = Instant::now();
        app.play(&request, |_| {}).map_err(problem)?;
        Ok(player_opens.recv()?.duration_since(start))
    })?;
    show("from Play until the player is asked", played);
    Ok(())
}

/// What happens every 5 seconds while a video plays.
fn measure_saving(store: &mut SqliteStore, library: &Library, now: i64) -> Answer<()> {
    let video = VideoKey {
        title: TitleKey::from(&library.movies[0]),
        episode: None,
    };
    let mut minute = 0;
    let saved = middle(|| {
        minute += 1;
        let position = PlaybackPosition::new(Duration::from_mins(minute), Duration::from_mins(90))
            .ok_or("the position is not in the video")?;
        Ok(
            store.change_watches(std::slice::from_ref(&video), now, &|watch, at| {
                watch.reached(position, "Made Up.mkv", at)
            })?,
        )
    })?;
    show("saving one minute", saved);
    Ok(())
}

fn places(series: &Series) -> impl Iterator<Item = EpisodePlace> {
    series.seasons.iter().flat_map(|season| {
        season.episodes.iter().map(|episode| EpisodePlace {
            season: season.number,
            episode: episode.first,
        })
    })
}

/// As the screens name it.
fn series_key(series: &Series) -> Value {
    let key = TitleKey::from(series);
    json!({ "kind": "series", "name": key.name, "year": key.year })
}

fn video(series: &Series, place: EpisodePlace) -> Value {
    json!({
        "title": series_key(series),
        "episode": { "season": place.season, "episode": place.episode },
    })
}

/// A player that says when it is opened, and closes at once.
struct ShortPlayer(Sender<Instant>);

struct Closed;

impl Player for ShortPlayer {
    fn open(&self, _: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError> {
        // It fails only when nobody measures any more.
        let _ = self.0.send(Instant::now());
        Ok(Box::new(Closed))
    }
}

impl PlayerSession for Closed {
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
        Ok(PlaybackStatus::Closed)
    }

    fn closed_at_once(&self) -> bool {
        false
    }

    fn close(&mut self) -> Result<(), PlayerError> {
        Ok(())
    }
}

fn problem(problem: impl Debug) -> Box<dyn Error> {
    format!("{problem:?}").into()
}

fn timed<T, E>(work: impl FnOnce() -> Result<T, E>) -> Result<(Duration, T), E> {
    let start = Instant::now();
    let result = work()?;
    Ok((start.elapsed(), result))
}

fn middle<T>(mut work: impl FnMut() -> Answer<T>) -> Answer<Duration> {
    middle_of(|| Ok(timed(&mut work)?.0))
}

fn middle_of(mut time: impl FnMut() -> Answer<Duration>) -> Answer<Duration> {
    let mut times = (0..TIMES).map(|_| time()).collect::<Answer<Vec<_>>>()?;
    times.sort();
    Ok(times[TIMES / 2])
}

fn show(what: &str, took: Duration) {
    println!("{:>8.1} ms  {what}", took.as_secs_f64() * 1000.0);
}
