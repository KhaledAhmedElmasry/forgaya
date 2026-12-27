use std::collections::HashMap;

use forgaya_core::{
    Candidate, CatalogTitle, Collection, Knowledge, KnownTitle, MatchState, TitleKey, TitleKind,
};
use thiserror::Error;

use crate::StoreError;

/// One answer of a search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchHit {
    pub candidate: Candidate,
    pub poster: Option<String>,
}

/// One title in full, with the names and seasons that a search leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleDetails {
    pub about: CatalogTitle,
    pub candidate: Candidate,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CatalogError {
    #[error("the key was not accepted")]
    KeyRefused,
    /// There is no internet, or the catalog is down.
    #[error("the catalog can not be reached")]
    Unreachable,
    #[error("the catalog no longer has it")]
    Gone,
    /// The answer is no longer wanted, so nothing was asked.
    #[error("the search was stopped")]
    Stopped,
    /// It answered with something that Forgaya does not understand.
    #[error("the catalog gave a strange answer: {0}")]
    Strange(String),
}

/// A catalog of movies and series, such as TMDB.
pub trait TitleCatalog: Sync {
    /// Finds titles by name, the best first. A year leaves out all others.
    fn search(
        &self,
        kind: TitleKind,
        title: &str,
        year: Option<u16>,
    ) -> Result<Vec<SearchHit>, CatalogError>;

    fn title(&self, kind: TitleKind, id: u32) -> Result<TitleDetails, CatalogError>;

    fn collection(&self, id: u32) -> Result<Collection, CatalogError>;

    /// The picture behind the name of a poster.
    fn poster(&self, name: &str) -> Result<Vec<u8>, CatalogError>;
}

#[derive(Debug, Error)]
#[error("a poster can not be saved: {0}")]
pub struct PosterError(#[source] pub std::io::Error);

/// Keeps posters on the disk, so they show without the internet.
pub trait PosterFolder: Sync {
    fn has(&self, name: &str) -> bool;

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError>;
}

/// Something from the catalog, and when it was read. Times are in seconds since
/// 1970.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dated<T> {
    pub value: T,
    pub read_at: i64,
}

/// Which title of the catalog a title of the viewer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedMatch {
    pub state: MatchState,
    pub id: Option<u32>,
    pub decided_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedCatalog {
    pub matches: HashMap<TitleKey, SavedMatch>,
    pub titles: HashMap<(TitleKind, u32), Dated<CatalogTitle>>,
    pub collections: HashMap<u32, Dated<Collection>>,
}

impl SavedCatalog {
    #[must_use]
    pub fn knowledge(&self) -> Knowledge {
        let titles = self.matches.iter().map(|(key, saved)| {
            let about = saved
                .id
                .and_then(|id| self.titles.get(&(key.kind, id)))
                .map(|title| title.value.clone());
            let known = KnownTitle {
                state: saved.state,
                about,
            };
            (key.clone(), known)
        });
        let collections = self
            .collections
            .iter()
            .map(|(id, collection)| (*id, collection.value.clone()));

        Knowledge {
            titles: titles.collect(),
            collections: collections.collect(),
            episodes: HashMap::new(),
        }
    }
}

/// Remembers the matches, and what the catalog said about them.
pub trait MatchStore: Send {
    fn catalog(&self) -> Result<SavedCatalog, StoreError>;

    /// What the viewer picked or kept gives way only to another choice of theirs,
    /// even when that was made while the rules were still looking.
    fn save_match(&mut self, key: &TitleKey, saved: SavedMatch) -> Result<(), StoreError>;

    fn save_title(
        &mut self,
        kind: TitleKind,
        title: &Dated<CatalogTitle>,
    ) -> Result<(), StoreError>;

    fn save_collection(&mut self, collection: &Dated<Collection>) -> Result<(), StoreError>;

    /// Forgets what the catalog said before this time, and keeps the matches.
    fn forget_catalog_before(&mut self, time: i64) -> Result<(), StoreError>;

    /// Forgets all that came from the catalog, and what the rules made of it. The
    /// titles that the viewer picked, and the names they kept, stay.
    fn forget_all_but_choices(&mut self) -> Result<(), StoreError>;
}

#[derive(Debug, Error)]
#[error("the password store of the system can not be used: {0}")]
pub struct VaultError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

/// Keeps the key of the viewer where only their own account can read it.
pub trait KeyVault: Send + Sync {
    fn key(&self) -> Result<Option<String>, VaultError>;

    fn save_key(&self, key: &str) -> Result<(), VaultError>;

    /// It is fine if there is none.
    fn forget_key(&self) -> Result<(), VaultError>;
}
