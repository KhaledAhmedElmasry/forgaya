//! What the viewer has watched, and where they stopped.

use std::collections::{BTreeMap, HashSet};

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
    /// When it was played last. A mark by hand is no playing.
    pub played_at: Option<i64>,
    /// When the viewer said here that it is not watched, unless it was watched after that.
    /// Without this, a video that was only started looks the same.
    pub unmarked_at: Option<i64>,
}

/// Everything that is known about what the viewer watched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Progress {
    pub videos: BTreeMap<VideoKey, Watch>,
    /// When the viewer took a title out of Continue watching.
    pub put_away: BTreeMap<TitleKey, i64>,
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
            played_at: Some(now),
            unmarked_at: self.unmarked_at.filter(|_| !is_finished),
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
            unmarked_at: (!watched).then_some(now),
            ..self
        }
    }

    /// What is known when both are about the same video, under two names.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        let watched = self.watched || other.watched;
        let played_at = self.played_at.max(other.played_at);
        let unmarked_at = self.unmarked_at.max(other.unmarked_at);
        let newest = if self.changed_at >= other.changed_at {
            self
        } else {
            other
        };

        Self {
            watched,
            played_at,
            unmarked_at,
            ..newest
        }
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
            .extract_if(.., |video, _| same.shown_as(&video.title) != &video.title)
            .collect();
        for (video, watch) in others {
            let shown = same.shown_video(&video);
            let known = self.videos.remove(&shown).unwrap_or_default();
            self.videos.insert(shown, known.and(watch));
        }

        let mut put_away: BTreeMap<TitleKey, i64> = BTreeMap::new();
        for (title, at) in self.put_away {
            let shown = put_away.entry(same.shown_as(&title).clone()).or_default();
            *shown = at.max(*shown);
        }
        self.put_away = put_away;
        self
    }

    /// Whether the viewer took it out of Continue watching, and did not play it since.
    #[must_use]
    pub fn is_put_away(&self, title: &TitleKey) -> bool {
        self.put_away.get(title).is_some_and(|put_away| {
            let mut played = self.of(title).filter_map(|(_, watch)| watch.played_at);
            !played.any(|played| played > *put_away)
        })
    }

    /// What is known about a movie, or about the episodes of a series, also of those
    /// without a file.
    fn of(&self, title: &TitleKey) -> impl Iterator<Item = (Option<EpisodePlace>, &Watch)> {
        let first = VideoKey {
            title: title.clone(),
            episode: None,
        };
        self.videos
            .range(first..)
            .take_while(move |(video, _)| video.title == *title)
            .map(|(video, watch)| (video.episode, watch))
    }
}

/// The episode that Continue plays. It is `None` when nothing is left to watch.
///
/// It is the episode that was played last, or the one after it when that is finished,
/// even if earlier ones were skipped. Those come when nothing is left after it. A mark by
/// hand on a later episode moves the viewer on, and one on an earlier episode changes
/// nothing. Specials come only while the viewer plays them. An episode that was watched counts
/// also when its file is gone, because many viewers delete what they have seen.
#[must_use]
pub fn next_episode(series: &Series, progress: &Progress) -> Option<EpisodePlace> {
    let watches: BTreeMap<_, _> = progress
        .of(&series.into())
        .filter_map(|(episode, watch)| Some((episode?, watch)))
        .collect();
    let there: Vec<_> = files(series)
        .map(|file| Known {
            file,
            watch: watches.get(&file.place).copied(),
            is_there: true,
        })
        .collect();
    let places: HashSet<_> = there.iter().map(|known| known.file.place).collect();
    let gone = watches
        .iter()
        .filter(|(place, _)| !places.contains(place))
        .map(|(&place, &watch)| Known {
            file: EpisodeFile {
                place,
                last: place.episode,
            },
            watch: Some(watch),
            is_there: false,
        });
    let (specials, episodes): (Vec<_>, Vec<_>) = there
        .iter()
        .copied()
        .chain(gone)
        .partition(|known| known.file.is_special());

    if !episodes.iter().any(|known| known.is_there) {
        return go_on(&specials);
    }
    let played_special = last_played(&specials).and_then(Known::played);
    if played_special > where_they_are(&episodes).and_then(Known::moved) {
        // After the last special, the seasons go on where they were left.
        let special = where_they_are(&specials);
        if let Some(next) = special.and_then(|special| go_on_from(special, &specials)) {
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
        .find(|file| file.is_after(current))
        .map(|file| file.place)
}

/// A file of a series. It counts as one episode, even if it holds several.
#[derive(Debug, Clone, Copy)]
struct EpisodeFile {
    place: EpisodePlace,
    last: u16,
}

impl EpisodeFile {
    fn is_special(self) -> bool {
        self.place.season == 0
    }

    fn is_after(self, other: Self) -> bool {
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

/// An episode, and what is known about it.
#[derive(Clone, Copy)]
struct Known<'a> {
    file: EpisodeFile,
    watch: Option<&'a Watch>,
    is_there: bool,
}

impl Known<'_> {
    /// When it was played, and its place for those of the same moment.
    fn played(&self) -> Option<(i64, EpisodePlace)> {
        Some((self.watch?.played_at?, self.file.place))
    }

    /// When it was played or marked.
    fn moved(&self) -> Option<(i64, EpisodePlace)> {
        Some((self.watch?.changed_at, self.file.place))
    }

    fn is_touched(&self) -> bool {
        self.watch.is_some_and(Watch::is_touched)
    }

    fn is_unfinished(&self) -> bool {
        self.watch.is_some_and(Watch::is_unfinished)
    }

    fn is_watched(&self) -> bool {
        self.watch.is_some_and(|watch| watch.watched)
    }
}

fn last_played<'k, 'a>(files: &'k [Known<'a>]) -> Option<&'k Known<'a>> {
    files
        .iter()
        .filter(|known| known.is_touched() && known.played().is_some())
        .max_by_key(|known| known.played())
}

/// The episode that was played last, or a later one that was marked by hand after that.
fn where_they_are<'k, 'a>(files: &'k [Known<'a>]) -> Option<&'k Known<'a>> {
    let last = last_played(files);
    let since = last.and_then(Known::played);
    let marked = files
        .iter()
        .filter(|known| known.is_touched() && known.moved() > since)
        .filter(|known| last.is_none_or(|last| known.file.is_after(last.file)))
        .max_by_key(|known| known.file.place);
    marked.or(last)
}

/// Goes on where the viewer was, or else with the first file that is not watched.
fn go_on(files: &[Known]) -> Option<EpisodePlace> {
    where_they_are(files)
        .and_then(|known| go_on_from(known, files))
        .or_else(|| first_unwatched(files.iter()))
}

fn go_on_from(played: &Known, files: &[Known]) -> Option<EpisodePlace> {
    if played.is_unfinished() && played.is_there {
        return Some(played.file.place);
    }

    first_unwatched(
        files
            .iter()
            .filter(|known| known.file.is_after(played.file)),
    )
}

fn first_unwatched<'k, 'a: 'k>(
    mut files: impl Iterator<Item = &'k Known<'a>>,
) -> Option<EpisodePlace> {
    files
        .find(|known| known.is_there && !known.is_watched())
        .map(|known| known.file.place)
}
