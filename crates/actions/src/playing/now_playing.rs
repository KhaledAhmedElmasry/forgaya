use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// What is playing now. One video plays at a time, on a thread of its own.
#[derive(Default)]
pub struct NowPlaying {
    /// Held while one video takes the place of another.
    starting: Mutex<()>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// How many videos are open. It is two while one takes the place of another.
    open: usize,
    playing: Option<Playing>,
    /// What to do when nothing plays any more.
    leave: Option<Box<dyn FnOnce() + Send>>,
    has_left: bool,
}

struct Playing {
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

/// Tells a video that it has to make place for another one.
pub struct Stopping(Receiver<()>);

impl Stopping {
    /// Waits this long. The answer is `false` as soon as the video has to stop.
    #[must_use]
    pub fn wait(&self, time: Duration) -> bool {
        self.0.recv_timeout(time) == Err(RecvTimeoutError::Timeout)
    }
}

impl NowPlaying {
    /// Stops the video that plays now, waits until it is saved and closed, and then
    /// starts `video` on a new thread.
    ///
    /// `video` runs until its player closes, and calls what it is given once that has
    /// opened. This answers then, or with the error if it never came so far. An error
    /// after that has nobody to go to, so `video` has to report it itself.
    pub fn play<E: Send + 'static>(
        self: &Arc<Self>,
        video: impl FnOnce(&Stopping, &dyn Fn()) -> Result<(), E> + Send + 'static,
    ) -> Result<(), E> {
        let _starting = locked(&self.starting);
        let before = {
            let mut state = locked(&self.state);
            state.open += 1;
            state.playing.take()
        };
        let ending = Ending(Arc::clone(self));
        if let Some(before) = before {
            let _ = before.stop.send(());
            // If it panicked, it is over too.
            let _ = before.thread.join();
        }

        let (stop, stopping) = mpsc::channel();
        let (answer, answered) = mpsc::channel();
        let thread = thread::spawn(move || {
            let _ending = ending;
            let opened = || {
                let _ = answer.send(Ok(()));
            };
            if let Err(error) = video(&Stopping(stopping), &opened) {
                let _ = answer.send(Err(error));
            }
        });
        locked(&self.state).playing = Some(Playing { stop, thread });

        answered.recv().unwrap_or(Ok(()))
    }

    /// Whether a video plays, or its last minute is still being saved.
    pub fn is_playing(&self) -> bool {
        locked(&self.state).open > 0
    }

    /// Calls `leave` when the video that plays now has ended. The answer is `false`
    /// when nothing plays. Then `leave` is not called, and the app ends at once.
    pub fn leave_after(&self, leave: impl FnOnce() + Send + 'static) -> bool {
        let mut state = locked(&self.state);
        let is_playing = state.open > 0;
        if is_playing {
            state.leave = Some(Box::new(leave));
        }
        state.has_left |= !is_playing;
        is_playing
    }

    /// Takes back [`Self::leave_after`]. The answer is `false` when it is too late.
    pub fn stay(&self) -> bool {
        let mut state = locked(&self.state);
        state.leave = None;
        !state.has_left
    }
}

/// Says that a video is over, also after a panic.
struct Ending(Arc<NowPlaying>);

impl Drop for Ending {
    fn drop(&mut self) {
        let leave = {
            let mut state = locked(&self.0.state);
            state.open -= 1;
            let leave = if state.open == 0 {
                state.leave.take()
            } else {
                None
            };
            state.has_left |= leave.is_some();
            leave
        };
        if let Some(leave) = leave {
            leave();
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
