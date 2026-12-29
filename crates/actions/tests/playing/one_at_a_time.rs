//! One video makes place for another, and the app waits for the last one.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use forgaya_actions::{NowPlaying, Stopping};

const MOMENT: Duration = Duration::from_millis(5);

type Log = Arc<Mutex<Vec<String>>>;

/// A video that plays until it is stopped, and then needs a moment to save and close.
fn endless(
    name: &str,
    log: &Log,
) -> impl FnOnce(&Stopping, &dyn Fn()) -> Result<(), String> + Send + use<> {
    let (name, log) = (name.to_owned(), Arc::clone(log));
    move |stopping, opened| {
        let say = |what: &str| log.lock().unwrap().push(format!("{name} {what}"));
        say("opens");
        opened();
        while stopping.wait(MOMENT) {}
        thread::sleep(MOMENT * 4);
        say("is saved and closed");
        Ok(())
    }
}

fn wait_until(is_so: impl Fn() -> bool) {
    for _ in 0..400 {
        if is_so() {
            return;
        }
        thread::sleep(MOMENT);
    }
    panic!("it did not happen in 2 seconds");
}

#[test]
fn a_new_video_opens_only_after_the_one_before_is_saved_and_closed() {
    let (now, log) = (Arc::new(NowPlaying::default()), Log::default());

    now.play(endless("Boats", &log)).unwrap();
    now.play(endless("Tide", &log)).unwrap();

    assert_eq!(
        *log.lock().unwrap(),
        ["Boats opens", "Boats is saved and closed", "Tide opens"]
    );
}

#[test]
fn videos_that_are_started_at_the_same_moment_never_mix() {
    let (now, log) = (Arc::new(NowPlaying::default()), Log::default());

    thread::scope(|scope| {
        for number in 0..8 {
            let (now, log) = (&now, &log);
            scope.spawn(move || now.play(endless(&number.to_string(), log)).unwrap());
        }
    });
    now.play(endless("last", &log)).unwrap();

    let log = log.lock().unwrap();
    assert_eq!(log.len(), 17);
    for lines in log.as_chunks::<2>().0 {
        let name = lines[0].strip_suffix(" opens").unwrap();
        assert_eq!(lines[1], format!("{name} is saved and closed"));
    }
}

#[test]
fn it_answers_when_the_player_has_opened_or_why_it_did_not() {
    let now = Arc::new(NowPlaying::default());

    let answer = now.play(|_, _| Err("no player"));
    assert_eq!(answer, Err("no player"));

    let (end, ended) = mpsc::channel::<()>();
    let answer = now.play(move |_, opened| {
        opened();
        ended.recv().unwrap();
        Err("too late")
    });
    assert_eq!(answer, Ok(()));
    end.send(()).unwrap();
}

#[test]
fn the_app_leaves_when_the_video_ends_and_not_before() {
    let now = Arc::new(NowPlaying::default());
    let left = Arc::new(AtomicUsize::new(0));
    let leave = || {
        let left = Arc::clone(&left);
        move || {
            left.fetch_add(1, Ordering::SeqCst);
        }
    };
    let (end, ended) = mpsc::channel::<()>();

    assert!(!now.is_playing());
    assert!(!now.leave_after(leave()), "nothing plays yet");
    now.play(move |_, opened| {
        opened();
        ended.recv().unwrap();
        Ok::<_, ()>(())
    })
    .unwrap();
    assert!(now.is_playing());
    assert!(now.leave_after(leave()));
    thread::sleep(MOMENT * 4);
    assert_eq!(left.load(Ordering::SeqCst), 0);

    end.send(()).unwrap();
    wait_until(|| left.load(Ordering::SeqCst) == 1);
    assert!(!now.is_playing());
    assert!(!now.stay(), "it is too late to stay");
    assert!(!now.leave_after(leave()), "nothing plays any more");
}

#[test]
fn the_app_stays_when_it_is_opened_again_in_time() {
    let now = Arc::new(NowPlaying::default());
    let (end, ended) = mpsc::channel::<()>();
    now.play(move |_, opened| {
        opened();
        ended.recv().unwrap();
        Ok::<_, ()>(())
    })
    .unwrap();

    assert!(now.leave_after(|| panic!("it was told to stay")));
    assert!(now.stay());
    end.send(()).unwrap();

    wait_until(|| !now.leave_after(|| {}));
}

// The window closes then, and until it is gone nobody may count on it.
#[test]
fn it_is_too_late_to_stay_when_nothing_played() {
    let now = Arc::new(NowPlaying::default());
    assert!(now.stay());

    assert!(!now.leave_after(|| panic!("nothing plays")));

    assert!(!now.stay());
}

// While one video makes place for another, nothing plays for a moment.
#[test]
fn the_app_does_not_leave_between_two_videos() {
    let (now, log) = (Arc::new(NowPlaying::default()), Log::default());
    let left = Arc::new(AtomicUsize::new(0));
    now.play(endless("Boats", &log)).unwrap();

    let leaving = Arc::clone(&left);
    assert!(now.leave_after(move || {
        leaving.fetch_add(1, Ordering::SeqCst);
    }));
    now.play(endless("Tide", &log)).unwrap();

    assert_eq!(left.load(Ordering::SeqCst), 0);
}

#[test]
fn a_video_that_fails_badly_does_not_keep_the_app_open() {
    let now = Arc::new(NowPlaying::default());
    now.play::<()>(|_, opened| {
        opened();
        thread::sleep(MOMENT * 2);
        panic!("this panic is part of the test")
    })
    .unwrap();

    wait_until(|| !now.leave_after(|| {}));
    assert_eq!(
        now.play(|_, _| Err("the next one is tried")),
        Err("the next one is tried")
    );
}
