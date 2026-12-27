//! What the viewer has watched, and where they stopped.

use std::collections::HashMap;

use crate::{PlaybackPosition, SameTitles, Series, TitleKey};

/// An episode, by its season and by the first number that its file has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EpisodePlace {
    pub season: u16,
    pub episode: u16,
}

/// One thing to watch: a movie, or an episode of a series. It is made from names, so
/// what was watched stays known when a file moves, or goes and comes back.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VideoKey {
    pub title: TitleKey,
    /// It is `None` for a movie.
    pub episode: Option<EpisodePlace>,
}

/// How far the viewer is with one video.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Watch {
    /// It was finished once, or marked by hand. Watching it again changes nothing.
    pub watched: bool,
    /// Where to go on. It is `None` before the start and after the end.
    pub position: Option<PlaybackPosition>,
    /// The copy that was played last, as the path of its file.
    pub version: Option<String>,
    /// Seconds since 1970. It is 0 for what was never touched.
    pub changed_at: i64,
}

/// Everything that is known about what the viewer watched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Progress {
    pub videos: HashMap<VideoKey, Watch>,
}

impl Watch {
    /// The viewer got to this place in this copy. `now` is in seconds since 1970.
    #[must_use]
    pub fn reached(self, position: PlaybackPosition, version: &str, now: i64) -> Self {
        let is_finished = position.counts_as_watched();
        let is_started = !position.elapsed().is_zero();

        Self {
            watched: self.watched || is_finished,
            position: (is_started && !is_finished).then_some(position),
            version: Some(version.to_owned()),
            changed_at: now,
        }
    }

    /// The viewer says by hand that it is watched, or that it is not. A watched video
    /// has no place to go on from, and one that is not keeps the place that it has.
    #[must_use]
    pub fn marked(self, watched: bool, now: i64) -> Self {
        if self.watched == watched {
            return self;
        }

        Self {
            watched,
            position: self.position.filter(|_| !watched),
            changed_at: now,
            ..self
        }
    }

    /// What is known when both are about the same video, under two names.
    fn and(self, other: Self) -> Self {
        let watched = self.watched || other.watched;
        let newest = if self.changed_at >= other.changed_at {
            self
        } else {
            other
        };

        Self { watched, ..newest }
    }

    fn is_unfinished(&self) -> bool {
        self.position.is_some()
    }

    fn is_touched(&self) -> bool {
        self.watched || self.is_unfinished()
    }
}

impl Progress {
    #[must_use]
    pub fn about(&self, video: &VideoKey) -> Watch {
        self.videos.get(video).cloned().unwrap_or_default()
    }

    /// Puts what is known about files with different names together, when they are
    /// shown as one title.
    #[must_use]
    pub fn joined(mut self, same: &SameTitles) -> Self {
        let others: Vec<_> = self
            .videos
            .extract_if(|video, _| same.shown_as(&video.title) != &video.title)
            .collect();
        for (video, watch) in others {
            let shown = VideoKey {
                title: same.shown_as(&video.title).clone(),
                ..video
            };
            let known = self.videos.remove(&shown).unwrap_or_default();
            self.videos.insert(shown, known.and(watch));
        }
        self
    }
}

/// The episode that Continue plays. It is `None` when nothing is left to watch.
///
/// It is the episode that was played last, or the one after it when that is finished,
/// even if earlier ones were skipped. Those come when nothing is left after it.
/// Specials come only while the viewer is in them.
#[must_use]
pub fn next_episode(series: &Series, progress: &Progress) -> Option<EpisodePlace> {
    let mut key = VideoKey {
        title: series.into(),
        episode: None,
    };
    let (specials, episodes): (Vec<_>, Vec<_>) = files(series)
        .map(|file| {
            key.episode = Some(file.place);
            (file, progress.videos.get(&key))
        })
        .partition(|(file, _)| file.is_special());

    if episodes.is_empty() {
        return go_on(&specials);
    }
    let played_special = last_played(&specials);
    if played_special.map(when) > last_played(&episodes).map(when) {
        // After the last special, the seasons go on where they were left.
        if let Some(next) = played_special.and_then(|played| go_on_from(played, &specials)) {
            return Some(next);
        }
    }
    go_on(&episodes)
}

/// The episode that follows another one, whether it is watched or not. A special
/// follows only a special.
#[must_use]
pub fn episode_after(series: &Series, place: EpisodePlace) -> Option<EpisodePlace> {
    let current = files(series)
        .find(|file| file.place == place)
        .unwrap_or(EpisodeFile {
            place,
            last: place.episode,
        });

    files(series)
        .filter(|file| file.is_special() == current.is_special())
        .find(|file| file.is_after(&current))
        .map(|file| file.place)
}

/// A file of a series. It counts as one episode, even if it holds several.
#[derive(Debug, Clone, Copy)]
struct EpisodeFile {
    place: EpisodePlace,
    last: u16,
}

impl EpisodeFile {
    fn is_special(&self) -> bool {
        self.place.season == 0
    }

    fn is_after(&self, other: &Self) -> bool {
        (self.place.season, self.place.episode) > (other.place.season, other.last)
    }
}

/// The files of a series in the order in which they are watched.
fn files(series: &Series) -> impl Iterator<Item = EpisodeFile> {
    series.seasons.iter().flat_map(|season| {
        season.episodes.iter().map(|episode| EpisodeFile {
            place: EpisodePlace {
                season: season.number,
                episode: episode.first,
            },
            last: episode.last,
        })
    })
}

/// A file, and what is known about it.
type Known<'a> = (EpisodeFile, Option<&'a Watch>);

/// When it was played. Several can be marked at once, and then the last one counts.
fn when((file, watch): &Known) -> (i64, EpisodePlace) {
    (watch.map_or(0, |watch| watch.changed_at), file.place)
}

fn last_played<'k, 'a>(files: &'k [Known<'a>]) -> Option<&'k Known<'a>> {
    files
        .iter()
        .filter(|(_, watch)| watch.is_some_and(Watch::is_touched))
        .max_by_key(|known| when(known))
}

/// Goes on where the viewer was, or else with the first file that is not watched.
fn go_on(files: &[Known]) -> Option<EpisodePlace> {
    last_played(files)
        .and_then(|played| go_on_from(played, files))
        .or_else(|| first_unwatched(files.iter()))
}

fn go_on_from((played, watch): &Known, files: &[Known]) -> Option<EpisodePlace> {
    if watch.is_some_and(Watch::is_unfinished) {
        return Some(played.place);
    }

    first_unwatched(files.iter().filter(|(file, _)| file.is_after(played)))
}

fn first_unwatched<'k, 'a: 'k>(
    mut files: impl Iterator<Item = &'k Known<'a>>,
) -> Option<EpisodePlace> {
    files
        .find(|(_, watch)| !watch.is_some_and(|watch| watch.watched))
        .map(|(file, _)| file.place)
}
