//! The answers of TMDB, as its documentation describes them. Anything can be
//! missing, because people fill TMDB in by hand.

use forgaya_actions::{SearchHit, TitleDetails};
use forgaya_core::{Candidate, CatalogTitle, Collection, CollectionPart};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct SearchAnswer {
    results: Vec<TitleAnswer>,
}

/// A movie or a series. A series has a `name` where a movie has a `title`.
#[derive(Debug, Deserialize)]
pub(crate) struct TitleAnswer {
    id: u32,
    #[serde(alias = "name")]
    title: String,
    #[serde(alias = "original_name")]
    original_title: Option<String>,
    #[serde(alias = "first_air_date")]
    release_date: Option<String>,
    poster_path: Option<String>,
    vote_count: Option<u32>,
    belongs_to_collection: Option<SetAnswer>,
    alternative_titles: Option<OtherTitlesAnswer>,
    seasons: Option<Vec<SeasonAnswer>>,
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
    title: String,
}

#[derive(Debug, Deserialize)]
struct SeasonAnswer {
    season_number: u16,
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
            .map(|title| SearchHit {
                poster: title.poster_path.clone(),
                candidate: title.into_candidate(),
            })
            .collect()
    }
}

impl TitleAnswer {
    pub(crate) fn into_details(self) -> TitleDetails {
        TitleDetails {
            about: CatalogTitle {
                id: self.id,
                title: self.title.clone(),
                year: self.year(),
                poster: self.poster_path.clone(),
                collection: self.belongs_to_collection.as_ref().map(|set| set.id),
            },
            candidate: self.into_candidate(),
        }
    }

    fn into_candidate(self) -> Candidate {
        Candidate {
            id: self.id,
            year: self.year(),
            original_title: self.original_title.unwrap_or_default(),
            title: self.title,
            other_titles: self
                .alternative_titles
                .into_iter()
                .flat_map(|others| others.titles)
                .map(|other| other.title)
                .collect(),
            votes: self.vote_count.unwrap_or(0),
            last_season: self
                .seasons
                .and_then(|seasons| seasons.iter().map(|season| season.season_number).max()),
        }
    }

    /// `1999-10-15` came out in 1999. TMDB writes an unknown date as nothing.
    fn year(&self) -> Option<u16> {
        self.release_date.as_deref()?.get(..4)?.parse().ok()
    }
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
                .map(|part| CollectionPart {
                    id: part.id,
                    title: part.title,
                    released: part.release_date.filter(|date| !date.is_empty()),
                    poster: part.poster_path,
                })
                .collect(),
        }
    }
}
