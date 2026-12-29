//! The real names, pictures, sets and episodes of the titles, and the key they need.

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError, RwLockReadGuard, RwLockWriteGuard};
use std::thread;

use forgaya_actions::{
    KEEP_FOR, MatchProgress, MatchStore, Matching, PictureKind, PosterFolder, SearchHit,
    TitleCatalog, keep_name, saved_library, search_titles,
};
use forgaya_core::WantedTitle;
use forgaya_tmdb::{Tmdb, TmdbKey};

use super::{AppLibrary, now};
use crate::messages::{
    HitMessage, KeyMessage, MatchProgressMessage, OverviewMessage, Problem, TitleKindMessage,
};

/// More would not be read, and each one brings a poster.
const HITS_TO_SHOW: usize = 12;

impl AppLibrary {
    /// The key itself never goes back to the screens.
    pub fn has_key(&self) -> Result<bool, Problem> {
        Ok(self.parts.vault.key()?.is_some())
    }

    /// Saves the key, if TMDB accepts it.
    pub fn save_key(&self, typed: &str) -> Result<(), Problem> {
        let key = TmdbKey::new(typed).ok_or(Problem::KeyRefused)?;
        self.tmdb(key.clone()).check_key()?;
        Ok(self.parts.vault.save_key(key.as_str())?)
    }

    /// Removes the key, and all that came from TMDB, as its terms ask. What the
    /// viewer picked stays, for when they add a key again.
    pub fn forget_key(&self) -> Result<(), Problem> {
        let (_, _matching) = self.next_run();
        let _alone = self.without_tmdb();
        self.parts.vault.forget_key()?;
        self.store()?.forget_all_but_choices()?;
        Ok(self.posters.keep_only(&HashSet::new(), now())?)
    }

    /// Finds the names, pictures, sets and episodes of all titles that still need them.
    pub fn match_titles(
        &self,
        on_progress: &(dyn Fn(MatchProgressMessage) + Sync),
    ) -> Result<MatchProgressMessage, Problem> {
        let (run, _matching) = self.next_run();
        self.tidy_once()?;
        let tmdb = self.saved_tmdb()?;
        let mut store = self.store()?;
        let library = saved_library(&store)?.ok_or(Problem::NoFolders)?;
        let titles: Vec<_> = library
            .movies
            .iter()
            .map(WantedTitle::from)
            .chain(library.series.iter().map(WantedTitle::from))
            .collect();

        let end = self.matching(&tmdb, &mut store).match_library(
            &titles,
            &|progress: MatchProgress| on_progress(progress.into()),
            &|| self.runs.load(Ordering::SeqCst) == run,
        )?;
        Ok(end.into())
    }

    /// What happens in the episodes of a series, where that is known.
    pub fn episode_overviews(&self, series: &KeyMessage) -> Result<Vec<OverviewMessage>, Problem> {
        let overviews = self.store()?.episode_overviews(&series.into())?;
        Ok(overviews.into_iter().map(OverviewMessage::from).collect())
    }

    /// Finds titles for the words of the viewer, with their posters.
    pub fn search(&self, kind: TitleKindMessage, text: &str) -> Result<Vec<HitMessage>, Problem> {
        let _using = self.with_tmdb();
        let tmdb = self.saved_tmdb()?;
        let mut hits = search_titles(&tmdb, kind.into(), text)?;
        hits.truncate(HITS_TO_SHOW);

        Ok(thread::scope(|scope| {
            let hits: Vec<_> = hits
                .into_iter()
                .map(|hit| scope.spawn(|| self.with_poster(&tmdb, hit)))
                .collect();
            hits.into_iter().filter_map(|hit| hit.join().ok()).collect()
        }))
    }

    /// Saves which title of TMDB a title of the viewer is.
    pub fn pick(&self, key: &KeyMessage, id: u32) -> Result<(), Problem> {
        let _using = self.with_tmdb();
        let tmdb = self.saved_tmdb()?;
        let mut store = self.store()?;
        Ok(self
            .matching(&tmdb, &mut store)
            .pick_title(&key.into(), id)?)
    }

    pub fn keep_name(&self, key: &KeyMessage) -> Result<(), Problem> {
        Ok(keep_name(&mut self.store()?, &key.into(), now())?)
    }

    /// Tidies once after each start, before anything new comes from TMDB. It needs
    /// no key, because what is too old has to go without one too.
    pub(super) fn tidy_once(&self) -> Result<(), Problem> {
        let mut tidied = Ok(());
        self.tidied.call_once(|| tidied = self.tidy());
        tidied
    }

    /// Removes what is too old to keep, and the pictures that nothing shows.
    fn tidy(&self) -> Result<(), Problem> {
        let _alone = self.without_tmdb();
        let mut store = self.store()?;
        let too_old = now() - KEEP_FOR;
        store.forget_catalog_before(too_old)?;
        let catalog = store.catalog()?;

        let titles = catalog
            .titles
            .values()
            .flat_map(|title| [&title.value.poster, &title.value.backdrop]);
        let episodes = catalog.episodes.values().flatten();
        let stills = episodes.map(|episode| &episode.value.still);
        let sets = catalog.collections.values().flat_map(|set| {
            let parts = set.value.parts.iter().map(|part| &part.poster);
            parts.chain([&set.value.poster])
        });
        let worlds = catalog.universes.values().flat_map(|world| {
            let series = world.value.series.iter();
            series.map(|part| &part.poster)
        });
        let shown = titles
            .chain(stills)
            .chain(sets)
            .chain(worlds)
            .flatten()
            .cloned()
            .collect();
        // A picture can be in use for a moment. The next start removes it, and that is no
        // reason not to look in the folders now.
        let _ = self.posters.keep_only(&shown, too_old);
        Ok(())
    }

    fn matching<'a>(&'a self, tmdb: &'a Tmdb, store: &'a mut dyn MatchStore) -> Matching<'a> {
        Matching {
            catalog: tmdb,
            posters: &self.posters,
            store: Mutex::new(store),
            universes: &self.parts.universes,
            now: now(),
        }
    }

    fn with_tmdb(&self) -> RwLockReadGuard<'_, ()> {
        self.using_tmdb
            .read()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn without_tmdb(&self) -> RwLockWriteGuard<'_, ()> {
        self.using_tmdb
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn saved_tmdb(&self) -> Result<Tmdb, Problem> {
        let key = self.parts.vault.key()?.ok_or(Problem::NoKey)?;
        Ok(self.tmdb(TmdbKey::new(&key).ok_or(Problem::NoKey)?))
    }

    fn tmdb(&self, key: TmdbKey) -> Tmdb {
        Tmdb::new(key, self.parts.tmdb.clone())
    }

    /// A poster that can not be had is no reason to hide the title.
    fn with_poster(&self, tmdb: &Tmdb, hit: SearchHit) -> HitMessage {
        let poster = hit.poster.as_ref().and_then(|name| {
            if !self.posters.has(name) {
                let picture = tmdb.picture(PictureKind::Poster, name).ok()?;
                self.posters.save(name, &picture).ok()?;
            }
            self.posters.file(name)
        });
        HitMessage::new(hit, poster)
    }
}
