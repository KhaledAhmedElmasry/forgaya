//! These tests open the real VLC, so they need VLC and ffmpeg installed:
//!
//! ```text
//! cargo test -p forgaya-vlc --test real_vlc -- --ignored
//! ```

#[cfg(target_os = "linux")]
mod in_the_window;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use forgaya_actions::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
use forgaya_core::PlaybackPosition;
use forgaya_vlc::{VlcPlayer, find_vlc};

const FILM_LENGTH: Duration = Duration::from_secs(120);

/// A two minute film whose name has a space, Arabic letters and an ampersand.
fn make_film(folder: &Path) -> PathBuf {
    make_film_named(folder, "فيلم تجربة & test (2020).mp4", FILM_LENGTH)
}

fn make_film_named(folder: &Path, name: &str, length: Duration) -> PathBuf {
    let film = folder.join(name);
    let made = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "lavfi"])
        .args(["-i", "testsrc=size=320x180:rate=10"])
        .args(["-t", &length.as_secs().to_string(), "-pix_fmt", "yuv420p"])
        .arg(&film)
        .status()
        .expect("ffmpeg is needed for this test");
    assert!(made.success());
    film
}

fn vlc() -> VlcPlayer {
    VlcPlayer::new(find_vlc().expect("VLC is needed for this test"))
}

fn open(film: &Path, start_at: Duration) -> Box<dyn PlayerSession> {
    open_with(film, start_at, Vec::new())
}

fn open_with(film: &Path, start_at: Duration, subtitles: Vec<PathBuf>) -> Box<dyn PlayerSession> {
    vlc()
        .open(&PlayRequest {
            video: film.to_path_buf(),
            start_at,
            subtitles,
        })
        .unwrap()
}

fn wait_for<T>(mut look: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Some(found) = look() {
            return found;
        }
        thread::sleep(Duration::from_millis(200));
    }
    panic!("VLC did not get there in 20 seconds");
}

fn first_position(session: &mut dyn PlayerSession) -> PlaybackPosition {
    wait_for(|| match session.status().unwrap() {
        PlaybackStatus::At(position) => Some(position),
        PlaybackStatus::Loading | PlaybackStatus::NoLength => None,
        PlaybackStatus::Closed => panic!("VLC closed before it gave a position"),
    })
}

#[test]
#[ignore = "opens the real VLC"]
fn it_resumes_a_film_and_reports_the_position_moving_on() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    let mut session = open(&film, Duration::from_secs(60));
    let first = first_position(&mut *session);

    assert_eq!(first.length(), FILM_LENGTH);
    assert!((59..=65).contains(&first.elapsed().as_secs()), "{first:?}");
    wait_for(|| (first_position(&mut *session).elapsed() > first.elapsed()).then_some(()));

    session.close().unwrap();
    assert_eq!(session.status().unwrap(), PlaybackStatus::Closed);
}

// VLC takes some of these letters for the parts of an address.
#[test]
#[ignore = "opens the real VLC"]
fn odd_letters_in_a_name_change_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    for name in [
        "-- 50% %41 #1 + it's, a; b=c!.mp4",
        ":start-time=5.mp4",
        "[Grp] Tide {x} ~ ^ @ $HOME `y`.mp4",
        "e\u{301}t\u{e9} \u{1f3ac} \u{200f}مد.mp4",
    ] {
        let film_with_odd_name = folder.path().join(name);
        std::fs::copy(&film, &film_with_odd_name).unwrap();

        let mut session = open(&film_with_odd_name, Duration::from_secs(60));

        let position = first_position(&mut *session);
        assert!(position.elapsed().as_secs() >= 59, "{name}: {position:?}");
        session.close().unwrap();
    }
}

#[test]
#[ignore = "opens the real VLC"]
fn vlc_closes_by_itself_when_the_film_ends() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    let mut session = open(&film, Duration::from_secs(116));

    let mut last = None;
    wait_for(|| match session.status().unwrap() {
        PlaybackStatus::At(position) => {
            last = Some(position);
            None
        }
        status => (status == PlaybackStatus::Closed).then_some(()),
    });
    assert!(last.unwrap().elapsed().as_secs() >= 118, "{last:?}");
}

// Its index is at the end, so nothing says how long it is. By itself, VLC asks what to do.
#[test]
#[ignore = "opens the real VLC"]
fn a_damaged_avi_is_repaired_without_a_question_and_goes_on_where_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film_named(folder.path(), "cut.avi", Duration::from_secs(120));
    let whole = std::fs::read(&film).unwrap();
    let cut = &whole[..whole.len() / 2];
    std::fs::write(&film, cut).unwrap();

    let mut session = open(&film, Duration::from_secs(20));

    let position = first_position(&mut *session);
    assert!(
        (45..=75).contains(&position.length().as_secs()),
        "{position:?}"
    );
    assert!(
        (19..=25).contains(&position.elapsed().as_secs()),
        "{position:?}"
    );
    session.close().unwrap();
    assert!(
        std::fs::read(&film).unwrap() == cut,
        "the file is different"
    );
}

#[test]
#[ignore = "opens the real VLC"]
fn a_film_that_does_not_say_how_long_it_is_plays_without_a_length() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film_named(folder.path(), "raw.h264", Duration::from_secs(60));

    let mut session = open(&film, Duration::ZERO);

    wait_for(|| match session.status().unwrap() {
        PlaybackStatus::NoLength => Some(()),
        PlaybackStatus::Loading => None,
        status => panic!("{status:?}"),
    });
    session.close().unwrap();
}

// A copy can be shorter than the one that the minute was saved with.
#[test]
#[ignore = "opens the real VLC"]
fn a_film_that_starts_after_its_end_closes_at_once() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());
    let started = Instant::now();

    let mut session = open(&film, FILM_LENGTH * 2);

    wait_for(|| match session.status().unwrap() {
        PlaybackStatus::Closed => Some(()),
        PlaybackStatus::Loading => None,
        status => panic!("{status:?}"),
    });
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(session.closed_at_once());
}

#[test]
fn a_missing_program_is_an_error_and_not_a_crash() {
    let player = VlcPlayer::new(PathBuf::from("/nowhere/vlc"));

    let opened = player.open(&PlayRequest {
        video: PathBuf::from("film.mp4"),
        ..PlayRequest::default()
    });

    assert!(matches!(opened, Err(PlayerError::CouldNotStart(_))));
}

/// `false` is a small program that ends at once and says that it failed.
#[cfg(unix)]
#[test]
fn a_program_that_ends_before_it_answers_is_an_error() {
    let player = VlcPlayer::new(PathBuf::from("/bin/false"));

    let mut session = player.open(&PlayRequest::default()).unwrap();

    wait_for(|| match session.status() {
        Err(PlayerError::ClosedEarly(_)) => Some(()),
        Ok(PlaybackStatus::Loading) => None,
        status => panic!("{status:?}"),
    });
    session.close().unwrap();
}
