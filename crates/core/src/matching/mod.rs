//! Finds which title of a catalog, such as TMDB, a title of the viewer is.
//!
//! It never guesses: when two answers are possible, the viewer is asked.

mod catalog;
mod decide;
mod same_title;

pub(crate) use same_title::{TitleWords, is_same_title};

use crate::names::key;
use crate::{EpisodePlace, Movie, Season, Series};

pub use catalog::{
    CatalogEpisode, CatalogTitle, Collection, CollectionPart, GuideEpisode, Knowledge, KnownTitle,
    MatchState, is_poster_name,
};
pub use decide::{Verdict, decide};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TitleKind {
    Movie,
    Series,
}

/// Tells the titles of the viewer apart. It is made from their names, so it
/// stays the same when a file moves to another folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TitleKey {
    pub kind: TitleKind,
    pub name: String,
    pub year: Option<u16>,
}

impl TitleKey {
    #[must_use]
    pub fn new(kind: TitleKind, title: &str, year: Option<u16>) -> Self {
        Self {
            kind,
            name: key(title),
            year,
        }
    }
}

impl From<&Movie> for TitleKey {
    fn from(movie: &Movie) -> Self {
        Self::new(TitleKind::Movie, &movie.title, movie.year)
    }
}

impl From<&Series> for TitleKey {
    fn from(series: &Series) -> Self {
        Self::new(TitleKind::Series, &series.title, series.year)
    }
}

/// What is known about a title before the catalog is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedTitle {
    pub key: TitleKey,
    /// As read from the name, for people and for searching.
    pub title: String,
    /// The number of the last season there is, for a series.
    pub last_season: Option<u16>,
    /// The episodes that the viewer has.
    pub episodes: Vec<EpisodePlace>,
}

impl From<&Movie> for WantedTitle {
    fn from(movie: &Movie) -> Self {
        Self {
            key: movie.into(),
            title: movie.title.clone(),
            last_season: None,
            episodes: Vec::new(),
        }
    }
}

impl From<&Series> for WantedTitle {
    fn from(series: &Series) -> Self {
        Self {
            key: series.into(),
            title: series.title.clone(),
            last_season: series.seasons.iter().map(|season| season.number).max(),
            episodes: series.seasons.iter().flat_map(places_of).collect(),
        }
    }
}

fn places_of(season: &Season) -> impl Iterator<Item = EpisodePlace> {
    season.episodes.iter().map(|episode| EpisodePlace {
        season: season.number,
        episode: episode.first,
    })
}

/// A title that the catalog gave for a search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Candidate {
    pub id: u32,
    pub title: String,
    pub original_title: String,
    /// Names it has in other countries. A search does not give them.
    pub other_titles: Vec<String>,
    pub year: Option<u16>,
    /// How many people rated it, which tells a known title from an unknown one.
    pub votes: u32,
    /// The number of its last season, if it is a series and that was asked for.
    pub last_season: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Episode;

    #[test]
    fn a_series_wants_the_episodes_that_are_there() {
        let episode = |first, last| Episode {
            first,
            last,
            versions: Vec::new(),
        };
        let season = |number, episodes| Season {
            number,
            episodes,
            zips: Vec::new(),
        };
        let series = Series {
            title: "Harbor Patrol".to_owned(),
            year: None,
            seasons: vec![
                season(0, vec![episode(3, 3)]),
                season(2, vec![episode(1, 2), episode(3, 3)]),
                // It is there only as a zip.
                season(4, Vec::new()),
            ],
        };

        let wanted = WantedTitle::from(&series);

        let places: Vec<_> = wanted
            .episodes
            .iter()
            .map(|place| (place.season, place.episode))
            .collect();
        assert_eq!(places, [(0, 3), (2, 1), (2, 3)]);
        assert_eq!(wanted.last_season, Some(4));
    }
}
