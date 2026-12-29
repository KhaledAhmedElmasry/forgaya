use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use forgaya_core::{
    CatalogTitle, Collection, MatchState, Names, TitleKey, TitleKind, Universes, WantedTitle,
};
use thiserror::Error;

use super::find_title::{Found, find_title};
use super::pictures::Pictures;
use super::stoppable::Stoppable;
use super::work::{Count, work_through};
use super::{
    CatalogError, Dated, MatchStore, PictureKind, PosterError, PosterFolder, SavedCatalog,
    SavedMatch, TitleCatalog, TitleDetails,
};
use crate::StoreError;

/// TMDB allows nothing to be kept for longer than 6 months. What was not read
/// again by then is forgotten.
pub const KEEP_FOR: i64 = 180 * DAY;
/// Early enough to be read again before it has to be forgotten.
pub(super) const READ_AGAIN_AFTER: i64 = 150 * DAY;
/// A new film or episode may be added to the catalog later.
pub(super) const LOOK_AGAIN_AFTER: i64 = 30 * DAY;
/// A series that goes on may have a new episode each week.
pub(super) const GUIDE_AGAIN_AFTER: i64 = 7 * DAY;
const DAY: i64 = 24 * 60 * 60;

/// How far matching has come. The names count first, and then the titles that get
/// their details, which are added to the total once the names are there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MatchProgress {
    pub done: usize,
    pub total: usize,
}

#[derive(Debug, Error)]
pub enum MatchError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Poster(#[from] PosterError),
}

impl MatchError {
    /// Whether only this one title has a problem, so the others can go on.
    pub(super) fn is_about_one_title(&self) -> bool {
        matches!(
            self,
            Self::Catalog(CatalogError::Gone | CatalogError::Strange(_))
        )
    }

    fn is_a_stop(&self) -> bool {
        matches!(self, Self::Catalog(CatalogError::Stopped))
    }
}

/// The parts of the app that matching works with.
pub struct Matching<'a> {
    pub catalog: &'a dyn TitleCatalog,
    pub posters: &'a dyn PosterFolder,
    pub store: Mutex<&'a mut dyn MatchStore>,
    pub universes: &'a Universes,
    /// Seconds since 1970.
    pub now: i64,
}

impl Matching<'_> {
    /// Finds the names, posters and sets of all titles that still need them, and
    /// then their descriptions, wide pictures and episodes, and the other series of
    /// their story worlds. It saves each one as soon as it is known.
    ///
    /// It stops when the catalog refuses the key or can not be reached, or when
    /// `go_on` says no. What was saved until then stays, and the next call goes
    /// on from there.
    pub fn match_library(
        &self,
        titles: &[WantedTitle],
        on_progress: &(dyn Fn(MatchProgress) + Sync),
        go_on: &(dyn Fn() -> bool + Sync),
    ) -> Result<MatchProgress, MatchError> {
        let catalog = Stoppable {
            catalog: self.catalog,
            go_on,
        };
        let count = Count::new(on_progress);
        match self.bring_all(titles, &catalog, &count) {
            Err(problem) if !problem.is_a_stop() => Err(problem),
            _ => Ok(count.now()),
        }
    }

    fn bring_all(
        &self,
        titles: &[WantedTitle],
        catalog: &dyn TitleCatalog,
        count: &Count,
    ) -> Result<(), MatchError> {
        let mut run = Run::start(self, catalog)?;
        if run.keep_choices(titles)? {
            run = Run::start(self, catalog)?;
        }
        let due: Vec<_> = titles.iter().filter(|title| run.is_due(title)).collect();
        if !due.is_empty() {
            work_through(&due, |title| run.settle(title), count)?;
            // The titles that were just found need their details too.
            run = Run::start(self, catalog)?;
        }

        let bare: Vec<_> = titles
            .iter()
            .filter(|title| run.lacks_details(title))
            .collect();
        work_through(&bare, |title| run.add_details(title), count)?;

        let worlds = run.universes_due(titles);
        work_through(&worlds, |universe| run.add_universe(universe), count)
    }

    /// Saves the title that the viewer chose. The rules never change it again.
    ///
    /// The choice counts even if its posters or its set can not be had now. The
    /// next run brings those.
    pub fn pick_title(&self, key: &TitleKey, id: u32) -> Result<(), MatchError> {
        let details = self.catalog.title(key.kind, id)?;
        let run = Run::start(self, self.catalog)?;
        run.save_title(key.kind, &details.about)?;
        run.save_match(key, MatchState::Picked, Some(id))?;
        match run.save_poster_and_set(&details.about) {
            Err(MatchError::Catalog(_)) => Ok(()),
            end => end,
        }
    }
}

/// The viewer wants the name of the file to stay as it is.
pub fn keep_name(store: &mut dyn MatchStore, key: &TitleKey, now: i64) -> Result<(), StoreError> {
    let kept = SavedMatch {
        state: MatchState::Kept,
        id: None,
        decided_at: now,
    };
    store.save_match(key, kept)
}

/// One run over the library, which reads nothing twice.
pub(super) struct Run<'r, 'a> {
    pub(super) parts: &'r Matching<'a>,
    pub(super) catalog: &'r dyn TitleCatalog,
    /// What was saved before the run.
    pub(super) saved: SavedCatalog,
    pub(super) pictures: Pictures<'r>,
    collections: Mutex<HashSet<u32>>,
    /// The series whose guide was read, because two folders can hold the same one.
    pub(super) guides: Mutex<HashSet<u32>>,
}

impl<'r, 'a> Run<'r, 'a> {
    fn start(parts: &'r Matching<'a>, catalog: &'r dyn TitleCatalog) -> Result<Self, StoreError> {
        let saved = locked(&parts.store).catalog()?;
        let pictures = Pictures::new(catalog, parts.posters, parts.now);
        Ok(Self {
            parts,
            catalog,
            saved,
            pictures,
            collections: Mutex::default(),
            guides: Mutex::default(),
        })
    }

    /// Gives what the viewer chose to the same title, when its name got a year or lost
    /// it because a file came or went. The answer is whether there was such a title.
    fn keep_choices(&self, titles: &[WantedTitle]) -> Result<bool, StoreError> {
        let matches = &self.saved.matches;
        let names = Names::of(matches.keys().chain(titles.iter().map(|title| &title.key)));
        let choices: Vec<_> = titles
            .iter()
            .filter(|title| !matches.contains_key(&title.key))
            .filter_map(|title| {
                let choice = matches.get(names.with_other_year(&title.key)?)?;
                matches!(choice.state, MatchState::Picked | MatchState::Kept)
                    .then_some((&title.key, *choice))
            })
            .collect();
        for (key, choice) in &choices {
            self.store().save_match(key, *choice)?;
        }
        Ok(!choices.is_empty())
    }

    fn is_due(&self, title: &WantedTitle) -> bool {
        let Some(saved) = self.saved.matches.get(&title.key) else {
            return true;
        };
        match (saved.state, saved.id) {
            (MatchState::Kept, _) => false,
            (MatchState::Sure | MatchState::Picked, Some(id)) => {
                self.fresh_title(title.key.kind, id).is_none_or(|about| {
                    self.pictures.lacks(about.poster.as_ref())
                        || about.collection.is_some_and(|id| self.lacks_collection(id))
                })
            }
            _ => self.parts.now - saved.decided_at >= LOOK_AGAIN_AFTER,
        }
    }

    fn fresh_title(&self, kind: TitleKind, id: u32) -> Option<&CatalogTitle> {
        self.fresh(self.saved.titles.get(&(kind, id)))
    }

    fn fresh_collection(&self, id: u32) -> Option<&Collection> {
        self.fresh(self.saved.collections.get(&id))
    }

    fn fresh<'b, T>(&self, saved: Option<&'b Dated<T>>) -> Option<&'b T> {
        saved
            .filter(|saved| self.parts.now - saved.read_at < READ_AGAIN_AFTER)
            .map(|saved| &saved.value)
    }

    fn lacks_collection(&self, id: u32) -> bool {
        self.fresh_collection(id).is_none_or(|collection| {
            posters_of(collection).any(|name| self.pictures.lacks(Some(name)))
        })
    }

    /// Finds out what a title is, unless that is known, and saves all about it.
    fn settle(&self, title: &WantedTitle) -> Result<(), MatchError> {
        let kind = title.key.kind;
        if let Some(saved) = self.saved.matches.get(&title.key)
            && let (MatchState::Sure | MatchState::Picked, Some(id)) = (saved.state, saved.id)
        {
            if let Some(about) = self.fresh_title(kind, id) {
                return self.save_poster_and_set(about);
            }
            match self.catalog.title(kind, id) {
                Ok(details) => return self.save_details(kind, &details.about),
                // The catalog removed it, so the rules look for another one.
                Err(CatalogError::Gone) if saved.state == MatchState::Sure => {}
                Err(problem) => return Err(problem.into()),
            }
        }

        match find_title(self.catalog, title)? {
            Found::Sure(details) => {
                let TitleDetails { about, .. } = *details;
                // The match comes last. If something fails, the title is still due.
                self.save_details(kind, &about)?;
                self.save_match(&title.key, MatchState::Sure, Some(about.id))
            }
            Found::Unsure => self.save_match(&title.key, MatchState::Unsure, None),
            Found::Nothing => self.save_match(&title.key, MatchState::NotFound, None),
        }
    }

    fn save_match(
        &self,
        key: &TitleKey,
        state: MatchState,
        id: Option<u32>,
    ) -> Result<(), MatchError> {
        let saved = SavedMatch {
            state,
            id,
            decided_at: self.parts.now,
        };
        Ok(self.store().save_match(key, saved)?)
    }

    /// Saves what was just read about a title. The poster comes first, so the title
    /// never shows without it when it had one.
    pub(super) fn save_details(
        &self,
        kind: TitleKind,
        about: &CatalogTitle,
    ) -> Result<(), MatchError> {
        self.pictures
            .save(PictureKind::Poster, about.poster.as_ref())?;
        self.save_title(kind, about)?;
        self.save_set_of(about)
    }

    fn save_title(&self, kind: TitleKind, about: &CatalogTitle) -> Result<(), MatchError> {
        Ok(self.store().save_title(kind, &self.dated(about.clone()))?)
    }

    fn save_poster_and_set(&self, about: &CatalogTitle) -> Result<(), MatchError> {
        self.pictures
            .save(PictureKind::Poster, about.poster.as_ref())?;
        self.save_set_of(about)
    }

    fn save_set_of(&self, about: &CatalogTitle) -> Result<(), MatchError> {
        about
            .collection
            .map_or(Ok(()), |id| self.save_collection(id))
    }

    fn save_collection(&self, id: u32) -> Result<(), MatchError> {
        if !locked(&self.collections).insert(id) {
            return Ok(());
        }

        if let Some(collection) = self.fresh_collection(id) {
            return self.save_posters_of(collection);
        }
        let collection = match self.catalog.collection(id) {
            Ok(collection) => self.dated(collection),
            // A movie without its set is still a movie.
            Err(CatalogError::Gone | CatalogError::Strange(_)) => return Ok(()),
            Err(problem) => return Err(problem.into()),
        };
        self.save_posters_of(&collection.value)?;
        Ok(self.store().save_collection(&collection)?)
    }

    fn save_posters_of(&self, collection: &Collection) -> Result<(), MatchError> {
        for name in posters_of(collection) {
            self.pictures.save(PictureKind::Poster, Some(name))?;
        }
        Ok(())
    }

    pub(super) fn store(&self) -> MutexGuard<'_, &'a mut dyn MatchStore> {
        locked(&self.parts.store)
    }

    pub(super) fn dated<T>(&self, value: T) -> Dated<T> {
        Dated {
            value,
            read_at: self.parts.now,
        }
    }
}

fn posters_of(collection: &Collection) -> impl Iterator<Item = &String> {
    collection.poster.iter().chain(
        collection
            .parts
            .iter()
            .filter_map(|part| part.poster.as_ref()),
    )
}

pub(super) fn locked<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
