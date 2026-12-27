//! Joins files with different names that the catalog says are the same title.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

use crate::{
    Episode, Knowledge, Library, MatchState, Movie, Progress, Season, Series, TitleKey, TitleKind,
    VideoKey,
};

/// Which titles are shown as another one, because they are the same. It also knows names
/// that no file has any more, but that something was watched under.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SameTitles(HashMap<TitleKey, TitleKey>);

impl SameTitles {
    /// The title that this one is shown as. Most are shown as themselves.
    #[must_use]
    pub fn shown_as<'a>(&'a self, key: &'a TitleKey) -> &'a TitleKey {
        self.0.get(key).unwrap_or(key)
    }

    /// The video as it is shown, for one that is saved under the name of its file.
    #[must_use]
    pub fn shown_video(&self, video: &VideoKey) -> VideoKey {
        VideoKey {
            title: self.shown_as(&video.title).clone(),
            episode: video.episode,
        }
    }
}

/// Makes one movie of all files of a movie, and one series of all folders of a series,
/// whatever their names are. It needs a match that is sure, or that the viewer picked.
///
/// `progress` is as it was saved. What was watched under a name that is gone belongs to
/// the title that is there now, if that is surely the same.
#[must_use]
pub fn join_same_titles(
    library: Library,
    knowledge: &Knowledge,
    progress: &Progress,
) -> (Library, SameTitles) {
    let mut same = SameTitles::default();
    let library = Library {
        movies: join(library.movies, knowledge, &mut same, add_movie),
        series: join(library.series, knowledge, &mut same, add_series),
        unclear: library.unclear,
    };
    add_gone_names(&library, knowledge, progress, &mut same);
    (library, same)
}

/// Adds each title to the first one that is the same, which gives its name to both.
fn join<T>(
    titles: Vec<T>,
    knowledge: &Knowledge,
    same: &mut SameTitles,
    add: impl Fn(&mut T, T),
) -> Vec<T>
where
    for<'a> TitleKey: From<&'a T>,
{
    let mut shown: Vec<(usize, T)> = Vec::new();
    let mut places = HashMap::new();

    // A title that the rules matched gives its name before one that the viewer picked.
    // If the match is wrong, it is more likely that one, and it can be corrected then.
    let (picked, others): (Vec<_>, Vec<_>) = titles
        .into_iter()
        .map(|title| (TitleKey::from(&title), title))
        .enumerate()
        .partition(|(_, (key, _))| state(knowledge, key) == Some(MatchState::Picked));

    for (position, (key, title)) in others.into_iter().chain(picked) {
        let Some(id) = matched(knowledge, &key) else {
            shown.push((position, title));
            continue;
        };
        match places.entry(id) {
            Entry::Vacant(place) => {
                place.insert(shown.len());
                shown.push((position, title));
            }
            Entry::Occupied(place) => {
                let (_, first) = &mut shown[*place.get()];
                same.0.insert(key, TitleKey::from(&*first));
                add(first, title);
            }
        }
    }

    shown.sort_by_key(|(position, _)| *position);
    shown.into_iter().map(|(_, title)| title).collect()
}

fn state(knowledge: &Knowledge, key: &TitleKey) -> Option<MatchState> {
    knowledge.titles.get(key).map(|known| known.state)
}

fn matched(knowledge: &Knowledge, key: &TitleKey) -> Option<u32> {
    let known = knowledge.titles.get(key)?;
    let is_matched = matches!(known.state, MatchState::Sure | MatchState::Picked);

    known
        .about
        .as_ref()
        .filter(|_| is_matched)
        .map(|about| about.id)
}

fn add_movie(movie: &mut Movie, other: Movie) {
    movie.versions.extend(other.versions);
    movie.collection = movie.collection.take().or(other.collection);
}

fn add_series(series: &mut Series, other: Series) {
    let mut seasons: BTreeMap<u16, Season> = BTreeMap::new();
    for season in series.seasons.drain(..).chain(other.seasons) {
        match seasons.get_mut(&season.number) {
            Some(known) => add_season(known, season),
            None => {
                seasons.insert(season.number, season);
            }
        }
    }
    series.seasons = seasons.into_values().collect();
}

fn add_season(season: &mut Season, other: Season) {
    let mut episodes: BTreeMap<(u16, u16), Episode> = BTreeMap::new();
    for episode in season.episodes.drain(..).chain(other.episodes) {
        match episodes.get_mut(&(episode.first, episode.last)) {
            Some(known) => known.versions.extend(episode.versions),
            None => {
                episodes.insert((episode.first, episode.last), episode);
            }
        }
    }
    season.episodes = episodes.into_values().collect();

    season.zips.extend(other.zips);
    if !season.episodes.is_empty() {
        // The zip of a season that is there as videos is only a copy.
        season.zips.clear();
    }
}

fn add_gone_names(
    library: &Library,
    knowledge: &Knowledge,
    progress: &Progress,
    same: &mut SameTitles,
) {
    let there: Vec<_> = library
        .movies
        .iter()
        .map(TitleKey::from)
        .chain(library.series.iter().map(TitleKey::from))
        .chain(same.0.keys().cloned())
        .collect();
    let mut names = Names::default();
    for key in &there {
        names.add(key);
    }
    let mut gone: Vec<_> = progress.videos.keys().map(|video| &video.title).collect();
    gone.dedup();
    gone.retain(|key| !names.has(key));
    for key in &gone {
        names.add(key);
    }

    let by_id: HashMap<_, _> = there
        .iter()
        .filter_map(|key| Some(((key.kind, matched(knowledge, key)?), key)))
        .collect();
    let found: Vec<_> = gone
        .into_iter()
        .filter_map(|key| {
            let id = matched(knowledge, key);
            let of_that_id = id.and_then(|id| by_id.get(&(key.kind, id)).copied());
            let now = of_that_id.or_else(|| {
                names.other_way_to_write(key, &there).filter(|now| {
                    // The catalog may know better than the name.
                    id.is_none() || matched(knowledge, now).is_none()
                })
            })?;
            Some((key.clone(), same.shown_as(now).clone()))
        })
        .collect();
    same.0.extend(found);
}

/// The years that go with each name.
///
/// A name has its year from any of its files, so it can get one or lose it when a file
/// comes or goes. With only one year, the name with it and the name without it are the
/// same title. With two there is a remake, and then either one would be a guess.
#[derive(Default)]
struct Names<'a>(HashMap<(TitleKind, &'a str), Vec<Option<u16>>>);

impl<'a> Names<'a> {
    fn add(&mut self, key: &'a TitleKey) {
        let years = self.0.entry((key.kind, &key.name)).or_default();
        years.push(key.year);
    }

    fn has(&self, key: &TitleKey) -> bool {
        self.years(key).contains(&key.year)
    }

    fn years<'s>(&'s self, key: &'s TitleKey) -> &'s [Option<u16>] {
        self.0
            .get(&(key.kind, key.name.as_str()))
            .map_or(&[], Vec::as_slice)
    }

    fn other_way_to_write<'t>(
        &self,
        key: &TitleKey,
        there: &'t [TitleKey],
    ) -> Option<&'t TitleKey> {
        let years = self.years(key);
        let mut known = years.iter().flatten();
        let year = known.next()?;
        if known.any(|other| other != year) {
            return None;
        }
        there
            .iter()
            .find(|there| there.kind == key.kind && there.name == key.name)
    }
}
