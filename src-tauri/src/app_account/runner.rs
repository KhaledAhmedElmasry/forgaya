use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How long syncing waits.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    /// After the viewer marked something, so that a few marks become one sync.
    pub after_a_mark: Duration,
    /// While a video plays.
    pub while_playing: Duration,
    /// While nothing happens here.
    pub regular: Duration,
    /// While the window is closed.
    pub resting: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            after_a_mark: Duration::from_secs(3),
            while_playing: Duration::from_mins(1),
            regular: Duration::from_mins(5),
            resting: Duration::from_mins(15),
        }
    }
}

/// Decides when to sync. One sync runs at a time, and one that is asked for meanwhile runs
/// after it.
pub(super) struct Runner {
    pace: Pace,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    /// Whether there is an account to sync with.
    is_on: bool,
    /// When the next one that somebody asked for begins.
    asked: Option<Instant>,
    /// When the next one begins without that.
    regular: Option<Instant>,
    is_running: bool,
    /// The window is closed.
    is_resting: bool,
}

impl State {
    fn next(&self) -> Option<Instant> {
        let next = self.asked.into_iter().chain(self.regular).min();
        next.filter(|_| self.is_on)
    }

    fn is_busy(&self) -> bool {
        self.is_on && (self.asked.is_some() || self.is_running)
    }
}

impl Runner {
    pub(super) fn new(pace: Pace) -> Self {
        Self {
            pace,
            state: Mutex::default(),
            changed: Condvar::new(),
        }
    }

    /// Calls `sync` whenever it is time, and never comes back. `tell` is called when one
    /// begins and when it has ended. If `sync` panics, that is the end of that one only.
    pub(super) fn run(&self, sync: &dyn Fn(), tell: &dyn Fn()) -> ! {
        loop {
            self.wait_for_the_next();
            tell();
            let _ = catch_unwind(AssertUnwindSafe(sync));
            {
                let mut state = self.state();
                state.is_running = false;
                let pause = if state.is_resting {
                    self.pace.resting
                } else {
                    self.pace.regular
                };
                state.regular = Instant::now().checked_add(pause);
            }
            tell();
            self.changed.notify_all();
        }
    }

    fn wait_for_the_next(&self) {
        let mut state = self.state();
        loop {
            let now = Instant::now();
            let wait = match state.next() {
                Some(next) if next <= now => break,
                Some(next) => next - now,
                None => self.pace.regular,
            };
            let waited = self.changed.wait_timeout(state, wait);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
        state.asked = None;
        state.is_running = true;
    }

    /// Turns syncing on, and then the first one begins at once, or off.
    pub(super) fn turn(&self, is_on: bool) {
        let mut state = self.state();
        state.is_on = is_on;
        state.asked = is_on.then(Instant::now);
        drop(state);
        self.changed.notify_all();
    }

    /// Syncs less often while the window is closed, and at once when it opens again.
    /// Gives whether the window was closed before.
    pub(super) fn rest(&self, is_resting: bool) -> bool {
        let was_resting = std::mem::replace(&mut self.state().is_resting, is_resting);
        if was_resting && !is_resting {
            self.ask_within(Duration::ZERO);
        }
        was_resting
    }

    /// Asks for a sync after this time at most. One that comes earlier will do.
    pub(super) fn ask_within(&self, time: Duration) {
        let mut state = self.state();
        let wanted = Instant::now() + time;
        if !state.is_on || state.asked.is_some_and(|asked| asked <= wanted) {
            return;
        }
        state.asked = Some(wanted);
        drop(state);
        self.changed.notify_all();
    }

    /// Whether one runs, or begins at this moment.
    pub(super) fn is_running(&self) -> bool {
        let state = self.state();
        state.is_running || state.next().is_some_and(|next| next <= Instant::now())
    }

    pub(super) fn is_busy(&self) -> bool {
        self.state().is_busy()
    }

    /// Begins what was asked for at once, and waits until it has ended or `time` is over.
    pub(super) fn finish(&self, time: Duration) {
        let end = Instant::now() + time;
        let mut state = self.state();
        if state.asked.is_some() {
            state.asked = Some(Instant::now());
            self.changed.notify_all();
        }
        while state.is_busy() {
            let Some(left) = end.checked_duration_since(Instant::now()) else {
                return;
            };
            let waited = self.changed.wait_timeout(state, left);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
