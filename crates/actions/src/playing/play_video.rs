use std::cell::RefCell;
use std::time::Duration;

use forgaya_core::PlaybackPosition;
use thiserror::Error;

use super::{ProgressStore, VideoToPlay};
use crate::{
    PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession, StoreError, follow_playback,
};

/// A crash of Forgaya loses no more than this.
pub const SAVE_EVERY: Duration = Duration::from_secs(5);

/// A video that stands still is told again after this long, so the viewer's window knows
/// that it is still open.
const TELL_EVERY: Duration = Duration::from_secs(30);

/// What the viewer gets to know while a video plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayNews {
    /// The player has started.
    Opened,
    At(PlaybackPosition),
    /// The player can not say how long the video is, so nothing is saved.
    NoLength,
}

#[derive(Debug, Error)]
pub enum PlayError {
    #[error(transparent)]
    Player(#[from] PlayerError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// The clock while a video plays.
pub trait Rhythm {
    /// Waits until it is time for the next look at the player. The answer is `false`
    /// when the video has to make place for another one.
    fn wait(&self) -> bool;

    /// How long it has been since some moment before the video.
    fn elapsed(&self) -> Duration;

    /// Seconds since 1970.
    fn now(&self) -> i64;
}

/// Plays a video from `start_at` until its player closes, and saves how far the viewer
/// is. The answer is whether they finished it.
///
/// When it has to stop earlier, it saves first and then closes the player.
pub fn play_video(
    player: &dyn Player,
    store: &mut dyn ProgressStore,
    video: &VideoToPlay,
    start_at: Duration,
    rhythm: &dyn Rhythm,
    tell: &mut dyn FnMut(PlayNews),
) -> Result<bool, PlayError> {
    let mut request = PlayRequest {
        video: video.file.clone(),
        start_at,
        subtitles: video.subtitles.clone(),
    };
    let opened_at = rhythm.elapsed();
    let mut session = player.open(&request)?;
    tell(PlayNews::Opened);

    let mut playing = Playing {
        store,
        video,
        rhythm,
        tell,
        is_stopped: false,
        saved: None,
        saved_at: opened_at,
        told: None,
        told_at: opened_at,
    };
    let mut last = playing.follow(&mut *session)?;

    let never_played = last.is_none() && !playing.is_stopped && session.closed_at_once();
    if never_played && !start_at.is_zero() && !is_saved_with(playing.store, video)? {
        // The minute was saved with a longer copy, so it is past the end of this one.
        request.start_at = Duration::ZERO;
        session = player.open(&request)?;
        last = playing.follow(&mut *session)?;
    }

    Ok(last.is_some_and(|position| position.counts_as_watched()))
}

/// Whether the minute comes from this very copy. Then it is not past its end, and a player
/// that closes at once was closed by the viewer.
fn is_saved_with(store: &dyn ProgressStore, video: &VideoToPlay) -> Result<bool, StoreError> {
    let watch = store.progress()?.about(&video.name);
    Ok(watch.version.as_ref() == Some(&video.version))
}

struct Playing<'a> {
    store: &'a mut dyn ProgressStore,
    video: &'a VideoToPlay,
    rhythm: &'a dyn Rhythm,
    tell: &'a mut dyn FnMut(PlayNews),
    is_stopped: bool,
    saved: Option<PlaybackPosition>,
    saved_at: Duration,
    told: Option<PlaybackPosition>,
    told_at: Duration,
}

impl Playing<'_> {
    /// Follows the player to its end, and gives the last position.
    fn follow(
        &mut self,
        session: &mut dyn PlayerSession,
    ) -> Result<Option<PlaybackPosition>, PlayError> {
        let rhythm = self.rhythm;
        let mut is_stopped = false;
        let playing = RefCell::new(&mut *self);
        let last = follow_playback(
            session,
            &mut || {
                playing.borrow_mut().stands_still();
                is_stopped = !rhythm.wait();
                !is_stopped
            },
            &mut |status| playing.borrow_mut().changed(status),
        )?;
        self.is_stopped = is_stopped;

        let saved = match last {
            Some(position) if self.saved != last => self.save(position),
            _ => Ok(()),
        };
        if is_stopped {
            session.close()?;
        }
        saved?;
        Ok(last)
    }

    fn changed(&mut self, status: PlaybackStatus) {
        match status {
            PlaybackStatus::At(position) => {
                self.tell_place(position);
                self.save_now_and_then(position);
            }
            PlaybackStatus::NoLength => (self.tell)(PlayNews::NoLength),
            PlaybackStatus::Loading | PlaybackStatus::Closed => {}
        }
    }

    fn tell_place(&mut self, position: PlaybackPosition) {
        (self.tell)(PlayNews::At(position));
        self.told = Some(position);
        self.told_at = self.rhythm.elapsed();
    }

    /// The player may be paused, and then nothing changes any more.
    fn stands_still(&mut self) {
        let Some(position) = self.told else { return };
        if self.rhythm.elapsed() >= self.told_at + TELL_EVERY {
            self.tell_place(position);
        }
        if self.saved != self.told {
            self.save_now_and_then(position);
        }
    }

    fn save_now_and_then(&mut self, position: PlaybackPosition) {
        if self.rhythm.elapsed() >= self.saved_at + SAVE_EVERY {
            // If it fails, the next one may not, and the last one is reported.
            let _ = self.save(position);
        }
    }

    fn save(&mut self, position: PlaybackPosition) -> Result<(), StoreError> {
        self.store.change_watches(
            std::slice::from_ref(&self.video.name),
            self.rhythm.now(),
            &|watch, now| watch.reached(position, &self.video.version, now),
        )?;
        self.saved = Some(position);
        self.saved_at = self.rhythm.elapsed();
        Ok(())
    }
}
