//! These tests open the real VLC, so they need VLC and ffmpeg installed:
//!
//! ```text
//! cargo test -p forgaya-vlc --test real_vlc -- --ignored
//! ```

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
    let film = folder.join("فيلم تجربة & test (2020).mp4");
    let made = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "lavfi"])
        .args(["-i", "testsrc=size=320x180:rate=10"])
        .args(["-t", "120", "-pix_fmt", "yuv420p"])
        .arg(&film)
        .status()
        .expect("ffmpeg is needed for this test");
    assert!(made.success());
    film
}

fn open(film: &Path, start_at: Duration) -> Box<dyn PlayerSession> {
    VlcPlayer::new(find_vlc().expect("VLC is needed for this test"))
        .open(&PlayRequest {
            video: film.to_path_buf(),
            start_at,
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
        PlaybackStatus::Loading => None,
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

#[test]
#[ignore = "opens the real VLC"]
fn vlc_closes_by_itself_when_the_film_ends() {
    let folder = tempfile::tempdir().unwrap();
    let film = make_film(folder.path());

    let mut session = open(&film, Duration::from_secs(116));

    wait_for(|| (session.status().unwrap() == PlaybackStatus::Closed).then_some(()));
}

#[test]
fn a_missing_program_is_an_error_and_not_a_crash() {
    let player = VlcPlayer::new(PathBuf::from("/nowhere/vlc"));

    let opened = player.open(&PlayRequest {
        video: PathBuf::from("film.mp4"),
        start_at: Duration::ZERO,
    });

    assert!(matches!(opened, Err(PlayerError::CouldNotStart(_))));
}
