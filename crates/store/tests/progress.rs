//! What was watched stays on the disk, whatever happens to the files.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use forgaya_actions::{LibraryFolders, LibraryStore, MatchStore, ProgressStore};
use forgaya_core::{EpisodePlace, PlaybackPosition, TitleKey, TitleKind, VideoKey, Watch};
use forgaya_store::SqliteStore;

/// Later than all that these tests save.
const NOW: i64 = 1_900_000_000;

fn open(folder: &Path) -> SqliteStore {
    SqliteStore::open(&folder.join("forgaya.db")).unwrap()
}

fn boats(year: Option<u16>) -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Movie, "Paper Boats", year),
        episode: None,
    }
}

fn tide(season: u16, episode: u16) -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Series, "Tide", None),
        episode: Some(EpisodePlace { season, episode }),
    }
}

fn halfway() -> Watch {
    Watch {
        watched: false,
        position: PlaybackPosition::new(
            Duration::from_millis(1_800_250),
            Duration::from_secs(3600),
        ),
        version: Some("قوارب/Paper Boats.mkv".to_owned()),
        changed_at: 1_800_000_000,
        played_at: Some(1_799_000_000),
        unmarked_at: Some(1_790_000_000),
    }
}

fn watched() -> Watch {
    Watch {
        watched: true,
        changed_at: 1_700_000_000,
        ..Watch::default()
    }
}

fn save(store: &mut SqliteStore, video: &VideoKey, watch: &Watch) {
    store
        .change_watches(std::slice::from_ref(video), 0, &|_, _| watch.clone())
        .unwrap();
}

#[test]
fn everything_about_a_video_is_still_there_after_closing_the_app() {
    let disk = tempfile::tempdir().unwrap();
    let saved = [
        (boats(None), halfway()),
        (boats(Some(2011)), watched()),
        // A special before the first one, which is not a movie.
        (tide(0, 0), watched()),
        (tide(2, 10), halfway()),
    ];
    {
        let mut store = open(disk.path());
        for (video, watch) in &saved {
            save(&mut store, video, watch);
        }
    }

    let progress = open(disk.path()).progress().unwrap();

    assert_eq!(progress.videos, saved.into());
}

#[test]
fn other_folders_and_a_removed_key_leave_it_alone() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    save(&mut store, &boats(None), &halfway());

    store
        .change_folders(&LibraryFolders {
            main: PathBuf::from("/media"),
            movies: "Films".to_owned(),
            series: "Shows".to_owned(),
        })
        .unwrap();
    store.forget_all_but_choices().unwrap();

    assert_eq!(store.progress().unwrap().about(&boats(None)), halfway());
}

#[test]
fn what_version_0_5_saved_stays() {
    let disk = tempfile::tempdir().unwrap();
    let old = rusqlite::Connection::open(disk.path().join("forgaya.db")).unwrap();
    old.execute_batch(include_str!("version_0_5.sql")).unwrap();
    drop(old);

    let progress = open(disk.path()).progress().unwrap();

    let left = Watch {
        version: Some("Paper Boats (2011).mkv".to_owned()),
        changed_at: 1_790_000_000,
        played_at: Some(1_790_000_000),
        unmarked_at: None,
        ..halfway()
    };
    assert_eq!(progress.about(&boats(Some(2011))), left);
    let watched = Watch::default().marked(true, 1_790_000_001);
    assert_eq!(progress.about(&tide(1, 2)), watched);
}

#[test]
fn a_change_starts_from_what_is_saved() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    save(&mut store, &tide(1, 1), &halfway());

    store
        .change_watches(&[tide(1, 1), tide(1, 2)], NOW, &|watch, now| {
            watch.marked(true, now)
        })
        .unwrap();

    let progress = store.progress().unwrap();
    assert_eq!(
        progress.about(&tide(1, 1)),
        Watch {
            watched: true,
            position: None,
            changed_at: NOW,
            unmarked_at: None,
            ..halfway()
        }
    );
    assert!(progress.about(&tide(1, 2)).watched);
}

#[test]
fn what_does_not_change_is_not_written() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());

    store
        .change_watches(&[tide(1, 1)], NOW, &|watch, now| watch.marked(false, now))
        .unwrap();

    assert_eq!(store.progress().unwrap().videos.len(), 0);
}

// A computer can get a wrong clock from another system on it, or from an empty battery.
#[test]
fn what_was_done_last_stays_last_when_the_clock_is_set_back() {
    let disk = tempfile::tempdir().unwrap();
    let mut store = open(disk.path());
    let mut mark = |episode, now| {
        store
            .change_watches(&[tide(1, episode)], now, &|watch, now| {
                watch.marked(true, now)
            })
            .unwrap();
        store
            .progress()
            .unwrap()
            .about(&tide(1, episode))
            .changed_at
    };

    let first = mark(5, 2_000_000_000);
    let second = mark(2, 1_800_000_000);
    let third = mark(3, 1_800_000_010);

    assert_eq!(first, 2_000_000_000);
    assert!(first < second && second < third, "{second} {third}");
    assert_eq!(mark(4, 2_100_000_000), 2_100_000_000);
}

// A video plays and saves while the viewer marks things by hand, and two Forgayas can
// be open for a moment.
#[test]
fn changes_at_the_same_moment_are_all_kept() {
    const TIMES: i64 = 50;
    let disk = tempfile::tempdir().unwrap();
    drop(open(disk.path()));

    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let mut store = open(disk.path());
                for _ in 0..TIMES {
                    store
                        .change_watches(&[tide(1, 1)], 0, &|watch, _| Watch {
                            changed_at: watch.changed_at + 1,
                            ..watch
                        })
                        .unwrap();
                }
            });
        }
    });

    let progress = open(disk.path()).progress().unwrap();
    assert_eq!(progress.about(&tide(1, 1)).changed_at, 4 * TIMES);
}

#[test]
fn a_title_stays_out_of_continue_watching_until_it_is_played() {
    let disk = tempfile::tempdir().unwrap();
    let (tide_title, boats_title) = (tide(1, 1).title, boats(Some(2011)).title);
    let is_put_away = |title: &TitleKey| {
        let progress = open(disk.path()).progress().unwrap();
        progress.is_put_away(title)
    };
    let play = |video: VideoKey| {
        open(disk.path())
            .change_watches(&[video], NOW, &|watch, now| {
                watch.reached(halfway().position.unwrap(), "a copy", now)
            })
            .unwrap();
    };
    play(tide(1, 1));
    play(boats(Some(2011)));

    let titles = [tide_title.clone(), boats_title.clone()];
    open(disk.path()).put_away(&titles, NOW).unwrap();
    assert!(is_put_away(&tide_title));
    assert!(is_put_away(&boats_title));
    let other_boats = boats(None).title;
    assert!(!is_put_away(&other_boats));

    // It is played in the same second, and the clock can have been set back meanwhile.
    play(tide(1, 2));
    assert!(!is_put_away(&tide_title));
    assert!(is_put_away(&boats_title));
    open(disk.path()).put_away(&titles, 1000).unwrap();
    assert!(is_put_away(&tide_title));
}
