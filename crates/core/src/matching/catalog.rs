use std::collections::HashMap;

use super::TitleKey;

/// What a catalog, such as TMDB, says about one title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogTitle {
    pub id: u32,
    pub title: String,
    pub year: Option<u16>,
    /// The name of its poster in the catalog.
    pub poster: Option<String>,
    /// The set a movie belongs to.
    pub collection: Option<u32>,
}

/// A set of movies, as the catalog knows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Collection {
    pub id: u32,
    pub name: String,
    pub poster: Option<String>,
    pub parts: Vec<CollectionPart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollectionPart {
    pub id: u32,
    pub title: String,
    /// A date such as `2011-07-12`. A part without one is only planned.
    pub released: Option<String>,
    pub poster: Option<String>,
}

/// How far the match of a title has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MatchState {
    /// The catalog was not asked yet.
    #[default]
    Waiting,
    /// The rules found exactly one title that fits.
    Sure,
    /// The viewer chose it. The rules never change this.
    Picked,
    /// Several titles could be it, so the viewer has to say.
    Unsure,
    NotFound,
    /// The viewer wants the name of the file to stay.
    Kept,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnownTitle {
    pub state: MatchState,
    pub about: Option<CatalogTitle>,
}

/// Everything the catalog has said so far.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Knowledge {
    pub titles: HashMap<TitleKey, KnownTitle>,
    pub collections: HashMap<u32, Collection>,
}

impl Knowledge {
    /// A title that was never asked about is waiting.
    #[must_use]
    pub fn about(&self, key: &TitleKey) -> KnownTitle {
        self.titles.get(key).cloned().unwrap_or_default()
    }
}

impl KnownTitle {
    /// Nothing about it can still change by itself or by an answer of the viewer.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.about.is_some() || self.state == MatchState::Kept
    }
}

impl CollectionPart {
    pub(crate) fn is_out(&self, today: &str) -> bool {
        self.released
            .as_deref()
            .is_some_and(|date| !date.is_empty() && date <= today)
    }
}
