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
        let year = self.year();
        let poster = self.poster_path.clone();
        let collection = self.belongs_to_collection.as_ref().map(|set| set.id);
        let candidate = self.into_candidate()?;

        Some(TitleDetails {
            about: CatalogTitle {
                id: candidate.id,
                title: candidate.title.clone(),
                year,
                poster,
                collection,
                ..CatalogTitle::default()
            },
            candidate,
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
            title: self.title.or(self.name)?,
            released: self.release_date.filter(|date| !date.is_empty()),
            poster: self.poster_path,
        })
    }

    /// `1999-10-15` came out in 1999. TMDB writes an unknown date as nothing.
    fn year(&self) -> Option<u16> {
        let date = self
            .release_date
            .as_ref()
            .or(self.first_air_date.as_ref())?;
        date.get(..4)?.parse().ok()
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
                .filter_map(TitleAnswer::into_part)
                .collect(),
        }
    }
}
