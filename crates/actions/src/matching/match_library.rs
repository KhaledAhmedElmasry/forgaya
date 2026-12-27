use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use forgaya_core::{CatalogTitle, Collection, MatchState, TitleKey, TitleKind, WantedTitle};
use thiserror::Error;

use super::find_title::{Found, find_title};
use super::stoppable::Stoppable;
use super::{
    CatalogError, Dated, MatchStore, PosterError, PosterFolder, SavedCatalog, SavedMatch,
    TitleCatalog, TitleDetails,
};
use crate::StoreError;

/// TMDB allows nothing to be kept for longer than 6 months. What was not read
/// again by then is forgotten.
pub const KEEP_FOR: i64 = 180 * DAY;
/// Early enough to be read again before it has to be forgotten.
const READ_AGAIN_AFTER: i64 = 150 * DAY;
/// A new film may be added to the catalog later.
const LOOK_AGAIN_AFTER: i64 = 30 * DAY;
const DAY: i64 = 24 * 60 * 60;

/// How many titles are looked up at the same time.
const WORKERS: usize = 6;

/// How far matching has come.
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
    fn is_about_one_title(&self) -> bool {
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
    /// Seconds since 1970.
    pub now: i64,
}

impl Matching<'_> {
    /// Finds the names, posters and sets of all titles that still need them, and
    /// saves each one as soon as it is known.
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
        let run = Run::start(self, &catalog)?;
        let due: Vec<_> = titles.iter().filter(|title| run.is_due(title)).collect();
        let progress = Mutex::new(MatchProgress {
            done: 0,
            total: due.len(),
        });
        if due.is_empty() {
            return Ok(MatchProgress::default());
        }
        on_progress(*locked(&progress));

        let next = AtomicUsize::new(0);
        let is_over = AtomicBool::new(false);
        let problem = Mutex::new(None);
        thread::scope(|scope| {
            for _ in 0..WORKERS.min(due.len()) {
                scope.spawn(|| {
                    while !is_over.load(Ordering::SeqCst) {
                        let Some(title) = due.get(next.fetch_add(1, Ordering::SeqCst)) else {
                            return;
                        };
                        match run.settle(title) {
                            Err(error) if !error.is_about_one_title() => {
                                is_over.store(true, Ordering::SeqCst);
                                locked(&problem).get_or_insert(error);
                                return;
                            }
                            _ => {
                                let mut progress = locked(&progress);
                                progress.done += 1;
                                on_progress(*progress);
                            }
                        }
                    }
                });
            }
        });

        match problem.into_inner().unwrap_or_else(PoisonError::into_inner) {
            Some(error) if !error.is_a_stop() => Err(error),
            _ => Ok(*locked(&progress)),
        }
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
        match run.save_pictures_and_set(&details.about, true) {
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
struct Run<'r, 'a> {
    parts: &'r Matching<'a>,
    catalog: &'r dyn TitleCatalog,
    /// What was saved before the run.
    saved: SavedCatalog,
    collections: Mutex<HashSet<u32>>,
    posters: Mutex<HashSet<String>>,
}

impl<'r, 'a> Run<'r, 'a> {
    fn start(parts: &'r Matching<'a>, catalog: &'r dyn TitleCatalog) -> Result<Self, StoreError> {
        let saved = locked(&parts.store).catalog()?;
        Ok(Self {
            parts,
            catalog,
            saved,
            collections: Mutex::default(),
            posters: Mutex::default(),
        })
    }

    fn is_due(&self, title: &WantedTitle) -> bool {
        let Some(saved) = self.saved.matches.get(&title.key) else {
            return true;
        };
        match (saved.state, saved.id) {
            (MatchState::Kept, _) => false,
            (MatchState::Sure | MatchState::Picked, Some(id)) => {
                self.fresh_title(title.key.kind, id).is_none_or(|about| {
                    self.lacks_poster(about.poster.as_ref())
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

    fn lacks_poster(&self, name: Option<&String>) -> bool {
        name.is_some_and(|name| !self.parts.posters.has(name))
    }

    fn lacks_collection(&self, id: u32) -> bool {
        self.fresh_collection(id).is_none_or(|collection| {
            posters_of(collection).any(|name| !self.parts.posters.has(name))
        })
    }

    /// Finds out what a title is, unless that is known, and saves all about it.
    fn settle(&self, title: &WantedTitle) -> Result<(), MatchError> {
        let kind = title.key.kind;
        if let Some(saved) = self.saved.matches.get(&title.key)
            && let (MatchState::Sure | MatchState::Picked, Some(id)) = (saved.state, saved.id)
        {
            if let Some(about) = self.fresh_title(kind, id) {
                return self.save_pictures_and_set(about, false);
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
                // The match comes last. If a poster fails, the title is still due.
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
        Ok(locked(&self.parts.store).save_match(key, saved)?)
    }

    /// Saves what was just read about a title. The poster comes first: if it can
    /// not be read again now, the title stays old, and both are asked for next time.
    fn save_details(&self, kind: TitleKind, about: &CatalogTitle) -> Result<(), MatchError> {
        self.save_poster_of(about, true)?;
        self.save_title(kind, about)?;
        self.save_set_of(about)
    }

    fn save_title(&self, kind: TitleKind, about: &CatalogTitle) -> Result<(), MatchError> {
        let dated = self.dated(about.clone());
        Ok(locked(&self.parts.store).save_title(kind, &dated)?)
    }

    fn save_pictures_and_set(&self, about: &CatalogTitle, again: bool) -> Result<(), MatchError> {
        self.save_poster_of(about, again)?;
        self.save_set_of(about)
    }

    fn save_poster_of(&self, about: &CatalogTitle, again: bool) -> Result<(), MatchError> {
        about
            .poster
            .as_ref()
            .map_or(Ok(()), |name| self.save_poster(name, again))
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
            return self.save_posters_of(collection, false);
        }
        let collection = match self.catalog.collection(id) {
            Ok(collection) => self.dated(collection),
            // A movie without its set is still a movie.
            Err(CatalogError::Gone | CatalogError::Strange(_)) => return Ok(()),
            Err(problem) => return Err(problem.into()),
        };
        self.save_posters_of(&collection.value, true)?;
        Ok(locked(&self.parts.store).save_collection(&collection)?)
    }

    fn save_posters_of(&self, collection: &Collection, again: bool) -> Result<(), MatchError> {
        for name in posters_of(collection) {
            self.save_poster(name, again)?;
        }
        Ok(())
    }

    /// `again` is for a poster that is there, but too old to keep.
    fn save_poster(&self, name: &str, again: bool) -> Result<(), MatchError> {
        let is_there = !again && self.parts.posters.has(name);
        if is_there || !locked(&self.posters).insert(name.to_owned()) {
            return Ok(());
        }

        match self.catalog.poster(name) {
            Ok(picture) => Ok(self.parts.posters.save(name, &picture)?),
            // A title without its picture is still a title.
            Err(CatalogError::Gone | CatalogError::Strange(_)) => Ok(()),
            Err(problem) => Err(problem.into()),
        }
    }

    fn dated<T>(&self, value: T) -> Dated<T> {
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

fn locked<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
