use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;

use super::match_library::locked;
use super::{MatchError, MatchProgress};

/// How many titles are looked up at the same time.
const WORKERS: usize = 6;

/// Counts the work of a run, and tells about each step.
pub(super) struct Count<'a> {
    progress: Mutex<MatchProgress>,
    tell: &'a (dyn Fn(MatchProgress) + Sync),
}

impl<'a> Count<'a> {
    pub(super) fn new(tell: &'a (dyn Fn(MatchProgress) + Sync)) -> Self {
        Self {
            progress: Mutex::default(),
            tell,
        }
    }

    pub(super) fn now(&self) -> MatchProgress {
        *locked(&self.progress)
    }

    fn change(&self, done: usize, more: usize) {
        let mut progress = locked(&self.progress);
        progress.done += done;
        progress.total += more;
        (self.tell)(*progress);
    }
}

/// Works on all of them, several at the same time. A problem of one title is left
/// for the next run, and any other problem ends the work.
pub(super) fn work_through<T: Sync>(
    all: &[T],
    work: impl Fn(&T) -> Result<(), MatchError> + Sync,
    count: &Count,
) -> Result<(), MatchError> {
    if all.is_empty() {
        return Ok(());
    }
    count.change(0, all.len());

    let next = AtomicUsize::new(0);
    let is_over = AtomicBool::new(false);
    let problem = Mutex::new(None);
    thread::scope(|scope| {
        for _ in 0..WORKERS.min(all.len()) {
            scope.spawn(|| {
                while !is_over.load(Ordering::SeqCst) {
                    let Some(one) = all.get(next.fetch_add(1, Ordering::SeqCst)) else {
                        return;
                    };
                    match work(one) {
                        Err(error) if !error.is_about_one_title() => {
                            is_over.store(true, Ordering::SeqCst);
                            locked(&problem).get_or_insert(error);
                            return;
                        }
                        _ => count.change(1, 0),
                    }
                }
            });
        }
    });

    match problem.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
