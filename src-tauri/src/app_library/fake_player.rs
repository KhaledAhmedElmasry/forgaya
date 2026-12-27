use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use forgaya_actions::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
use forgaya_core::PlaybackPosition;

/// A player that does what the test says. Each time it is opened is a new window.
#[derive(Clone, Default)]
pub struct FakePlayer(Arc<Mutex<Windows>>);

#[derive(Default)]
struct Windows {
    opened: Vec<PlayRequest>,
    /// What the last window says.
    status: Option<PlaybackStatus>,
    /// How often someone looked since the status changed.
    looks: usize,
}

struct FakeWindow {
    windows: Arc<Mutex<Windows>>,
    number: usize,
}

impl FakePlayer {
    fn windows(&self) -> MutexGuard<'_, Windows> {
        self.0.lock().unwrap()
    }

    /// Says something from now on, and waits until Forgaya heard it.
    fn say(&self, status: PlaybackStatus) {
        {
            let mut windows = self.windows();
            windows.status = Some(status);
            windows.looks = 0;
        }
        for _ in 0..500 {
            if self.windows().looks > 0 {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("nobody looked at the player in 5 seconds");
    }

    /// Goes to this second of a video of 100 seconds.
    pub fn go_to(&self, second: u64) {
        let position = PlaybackPosition::new(Duration::from_secs(second), Duration::from_secs(100));
        self.say(PlaybackStatus::At(position.unwrap()));
    }

    pub fn has_no_length(&self) {
        self.say(PlaybackStatus::NoLength);
    }

    pub fn close(&self) {
        self.say(PlaybackStatus::Closed);
    }

    pub fn last_opened(&self) -> PlayRequest {
        self.windows().opened.last().unwrap().clone()
    }

    pub fn times_opened(&self) -> usize {
        self.windows().opened.len()
    }
}

impl Player for FakePlayer {
    fn open(&self, request: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError> {
        let mut windows = self.windows();
        windows.opened.push(request.clone());
        windows.status = Some(PlaybackStatus::Loading);
        Ok(Box::new(FakeWindow {
            windows: Arc::clone(&self.0),
            number: windows.opened.len(),
        }))
    }
}

impl PlayerSession for FakeWindow {
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
        let mut windows = self.windows.lock().unwrap();
        assert_eq!(windows.opened.len(), self.number, "an old window is asked");
        windows.looks += 1;
        Ok(windows.status.unwrap())
    }

    fn closed_at_once(&self) -> bool {
        false
    }

    fn close(&mut self) -> Result<(), PlayerError> {
        Ok(())
    }
}
