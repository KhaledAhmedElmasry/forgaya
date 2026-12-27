//! Joins files with different names that the catalog says are the same title.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

use crate::{Episode, Knowledge, Library, MatchState, Movie, Season, Series, TitleKey};

/// Which titles are shown as another one, because they are the same.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SameTitles(HashMap<TitleKey, TitleKey>);

impl SameTitles {
    /// The title that this one is shown as. Most are shown as themselves.
    #[must_use]
    pub fn shown_as<'a>(&'a self, key: &'a TitleKey) -> &'a TitleKey {
        self.0.get(key).unwrap_or(key)
    }
}

/// Makes one movie of all files of a movie, and one series of all folders of a series,
/// whatever their names are. It needs a match that is sure, or that the viewer picked.
#[must_use]
pub fn join_same_titles(library: Library, knowledge: &Knowledge) -> (Library, SameTitles) {
    let mut same = SameTitles::default();
    let library = Library {
        movies: join(library.movies, knowledge, &mut same, add_movie),
        series: join(library.series, knowledge, &mut same, add_series),
        unclear: library.unclear,
    };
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
