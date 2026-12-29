//! The answers of TMDB, as its documentation describes them. Anything can be
//! missing, because people fill TMDB in by hand.

use std::collections::BTreeMap;

use forgaya_actions::{SearchHit, SeriesDetails, TitleDetails};
use forgaya_core::{
    Candidate, CatalogEpisode, CatalogTitle, Collection, CollectionPart, GuideEpisode,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub(crate) struct SearchAnswer {
    results: Vec<TitleAnswer>,
}

/// A movie or a series. A series has a `name` where a movie has a `title`.
#[derive(Debug, Deserialize)]
pub(crate) struct TitleAnswer {
    id: u32,
    title: Option<String>,
    name: Option<String>,
    original_title: Option<String>,
    original_name: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    poster_path: Option<String>,
    vote_count: Option<u32>,
    belongs_to_collection: Option<SetAnswer>,
    alternative_titles: Option<OtherTitlesAnswer>,
    seasons: Option<Vec<SeasonAnswer>>,
    overview: Option<String>,
    backdrop_path: Option<String>,
    runtime: Option<u32>,
    status: Option<String>,
    last_air_date: Option<String>,
}

/// A series with some of its seasons, each under a name such as `season/2`.
#[derive(Debug, Deserialize)]
pub(crate) struct SeriesAnswer {
    #[serde(flatten)]
    series: TitleAnswer,
    #[serde(flatten)]
    others: BTreeMap<String, Value>,
}

#[derive(Debug, Deserialize)]
struct EpisodeAnswer {
    episode_number: u16,
    name: Option<String>,
    overview: Option<String>,
    still_path: Option<String>,
    runtime: Option<u32>,
    air_date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SetAnswer {
    id: u32,
}

#[derive(Debug, Deserialize)]
struct OtherTitlesAnswer {
    /// Movies have `titles` here, and series have `results`.
    #[serde(alias = "results")]
    titles: Vec<OtherTitleAnswer>,
}

#[derive(Debug, Deserialize)]
struct OtherTitleAnswer {
    title: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SeasonAnswer {
    season_number: Option<u16>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CollectionAnswer {
    id: u32,
    name: String,
    poster_path: Option<String>,
    parts: Vec<TitleAnswer>,
}

impl SearchAnswer {
    pub(crate) fn into_hits(self) -> Vec<SearchHit> {
        self.results
            .into_iter()
            .filter_map(|title| {
                Some(SearchHit {
                    released: title.released(),
                    poster: title.poster_path.clone(),
                    candidate: title.into_candidate()?,
                })
            })
            .collect()
    }
}

impl TitleAnswer {
    /// It is `None` without a name, because then nobody can tell what it is.
    pub(crate) fn into_details(self) -> Option<TitleDetails> {
        let about = CatalogTitle {
            id: self.id,
            title: self.title.clone().or_else(|| self.name.clone())?,
            year: self.year(),
            poster: self.poster_path.clone(),
            collection: self.belongs_to_collection.as_ref().map(|set| set.id),
            overview: self.overview.clone().and_then(filled_in),
            backdrop: self.backdrop_path.clone(),
            minutes: self.runtime.and_then(minutes),
            last_year: self.last_year(),
        };

        Some(TitleDetails {
            about,
            candidate: self.into_candidate()?,
        })
    }

    fn into_candidate(self) -> Option<Candidate> {
        Some(Candidate {
            id: self.id,
            year: self.year(),
            title: self.title.or(self.name)?,
            original_title: self
                .original_title
                .or(self.original_name)
                .unwrap_or_default(),
            other_titles: self
                .alternative_titles
                .into_iter()
                .flat_map(|others| others.titles)
                .filter_map(|other| other.title)
                .collect(),
            votes: self.vote_count.unwrap_or(0),
            last_season: self
                .seasons
                .into_iter()
                .flatten()
                .filter_map(|season| season.season_number)
                .max(),
        })
    }

    fn into_part(self) -> Option<CollectionPart> {
        Some(CollectionPart {
            id: self.id,
            released: self.released(),
            title: self.title.or(self.name)?,
            poster: self.poster_path,
        })
    }

    /// `1999-10-15` came out in 1999.
    fn year(&self) -> Option<u16> {
        year_of(&self.released()?)
    }

    /// The day a movie came out, or the one of the first episode. TMDB writes an unknown
    /// date as nothing.
    fn released(&self) -> Option<String> {
        self.release_date
            .clone()
            .or_else(|| self.first_air_date.clone())
            .and_then(filled_in)
    }

    /// Every series has a last date, but most only of their newest episode.
    fn last_year(&self) -> Option<u16> {
        matches!(self.status.as_deref(), Some("Ended" | "Canceled"))
            .then(|| year_of(self.last_air_date.as_ref()?))?
    }
}

impl SeriesAnswer {
    pub(crate) fn into_details(self) -> Option<SeriesDetails> {
        let episodes = seasons_in(self.others)
            .flat_map(|(season, answer)| {
                episodes_of(answer)
                    .into_iter()
                    .map(move |episode| episode.into_catalog(season))
            })
            .collect();

        Some(SeriesDetails {
            about: self.series.into_details()?.about,
            episodes,
        })
    }

    /// The numbers of all seasons that there are, whether they are in this answer or not.
    pub(crate) fn seasons(&self) -> impl Iterator<Item = u16> {
        self.series
            .seasons
            .iter()
            .flatten()
            .filter_map(|season| season.season_number)
    }

    pub(crate) fn into_guide(self) -> impl Iterator<Item = GuideEpisode> {
        seasons_in(self.others).flat_map(|(season, answer)| {
            episodes_of(answer)
                .into_iter()
                .map(move |episode| episode.into_guide(season))
        })
    }
}

fn seasons_in(others: BTreeMap<String, Value>) -> impl Iterator<Item = (u16, Value)> {
    others
        .into_iter()
        .filter_map(|(name, season)| Some((name.strip_prefix("season/")?.parse().ok()?, season)))
}

impl EpisodeAnswer {
    fn into_catalog(self, season: u16) -> CatalogEpisode {
        CatalogEpisode {
            season,
            number: self.episode_number,
            title: self.name.and_then(filled_in),
            overview: self.overview.and_then(filled_in),
            still: self.still_path,
            minutes: self.runtime.and_then(minutes),
        }
    }

    fn into_guide(self, season: u16) -> GuideEpisode {
        GuideEpisode {
            season,
            number: self.episode_number,
            title: self.name.and_then(filled_in),
            released: self.air_date.and_then(filled_in),
        }
    }
}

/// A season that TMDB does not have holds no episodes, and an odd episode does not
/// hide the others.
fn episodes_of(mut answer: Value) -> Vec<EpisodeAnswer> {
    let Some(Value::Array(episodes)) = answer.get_mut("episodes").map(Value::take) else {
        return Vec::new();
    };
    episodes
        .into_iter()
        .filter_map(|episode| serde_json::from_value(episode).ok())
        .collect()
}

/// TMDB writes what nobody filled in as nothing, or as a length of 0.
fn filled_in(words: String) -> Option<String> {
    (!words.trim().is_empty()).then_some(words)
}

fn minutes(runtime: u32) -> Option<u16> {
    u16::try_from(runtime).ok().filter(|minutes| *minutes > 0)
}

fn year_of(date: &str) -> Option<u16> {
    date.get(..4)?.parse().ok()
}

impl From<CollectionAnswer> for Collection {
    fn from(answer: CollectionAnswer) -> Self {
        Self {
            id: answer.id,
            name: answer.name,
            poster: answer.poster_path,
            parts: answer
                .parts
                .into_iter()
                .filter_map(TitleAnswer::into_part)
                .collect(),
        }
    }
}
