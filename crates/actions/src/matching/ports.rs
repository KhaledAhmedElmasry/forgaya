use std::collections::{HashMap, HashSet};

use forgaya_core::{
    Candidate, CatalogEpisode, CatalogTitle, Collection, CollectionPart, EpisodePlace,
    GuideEpisode, Knowledge, KnownTitle, MatchState, TitleKey, TitleKind,
};
use thiserror::Error;

use crate::StoreError;

/// One answer of a search.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchHit {
    pub candidate: Candidate,
    /// A date such as `1999-10-15`.
    pub released: Option<String>,
    pub poster: Option<String>,
}

/// One title in full, with the names and seasons that a search leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleDetails {
    pub about: CatalogTitle,
    pub candidate: Candidate,
}

/// A series, with the episodes of the seasons that were asked for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SeriesDetails {
    pub about: CatalogTitle,
    pub episodes: Vec<CatalogEpisode>,
}

/// What a picture is for, which decides how large it has to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PictureKind {
    Poster,
    /// The wide picture of a movie or a series.
    Backdrop,
    /// The picture of an episode.
    Still,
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

    /// A series with all episodes of these seasons. A season that the catalog does
    /// not have is left out.
    fn series(&self, id: u32, seasons: &[u16]) -> Result<SeriesDetails, CatalogError>;

    /// All episodes of a series, also those that are not out yet.
    fn guide(&self, id: u32) -> Result<Vec<GuideEpisode>, CatalogError>;

    /// The picture behind a name.
    fn picture(&self, kind: PictureKind, name: &str) -> Result<Vec<u8>, CatalogError>;
}

#[derive(Debug, Error)]
#[error("a picture can not be saved: {0}")]
pub struct PosterError(#[source] pub std::io::Error);

/// Keeps posters, and all other pictures, on the disk, so they show without the
/// internet.
pub trait PosterFolder: Sync {
    /// When it was saved, in seconds since 1970, or `None` if it is not there.
    fn saved_at(&self, name: &str) -> Option<i64>;

    fn has(&self, name: &str) -> bool {
        self.saved_at(name).is_some()
    }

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

/// What the catalog has of one story world.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedUniverse {
    /// How many series it was asked about.
    pub asked: usize,
    /// Those that it has.
    pub series: Vec<CollectionPart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedCatalog {
    pub matches: HashMap<TitleKey, SavedMatch>,
    pub titles: HashMap<(TitleKind, u32), Dated<CatalogTitle>>,
    pub collections: HashMap<u32, Dated<Collection>>,
    /// The titles that an older Forgaya saved, which asked for less than this one.
    pub incomplete: HashSet<(TitleKind, u32)>,
    /// The episodes that the viewer has, by the number of their series. One that the
    /// catalog does not know is here with nothing but its place.
    pub episodes: HashMap<u32, Vec<Dated<CatalogEpisode>>>,
    /// All episodes of each series that was matched.
    pub guides: HashMap<u32, Dated<Vec<GuideEpisode>>>,
    /// The story worlds that the viewer has a series of, by their names.
    pub universes: HashMap<String, Dated<SavedUniverse>>,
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
        let episodes = self.episodes.iter().map(|(series, episodes)| {
            let episodes = episodes.iter().map(|episode| episode.value.clone());
            (*series, episodes.collect())
        });
        let guides = self
            .guides
            .iter()
            .map(|(series, guide)| (*series, guide.value.clone()));
        let universes = self
            .universes
            .iter()
            .map(|(name, universe)| (name.clone(), universe.value.series.clone()));

        Knowledge {
            titles: titles.collect(),
            collections: collections.collect(),
            episodes: episodes.collect(),
            guides: guides.collect(),
            universes: universes.collect(),
        }
    }
}

/// Remembers the matches, and what the catalog said about them.
pub trait MatchStore: Send {
    fn catalog(&self) -> Result<SavedCatalog, StoreError>;

    /// What happens in the episodes of one series, in their order. An episode without a
    /// description is left out.
    fn episode_overviews(
        &self,
        series: &TitleKey,
    ) -> Result<Vec<(EpisodePlace, String)>, StoreError>;

    /// What the viewer picked or kept gives way only to another choice of theirs,
    /// even when that was made while the rules were still looking. When their choice takes
    /// a title of an account away from this name, it is one of the
    /// [corrected](crate::AccountStore::corrected) titles.
    fn save_match(&mut self, key: &TitleKey, saved: SavedMatch) -> Result<(), StoreError>;

    fn save_title(
        &mut self,
        kind: TitleKind,
        title: &Dated<CatalogTitle>,
    ) -> Result<(), StoreError>;

    fn save_collection(&mut self, collection: &Dated<Collection>) -> Result<(), StoreError>;

    /// Saves what the catalog said about these episodes of a series. What is saved
    /// about its other episodes stays.
    fn save_episodes(
        &mut self,
        series: u32,
        episodes: &Dated<Vec<CatalogEpisode>>,
    ) -> Result<(), StoreError>;

    /// Saves all episodes of a series, in the place of what was saved before.
    fn save_guide(
        &mut self,
        series: u32,
        guide: &Dated<Vec<GuideEpisode>>,
    ) -> Result<(), StoreError>;

    /// Saves the series of a story world, in the place of what was saved before.
    fn save_universe(
        &mut self,
        name: &str,
        universe: &Dated<SavedUniverse>,
    ) -> Result<(), StoreError>;

    /// Forgets what the catalog said before this time, and keeps the matches.
    fn forget_catalog_before(&mut self, time: i64) -> Result<(), StoreError>;

    /// Forgets all that came from the catalog, and what the rules made of it. The
    /// titles that the viewer picked, and the names they kept, stay.
    fn forget_all_but_choices(&mut self) -> Result<(), StoreError>;
}

#[derive(Debug, Error)]
#[error("the password store of the system can not be used: {0}")]
pub struct VaultError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

/// Keeps the key of the viewer, or another password, where only their own account can read
/// it.
pub trait KeyVault: Send + Sync {
    fn key(&self) -> Result<Option<String>, VaultError>;

    fn save_key(&self, key: &str) -> Result<(), VaultError>;

    /// It is fine if there is none.
    fn forget_key(&self) -> Result<(), VaultError>;
}
