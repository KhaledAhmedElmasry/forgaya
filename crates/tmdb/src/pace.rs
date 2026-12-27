use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// Keeps some time between questions, so Forgaya stays a polite guest.
#[derive(Debug)]
pub(crate) struct Pace {
    gap: Duration,
    next: Mutex<Instant>,
}

impl Pace {
    pub(crate) fn new(gap: Duration) -> Self {
        Self {
            gap,
            next: Mutex::new(Instant::now()),
        }
    }

    /// Waits until it is this question's turn.
    pub(crate) fn wait(&self) {
        thread::sleep(self.turn().saturating_duration_since(Instant::now()));
    }

    /// Lets nobody ask for a while, because TMDB said so.
    pub(crate) fn pause(&self, pause: Duration) {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        *next = (*next).max(Instant::now() + pause);
    }

    fn turn(&self) -> Instant {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        let turn = (*next).max(Instant::now());
        *next = turn + self.gap;
        turn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_at_once_are_spread_out() {
        let pace = Pace::new(Duration::from_millis(5));
        let start = Instant::now();

        thread::scope(|scope| {
            for _ in 0..5 {
                scope.spawn(|| (0..4).for_each(|_| pace.wait()));
            }
        });

        // 20 turns have 19 gaps between them.
        assert!(start.elapsed() >= Duration::from_millis(95));
    }

    #[test]
    fn a_pause_holds_everyone_back() {
        let pace = Pace::new(Duration::ZERO);
        let start = Instant::now();

        pace.pause(Duration::from_millis(50));
        pace.wait();

        assert!(start.elapsed() >= Duration::from_millis(50));
    }
}
