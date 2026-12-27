use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use forgaya_actions::{
    PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession, follow_playback,
};
use forgaya_core::PlaybackPosition;

use crate::report::{Check, Outcome, Report};

const READS_POSITION: &str = "Can Forgaya read the position from VLC?";
const RESUMES: &str = "Does VLC open again at the saved position?";
const CLOSES_AT_END: &str = "Does VLC close by itself when the video ends?";

const SHORTEST_VIDEO: Duration = Duration::from_secs(120);
const BEFORE_THE_END: Duration = Duration::from_secs(10);

/// VLC may land a little before or after the asked position.
const ALLOWED_EARLY: Duration = Duration::from_secs(5);
const ALLOWED_LATE: Duration = Duration::from_secs(10);

/// How often to look at VLC, and how long to wait for it.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub check_every: Duration,
    pub give_up_after: Duration,
}

/// Runs the three checks. `say` gets each line meant for the viewer.
pub fn run(player: &dyn Player, video: &Path, timing: Timing, say: &mut dyn FnMut(&str)) -> Report {
    let trial = Trial {
        player,
        video,
        timing,
    };

    say("Check 1 of 3. VLC is opening your video.");
    say("Skip to the middle, watch for about 10 seconds, then close VLC.");
    let stopped_at = match trial.read_position(say) {
        Ok(position) => position,
        Err(reason) => return report([Outcome::Failed(reason), Outcome::NotRun, Outcome::NotRun]),
    };

    say("Check 2 of 3. VLC opens again where you stopped. Do not touch it.");
    let resumed = trial.resume(stopped_at);

    say("Check 3 of 3. VLC plays the last 10 seconds. Do not touch it.");
    let ended = trial.play_the_end(stopped_at.length());

    report([
        Outcome::Passed(format!(
            "you stopped at {} of {} ({}%)",
            clock(stopped_at.elapsed()),
            clock(stopped_at.length()),
            stopped_at.percent()
        )),
        outcome(resumed),
        outcome(ended),
    ])
}

struct Trial<'a> {
    player: &'a dyn Player,
    video: &'a Path,
    timing: Timing,
}

impl Trial<'_> {
    fn read_position(&self, say: &mut dyn FnMut(&str)) -> Result<PlaybackPosition, String> {
        let mut vlc = self.open(Duration::ZERO)?;
        let mut has_warned = false;
        let mut wait = || {
            thread::sleep(self.timing.check_every);
            true
        };
        let last = follow_playback(&mut *vlc, &mut wait, &mut |status| {
            let PlaybackStatus::At(position) = status else {
                return;
            };
            if position.length() < SHORTEST_VIDEO && !has_warned {
                has_warned = true;
                say(&format!(
                    "This video is too short. {} Close VLC and start again with a longer one.",
                    length_in_words(position)
                ));
            }
            say(&format!(
                "  {} of {} ({}%)",
                clock(position.elapsed()),
                clock(position.length()),
                position.percent()
            ));
        })
        .map_err(in_words)?
        .ok_or("VLC was closed and never said where it was")?;

        if last.length() < SHORTEST_VIDEO {
            return Err(format!(
                "this video is too short. {} Please pick one of at least 2 minutes",
                length_in_words(last)
            ));
        }

        Ok(last)
    }

    fn resume(&self, stopped_at: PlaybackPosition) -> Result<String, String> {
        let asked = resume_point(stopped_at);
        let mut vlc = self.open(asked)?;

        let found = self.wait_until(&mut *vlc, |status| match status {
            PlaybackStatus::At(position) => Some(Ok(position)),
            PlaybackStatus::Closed => Some(Err("VLC closed too early".to_owned())),
            PlaybackStatus::Loading | PlaybackStatus::NoLength => None,
        });
        vlc.close().map_err(in_words)?;

        let found = found?.ok_or("VLC never said where it was")??;
        let detail = format!(
            "asked for {}, VLC opened at {}",
            clock(asked),
            clock(found.elapsed())
        );
        let allowed = asked.saturating_sub(ALLOWED_EARLY)..=asked + ALLOWED_LATE;

        if allowed.contains(&found.elapsed()) {
            Ok(detail)
        } else {
            Err(detail)
        }
    }

    fn play_the_end(&self, length: Duration) -> Result<String, String> {
        let mut vlc = self.open(length.saturating_sub(BEFORE_THE_END))?;

        let closed = self.wait_until(&mut *vlc, |status| {
            (status == PlaybackStatus::Closed).then_some(())
        });
        vlc.close().map_err(in_words)?;

        match closed? {
            Some(()) => Ok("VLC closed by itself".into()),
            None => Err("VLC stayed open after the end".into()),
        }
    }

    fn open(&self, start_at: Duration) -> Result<Box<dyn PlayerSession>, String> {
        self.player
            .open(&PlayRequest {
                video: self.video.to_path_buf(),
                start_at,
                subtitles: Vec::new(),
            })
            .map_err(in_words)
    }

    /// Looks at VLC until `answer` has what it wants, or time is up.
    fn wait_until<T>(
        &self,
        vlc: &mut dyn PlayerSession,
        answer: impl Fn(PlaybackStatus) -> Option<T>,
    ) -> Result<Option<T>, String> {
        let deadline = Instant::now() + self.timing.give_up_after;

        while Instant::now() < deadline {
            if let Some(found) = answer(vlc.status().map_err(in_words)?) {
                return Ok(Some(found));
            }
            thread::sleep(self.timing.check_every);
        }

        Ok(None)
    }
}

/// Where the viewer stopped, or the middle if that is too close to an end to
/// tell a resumed video from one that simply started or finished.
fn resume_point(stopped_at: PlaybackPosition) -> Duration {
    if (10..=80).contains(&stopped_at.percent()) {
        stopped_at.elapsed()
    } else {
        stopped_at.length() / 2
    }
}

fn report(outcomes: [Outcome; 3]) -> Report {
    Report {
        checks: [READS_POSITION, RESUMES, CLOSES_AT_END]
            .into_iter()
            .zip(outcomes)
            .map(|(question, outcome)| Check { question, outcome })
            .collect(),
    }
}

fn outcome(result: Result<String, String>) -> Outcome {
    match result {
        Ok(detail) => Outcome::Passed(detail),
        Err(detail) => Outcome::Failed(detail),
    }
}

fn length_in_words(position: PlaybackPosition) -> String {
    format!("VLC says it is {} long.", clock(position.length()))
}

fn clock(time: Duration) -> String {
    let secs = time.as_secs();

    format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

// Takes the error by value so it fits `map_err`.
#[allow(clippy::needless_pass_by_value)]
fn in_words(error: PlayerError) -> String {
    error.to_string()
}
