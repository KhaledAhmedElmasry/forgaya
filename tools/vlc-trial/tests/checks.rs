//! Runs the trial against a pretend VLC, with one fault at a time.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use forgaya_actions::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
use forgaya_core::PlaybackPosition;
use forgaya_vlc_trial::{Outcome, Report, Timing, run};

#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    NeverReports,
    IgnoresTheStartPosition,
    StaysOpenAtTheEnd,
}

/// Plays ten seconds of video between two looks. The viewer closes the first
/// window at `viewer_closes_at`.
struct PretendVlc {
    length: u64,
    viewer_closes_at: u64,
    fault: Fault,
    log: Rc<RefCell<Log>>,
}

#[derive(Default)]
struct Log {
    opened_at: Vec<u64>,
    still_open: usize,
}

struct PretendWindow {
    now: u64,
    length: u64,
    closes_at: u64,
    fault: Fault,
    open: bool,
    log: Rc<RefCell<Log>>,
}

impl Player for PretendVlc {
    fn open(&self, request: &PlayRequest) -> Result<Box<dyn PlayerSession>, PlayerError> {
        let mut log = self.log.borrow_mut();
        let is_first = log.opened_at.is_empty();
        log.opened_at.push(request.start_at.as_secs());
        log.still_open += 1;

        Ok(Box::new(PretendWindow {
            now: if self.fault == Fault::IgnoresTheStartPosition {
                0
            } else {
                request.start_at.as_secs()
            },
            length: self.length,
            closes_at: if is_first {
                self.viewer_closes_at
            } else {
                self.length
            },
            fault: self.fault,
            open: true,
            log: Rc::clone(&self.log),
        }))
    }
}

impl PlayerSession for PretendWindow {
    fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
        let at_end = self.now >= self.closes_at.min(self.length);
        let stuck = self.fault == Fault::StaysOpenAtTheEnd && self.closes_at == self.length;
        if at_end && !stuck {
            self.close()?;
        }
        if !self.open {
            return Ok(PlaybackStatus::Closed);
        }

        let position = PlaybackPosition::new(
            Duration::from_secs(self.now),
            Duration::from_secs(self.length),
        );
        self.now += 10;

        Ok(match position {
            Some(position) if self.fault != Fault::NeverReports => PlaybackStatus::At(position),
            _ => PlaybackStatus::Loading,
        })
    }

    fn closed_at_once(&self) -> bool {
        false
    }

    fn close(&mut self) -> Result<(), PlayerError> {
        if self.open {
            self.open = false;
            self.log.borrow_mut().still_open -= 1;
        }
        Ok(())
    }
}

fn try_out(length: u64, fault: Fault) -> (Report, Rc<RefCell<Log>>) {
    try_out_closing_at(130, length, fault)
}

fn try_out_closing_at(
    viewer_closes_at: u64,
    length: u64,
    fault: Fault,
) -> (Report, Rc<RefCell<Log>>) {
    let (report, log, _) = try_out_and_listen(viewer_closes_at, length, fault);
    (report, log)
}

fn try_out_and_listen(
    viewer_closes_at: u64,
    length: u64,
    fault: Fault,
) -> (Report, Rc<RefCell<Log>>, Vec<String>) {
    let log = Rc::new(RefCell::new(Log::default()));
    let vlc = PretendVlc {
        length,
        viewer_closes_at,
        fault,
        log: Rc::clone(&log),
    };
    let timing = Timing {
        check_every: Duration::from_millis(1),
        give_up_after: Duration::from_millis(100),
    };

    let mut said = Vec::new();
    let report = run(&vlc, Path::new("film.mkv"), timing, &mut |line| {
        said.push(line.to_owned());
    });
    (report, log, said)
}

fn marks(report: &Report) -> Vec<&'static str> {
    report
        .checks
        .iter()
        .map(|check| match check.outcome {
            Outcome::Passed(_) => "pass",
            Outcome::Failed(_) => "fail",
            Outcome::NotRun => "skip",
        })
        .collect()
}

#[test]
fn a_healthy_vlc_passes_every_check() {
    let (report, log) = try_out(600, Fault::None);

    assert_eq!(marks(&report), ["pass", "pass", "pass"]);
    // From the start, then where the viewer stopped, then ten seconds before the end.
    assert_eq!(log.borrow().opened_at, [0, 120, 590]);
}

#[test]
fn stopping_close_to_the_start_checks_the_resume_from_the_middle() {
    let (_, log) = try_out_closing_at(30, 600, Fault::None);

    assert_eq!(log.borrow().opened_at, [0, 300, 590]);
}

#[test]
fn a_vlc_that_never_reports_fails_the_first_check_and_skips_the_rest() {
    let (report, _) = try_out(600, Fault::NeverReports);

    assert_eq!(marks(&report), ["fail", "skip", "skip"]);
}

#[test]
fn a_vlc_that_ignores_the_start_position_fails_the_second_check() {
    let (report, _) = try_out(600, Fault::IgnoresTheStartPosition);

    assert_eq!(marks(&report)[1], "fail");
}

#[test]
fn a_vlc_that_stays_open_at_the_end_fails_the_third_check() {
    let (report, _) = try_out(600, Fault::StaysOpenAtTheEnd);

    assert_eq!(marks(&report), ["pass", "pass", "fail"]);
}

#[test]
fn no_window_is_left_open() {
    for fault in [
        Fault::None,
        Fault::NeverReports,
        Fault::IgnoresTheStartPosition,
        Fault::StaysOpenAtTheEnd,
    ] {
        let (_, log) = try_out(600, fault);

        assert_eq!(log.borrow().still_open, 0);
    }
}

#[test]
fn a_video_that_is_too_short_to_tell_is_refused() {
    let (report, log) = try_out(40, Fault::None);

    assert_eq!(marks(&report), ["fail", "skip", "skip"]);
    assert!(report.to_string().contains("at least 2 minutes"));
    assert!(report.to_string().contains("VLC says it is 0:00:40 long"));
    assert_eq!(log.borrow().opened_at.len(), 1);
}

#[test]
fn the_viewer_hears_at_once_that_a_video_is_too_short() {
    let (_, _, said) = try_out_and_listen(130, 40, Fault::None);

    let warnings: Vec<_> = said
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("too short"))
        .collect();
    let last_position = said.iter().rposition(|line| line.starts_with("  "));

    assert_eq!(warnings.len(), 1, "{said:?}");
    assert!(Some(warnings[0].0) < last_position, "{said:?}");
}

#[test]
fn a_long_enough_video_brings_no_warning() {
    let (_, _, said) = try_out_and_listen(130, 120, Fault::None);

    assert!(!said.iter().any(|line| line.contains("too short")));
}
