//! Playing, saving and marking, with a player and a store that only pretend. All titles
//! are made up.

mod fakes;
mod files;
mod one_at_a_time;

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use forgaya_actions::{PlayError, PlayNews, PlaybackStatus, PlayerError, VideoToPlay, play_video};
use forgaya_core::{TitleKey, TitleKind, VideoKey, Watch};

use PlaybackStatus::{Closed, Loading, NoLength};
use fakes::{Answer, FakeProgress, FakeRhythm, Log, ScriptedPlayer, second};

fn boats() -> VideoToPlay {
    VideoToPlay {
        name: VideoKey {
            title: TitleKey::new(TitleKind::Movie, "Paper Boats", None),
            episode: None,
        },
        version: "Paper Boats.mkv".to_owned(),
        file: PathBuf::from("/media/Films/Paper Boats.mkv"),
        subtitles: vec![PathBuf::from("/media/Films/Paper Boats.en.srt")],
    }
}

/// Two looks at each second from `first` to `last`.
fn seconds(first: u64, last: u64) -> Vec<Answer> {
    (first..=last)
        .flat_map(|at| [at, at])
        .map(|at| Ok(PlaybackStatus::At(second(at))))
        .collect()
}

struct Played {
    answer: Result<bool, PlayError>,
    log: Vec<String>,
    news: Vec<PlayNews>,
    opened_at: Vec<u64>,
    watch: Watch,
}

fn play_with(
    mut store: FakeProgress,
    rhythm: &FakeRhythm,
    start_at: u64,
    scripts: Vec<Vec<Answer>>,
) -> Played {
    let log = Log::default();
    store.log = Rc::clone(&log);
    let player = ScriptedPlayer::new(&log, scripts);
    let mut news = Vec::new();

    let answer = play_video(
        &player,
        &mut store,
        &boats(),
        Duration::from_secs(start_at),
        rhythm,
        &mut |new| news.push(new),
    );

    let opened = player.opened.borrow();
    assert!(
        opened
            .iter()
            .all(|request| request.video == boats().file && request.subtitles == boats().subtitles)
    );
    Played {
        answer,
        log: log.take(),
        news,
        opened_at: opened.iter().map(|r| r.start_at.as_secs()).collect(),
        watch: store.progress.about(&boats().name),
    }
}

fn play(start_at: u64, script: Vec<Answer>) -> Played {
    play_with(
        FakeProgress::default(),
        &FakeRhythm::endless(),
        start_at,
        vec![script],
    )
}

fn then(mut script: Vec<Answer>, end: Answer) -> Vec<Answer> {
    script.push(end);
    script
}

#[test]
fn the_minute_is_saved_every_five_seconds_and_when_the_player_closes() {
    let played = play(20, then(seconds(20, 32), Ok(Closed)));

    assert_eq!(played.log, ["save 25", "save 30", "save 32"]);
    assert!(!played.answer.unwrap());
    assert_eq!(played.opened_at, [20]);
    assert_eq!(played.watch.version.as_deref(), Some("Paper Boats.mkv"));
    assert!(played.watch.changed_at > 1_000_000);
}

#[test]
fn the_minute_is_saved_once_when_the_video_is_paused() {
    let mut script = seconds(20, 22);
    script.extend((0..140).map(|_| Ok(PlaybackStatus::At(second(22)))));

    let played = play(20, then(script, Ok(Closed)));

    assert_eq!(played.log, ["save 22"]);
    // That was after five seconds, and not when the player closed, much later.
    assert_eq!(played.watch.changed_at, 1_000_005);
}

#[test]
fn the_viewer_hears_that_it_opened_and_then_each_second() {
    let played = play(0, then(seconds(0, 2), Ok(Closed)));

    assert_eq!(
        played.news,
        [
            PlayNews::Opened,
            PlayNews::At(second(0)),
            PlayNews::At(second(1)),
            PlayNews::At(second(2))
        ]
    );
}

#[test]
fn a_video_that_gets_past_ninety_percent_is_finished() {
    let played = play(84, then(seconds(84, 97), Ok(Closed)));

    assert!(played.answer.unwrap());
    assert!(played.watch.watched);
    assert_eq!(played.watch.position, None);
}

fn play_marking(marks: &[(usize, bool)], before: Watch, script: Vec<Answer>) -> Played {
    let mut store = FakeProgress {
        marks: marks.to_vec(),
        ..FakeProgress::default()
    };
    store.progress.videos.insert(boats().name, before);
    let script = then(script, Ok(Closed));
    play_with(store, &FakeRhythm::endless(), 20, vec![script])
}

#[test]
fn a_video_that_is_marked_while_it_plays_stays_watched() {
    let played = play_marking(&[(1, true)], Watch::default(), seconds(20, 37));

    assert_eq!(
        played.log,
        ["save 25", "nothing new", "nothing new", "nothing new"]
    );
    assert!(played.watch.watched);
    assert_eq!(played.watch.position, None);

    // Also before its first minute was saved.
    let played = play_marking(&[(0, true)], Watch::default(), seconds(20, 27));
    assert_eq!(played.log, ["nothing new", "nothing new"]);
    assert!(played.watch.watched);
}

#[test]
fn the_minutes_are_saved_again_when_the_mark_is_taken_away_while_it_plays() {
    let marks = [(1, true), (2, false)];
    let played = play_marking(&marks, Watch::default(), seconds(20, 37));

    assert_eq!(played.log, ["save 25", "nothing new", "save 35", "save 37"]);
    assert!(!played.watch.watched);
}

#[test]
fn a_watched_video_that_is_played_again_saves_its_minutes() {
    let watched = Watch::default().marked(true, 1000);

    let played = play_marking(&[], watched, seconds(20, 32));

    assert_eq!(played.log, ["save 25", "save 30", "save 32"]);
    assert!(played.watch.watched);
}

#[test]
fn going_back_after_the_end_saves_the_minutes_too() {
    let script = [seconds(88, 95), seconds(20, 32)].concat_answers();

    let played = play_marking(&[], Watch::default(), script);

    assert_eq!(played.log.last().unwrap(), "save 32");
    assert_eq!(played.watch.position, Some(second(32)));
    assert!(played.watch.watched);
}

#[test]
fn a_player_closed_before_it_says_anything_changes_nothing() {
    let played = play(0, vec![Ok(Loading), Ok(Closed)]);

    assert_eq!(played.log, Vec::<String>::new());
    assert_eq!(played.watch, Watch::default());
    assert!(!played.answer.unwrap());
}

#[test]
fn a_video_without_a_length_plays_and_nothing_is_saved() {
    let script = [vec![Ok(Loading)], (0..30).map(|_| Ok(NoLength)).collect()].concat_answers();
    let played = play(0, then(script, Ok(Closed)));

    assert_eq!(played.news, [PlayNews::Opened, PlayNews::NoLength]);
    assert_eq!(played.log, Vec::<String>::new());
}

#[test]
fn a_player_that_is_silent_for_long_goes_on_where_it_is_then() {
    let mut script = seconds(20, 26);
    script.extend((0..600).map(|_| Ok(Loading)));
    script.extend((0..10).map(|_| Err(PlayerError::UnexpectedAnswer("?".into()))));
    script.extend(seconds(27, 28));

    let played = play(20, then(script, Ok(Closed)));

    assert_eq!(played.log, ["save 25", "save 26", "save 27", "save 28"]);
}

#[test]
fn the_viewer_hears_twice_a_minute_that_a_paused_video_is_still_open() {
    let paused = [
        seconds(20, 21),
        (0..140)
            .map(|_| Ok(PlaybackStatus::At(second(21))))
            .collect(),
    ];
    let played = play(20, then(paused.concat_answers(), Ok(Closed)));

    assert_eq!(
        played.news,
        [
            PlayNews::Opened,
            PlayNews::At(second(20)),
            PlayNews::At(second(21)),
            PlayNews::At(second(21)),
            PlayNews::At(second(21)),
        ]
    );
}

// Such as when the viewer goes to another place and makes a break there at once.
#[test]
fn a_paused_video_is_saved_before_it_is_closed() {
    let paused = [
        seconds(20, 21),
        (0..140)
            .map(|_| Ok(PlaybackStatus::At(second(21))))
            .collect(),
    ];
    let played = play(20, then(paused.concat_answers(), Ok(Closed)));

    assert_eq!(played.log, ["save 21"]);
    assert_eq!(played.watch.changed_at, 1_000_005);
}

#[test]
fn making_place_for_another_video_saves_first_and_closes_then() {
    let played = play_with(
        FakeProgress::default(),
        &FakeRhythm::stopping_after(4),
        20,
        vec![seconds(20, 30)],
    );

    assert_eq!(played.log, ["save 21", "close"]);
    assert!(!played.answer.unwrap());
}

#[test]
fn a_disk_that_fails_for_a_moment_costs_only_that_moment() {
    let store = || FakeProgress {
        failures: 1,
        ..FakeProgress::default()
    };

    let played = play_with(
        store(),
        &FakeRhythm::endless(),
        20,
        vec![then(seconds(20, 27), Ok(Closed))],
    );
    assert_eq!(played.log, ["save 25", "save 27"]);
    assert!(played.answer.is_ok());

    // When the last one fails, the viewer has to know. The player still closes.
    let played = play_with(
        store(),
        &FakeRhythm::stopping_after(4),
        20,
        vec![seconds(20, 30)],
    );
    assert_eq!(played.log, ["close"]);
    assert!(matches!(played.answer, Err(PlayError::Store(_))));
}

// The minute comes from another copy, which was longer.
#[test]
fn a_copy_that_is_shorter_than_the_saved_minute_starts_from_the_beginning() {
    let ended_at_once = vec![Ok(Loading), Ok(Closed)];
    let played = play_with(
        FakeProgress::default(),
        &FakeRhythm::endless(),
        95,
        vec![ended_at_once, then(seconds(0, 3), Ok(Closed))],
    );

    assert_eq!(played.opened_at, [95, 0]);
    assert_eq!(played.log, ["save 3"]);

    // Someone who closes a slow player does not want it back.
    let slow = then((0..20).map(|_| Ok(Loading)).collect(), Ok(Closed));
    assert_eq!(play(95, slow).opened_at, [95]);
}

// The minute of this very copy can not be past its end, so the viewer closed it.
#[test]
fn a_video_that_the_viewer_closes_at_once_is_not_opened_again() {
    let mut store = FakeProgress::default();
    let watch = Watch::default().reached(second(60), &boats().version, 1000);
    store.progress.videos.insert(boats().name, watch.clone());

    let closed_at_once = vec![Ok(Loading), Ok(Closed)];
    let played = play_with(store, &FakeRhythm::endless(), 60, vec![closed_at_once]);

    assert_eq!(played.opened_at, [60]);
    assert_eq!(played.watch, watch);
    assert!(!played.answer.unwrap());
}

#[test]
fn a_player_that_does_not_open_is_an_error() {
    let never = play_with(
        FakeProgress::default(),
        &FakeRhythm::endless(),
        0,
        Vec::new(),
    );
    assert!(matches!(
        never.answer,
        Err(PlayError::Player(PlayerError::CouldNotStart(_)))
    ));
    assert_eq!(never.news, []);

    let broken = play(0, vec![Err(PlayerError::ClosedEarly("code 1".into()))]);
    assert!(matches!(
        broken.answer,
        Err(PlayError::Player(PlayerError::ClosedEarly(_)))
    ));
}

/// Answers hold errors, which can not be copied, so `concat` does not take them.
trait ConcatAnswers {
    fn concat_answers(self) -> Vec<Answer>;
}

impl<const N: usize> ConcatAnswers for [Vec<Answer>; N] {
    fn concat_answers(self) -> Vec<Answer> {
        self.into_iter().flatten().collect()
    }
}
