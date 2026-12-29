//! Playing videos, and what the viewer watched of them.

use std::path::Path;
use std::time::{Duration, Instant};

use forgaya_actions::{
    PlayNews, ProgressStore, Rhythm, Stopping, WantedVideo, find_video, play_video, put_away,
    set_watched,
};
use forgaya_core::{EpisodePlace, TitleKey, VideoKey, episode_after, join_same_titles};
use forgaya_store::SqliteStore;

use super::{AppLibrary, known_library, now};
use crate::messages::{KeyMessage, PlayEventMessage, PlayRequestMessage, Problem, VideoKeyMessage};

/// How often to ask the player where it is. A video of a minute is still noticed to be
/// at its end this way.
const LOOK_EVERY: Duration = Duration::from_millis(500);

impl AppLibrary {
    /// Opens a video, and answers when the player has started. `tell` gets what happens
    /// from then on, until the player is closed. A video that was open before is saved
    /// and closed first, unless this one can not be played at all.
    pub fn play(
        &self,
        request: &PlayRequestMessage,
        tell: impl Fn(PlayEventMessage) + Send + 'static,
    ) -> Result<(), Problem> {
        let store = self.store()?;
        let (folders, library, knowledge) = known_library(&store)?.ok_or(Problem::NoFolders)?;
        let progress = store.progress()?;
        let (_, same) = join_same_titles(library.clone(), &knowledge, &progress);
        let wanted = WantedVideo::from(request);
        let shown = same.shown_video(&wanted.video);
        let watch = progress.joined(&same).about(&shown);
        let video = find_video(&library, &same, &folders, &wanted, &watch, &Path::is_file)?;
        let player = (self.parts.find_player)().ok_or(Problem::VlcMissing)?;

        let saved_in = self.saved_in();
        let from_start = request.from_start;
        self.now_playing.play(move |stopping, opened| {
            let mut store = SqliteStore::open(&saved_in)?;
            // The video that was open before can be this one, so its minute counts.
            let watch = store.progress()?.joined(&same).about(&shown);
            let start_at = watch
                .position
                .filter(|_| !from_start)
                .map_or(Duration::ZERO, |position| position.elapsed());

            let mut has_opened = false;
            let end = play_video(
                &*player,
                &mut store,
                &video,
                start_at,
                &RealTime {
                    stopping,
                    start: Instant::now(),
                },
                &mut |news| match news {
                    PlayNews::Opened => {
                        has_opened = true;
                        opened();
                    }
                    PlayNews::At(position) => tell(PlayEventMessage::At {
                        position: position.into(),
                    }),
                    PlayNews::NoLength => tell(PlayEventMessage::NoLength),
                },
            );

            match end {
                Ok(is_finished) => tell(PlayEventMessage::Closed {
                    is_finished,
                    next: next_after(&store, &video.name)
                        .filter(|_| is_finished)
                        .map(Into::into),
                }),
                Err(error) if has_opened => tell(PlayEventMessage::Failed {
                    problem: error.into(),
                }),
                Err(error) => return Err(error.into()),
            }
            Ok(())
        })
    }

    pub fn set_watched(&self, videos: &[VideoKeyMessage], watched: bool) -> Result<(), Problem> {
        let mut store = self.store()?;
        let (_, library, knowledge) = known_library(&store)?.ok_or(Problem::NoFolders)?;
        let (_, same) = join_same_titles(library.clone(), &knowledge, &store.progress()?);
        let videos: Vec<_> = videos.iter().map(VideoKey::from).collect();

        Ok(set_watched(
            &mut store,
            &library,
            &same,
            &videos,
            watched,
            now(),
        )?)
    }

    pub fn put_away(&self, title: &KeyMessage) -> Result<(), Problem> {
        let mut store = self.store()?;
        let (_, library, knowledge) = known_library(&store)?.ok_or(Problem::NoFolders)?;
        let (_, same) = join_same_titles(library, &knowledge, &store.progress()?);

        Ok(put_away(&mut store, &same, &title.into(), now())?)
    }

    /// Whether a video plays, or its last minute is still being saved.
    pub fn is_playing(&self) -> bool {
        self.now_playing.is_playing()
    }

    /// Calls `leave` when the video that plays now has ended and is saved. The answer
    /// is `false` when nothing plays.
    pub fn leave_after_video(&self, leave: impl FnOnce() + Send + 'static) -> bool {
        self.now_playing.leave_after(leave)
    }

    /// Takes that back. The answer is `false` when it is too late.
    pub fn stay(&self) -> bool {
        self.now_playing.stay()
    }
}

/// The episode after one that was finished, by the name that it is saved under. The
/// library can be another one than when it began. Not knowing it is no reason to say that
/// something is wrong.
fn next_after(store: &SqliteStore, video: &VideoKey) -> Option<EpisodePlace> {
    let place = video.episode?;
    let (_, library, knowledge) = known_library(store).ok()??;
    let (library, same) = join_same_titles(library, &knowledge, &store.progress().ok()?);
    let shown = same.shown_as(&video.title);

    let series = library
        .series
        .iter()
        .find(|series| TitleKey::from(*series) == *shown)?;
    episode_after(series, place)
}

struct RealTime<'a> {
    stopping: &'a Stopping,
    start: Instant,
}

impl Rhythm for RealTime<'_> {
    fn wait(&self) -> bool {
        self.stopping.wait(LOOK_EVERY)
    }

    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    fn now(&self) -> i64 {
        now()
    }
}
