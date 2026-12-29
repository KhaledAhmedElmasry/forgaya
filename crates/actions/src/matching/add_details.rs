use std::collections::BTreeSet;

use forgaya_core::{
    CatalogEpisode, CatalogTitle, EpisodePlace, MatchState, TitleKind, WantedTitle,
};

use super::match_library::{GUIDE_AGAIN_AFTER, LOOK_AGAIN_AFTER, READ_AGAIN_AFTER, Run, locked};
use super::{CatalogError, Dated, MatchError, PictureKind, SeriesDetails};

/// What comes after the names, because nobody has to wait for it: descriptions,
/// wide pictures and episodes.
impl Run<'_, '_> {
    pub(super) fn lacks_details(&self, title: &WantedTitle) -> bool {
        let Some(id) = self.id_of(title) else {
            return false;
        };
        let Some(about) = self.saved.titles.get(&(title.key.kind, id)) else {
            return false;
        };

        self.has_to_read(title, id)
            || self.lacks_guide(title.key.kind, &about.value)
            || self.pictures.lacks(about.value.backdrop.as_ref())
            || self
                .known_episodes(title, id)
                .any(|episode| self.pictures.lacks(episode.still.as_ref()))
    }

    /// Reads what is lacking about a title, and then brings its pictures.
    pub(super) fn add_details(&self, title: &WantedTitle) -> Result<(), MatchError> {
        let kind = title.key.kind;
        let Some(id) = self.id_of(title) else {
            return Ok(());
        };
        let Some(saved) = self.saved.titles.get(&(kind, id)) else {
            return Ok(());
        };

        let mut backdrop = saved.value.backdrop.clone();
        let mut episodes: Vec<_> = self.known_episodes(title, id).cloned().collect();
        if self.has_to_read(title, id) {
            let read = self.read_details(title, saved)?;
            backdrop = read.about.backdrop;
            episodes.extend(read.episodes);
        }

        self.pictures
            .save(PictureKind::Backdrop, backdrop.as_ref())?;
        for episode in &episodes {
            self.pictures
                .save(PictureKind::Still, episode.still.as_ref())?;
        }
        if self.lacks_guide(kind, &saved.value) && locked(&self.guides).insert(id) {
            self.read_guide(id)?;
        }
        Ok(())
    }

    /// Whether it is time to ask again which episodes there are.
    fn lacks_guide(&self, kind: TitleKind, about: &CatalogTitle) -> bool {
        let limit = if about.last_year.is_some() {
            READ_AGAIN_AFTER
        } else {
            GUIDE_AGAIN_AFTER
        };
        kind == TitleKind::Series
            && self
                .saved
                .guides
                .get(&about.id)
                .is_none_or(|guide| self.parts.now - guide.read_at >= limit)
    }

    fn read_guide(&self, series: u32) -> Result<(), MatchError> {
        let guide = match self.catalog.guide(series) {
            Ok(guide) => guide,
            // Then nothing is known to be missing, and it is not asked for each time.
            Err(CatalogError::Gone) => Vec::new(),
            Err(problem) => return Err(problem.into()),
        };
        Ok(self.store().save_guide(series, &self.dated(guide))?)
    }

    /// Reads a title again, with the episodes that are missing, and saves both.
    fn read_details(
        &self,
        title: &WantedTitle,
        saved: &Dated<CatalogTitle>,
    ) -> Result<SeriesDetails, MatchError> {
        let (kind, id) = (title.key.kind, saved.value.id);
        let missing = self.missing_episodes(title, id);

        let mut details = match self.ask_for_details(kind, id, &missing) {
            Ok(details) => {
                self.save_details(kind, &details.about)?;
                details
            }
            // What is known stays, until it is too old.
            Err(CatalogError::Gone) => {
                self.store().save_title(kind, saved)?;
                SeriesDetails {
                    about: saved.value.clone(),
                    episodes: Vec::new(),
                }
            }
            Err(problem) => return Err(problem.into()),
        };
        details.episodes = only_these(&missing, &details.episodes);
        if !missing.is_empty() {
            let episodes = self.dated(details.episodes.clone());
            self.store().save_episodes(id, &episodes)?;
        }
        Ok(details)
    }

    /// The number in the catalog of a title that has one.
    pub(super) fn id_of(&self, title: &WantedTitle) -> Option<u32> {
        let saved = self.saved.matches.get(&title.key)?;
        matches!(saved.state, MatchState::Sure | MatchState::Picked)
            .then_some(saved.id)
            .flatten()
    }

    fn has_to_read(&self, title: &WantedTitle, id: u32) -> bool {
        self.saved.incomplete.contains(&(title.key.kind, id))
            || !self.missing_episodes(title, id).is_empty()
    }

    fn ask_for_details(
        &self,
        kind: TitleKind,
        id: u32,
        episodes: &[EpisodePlace],
    ) -> Result<SeriesDetails, CatalogError> {
        match kind {
            TitleKind::Movie => Ok(SeriesDetails {
                about: self.catalog.title(kind, id)?.about,
                episodes: Vec::new(),
            }),
            TitleKind::Series => {
                let seasons: BTreeSet<_> = episodes.iter().map(|place| place.season).collect();
                self.catalog
                    .series(id, &seasons.into_iter().collect::<Vec<_>>())
            }
        }
    }

    /// The episodes of the viewer that were never asked for, or too long ago.
    fn missing_episodes(&self, title: &WantedTitle, id: u32) -> Vec<EpisodePlace> {
        title
            .episodes
            .iter()
            .copied()
            .filter(|place| self.episode(id, *place).is_none())
            .collect()
    }

    fn known_episodes(
        &self,
        title: &WantedTitle,
        id: u32,
    ) -> impl Iterator<Item = &CatalogEpisode> {
        title
            .episodes
            .iter()
            .filter_map(move |place| self.episode(id, *place))
    }

    fn episode(&self, series: u32, place: EpisodePlace) -> Option<&CatalogEpisode> {
        let episodes = self.saved.episodes.get(&series)?;
        let saved = episodes.iter().find(|saved| is_at(&saved.value, place))?;
        self.is_fresh(saved).then_some(&saved.value)
    }

    /// An episode that just came out is often described a few weeks later.
    fn is_fresh(&self, Dated { value, read_at }: &Dated<CatalogEpisode>) -> bool {
        let is_bare = value.overview.is_none() && value.still.is_none();
        let limit = if is_bare {
            LOOK_AGAIN_AFTER
        } else {
            READ_AGAIN_AFTER
        };
        self.parts.now - read_at < limit
    }
}

/// These episodes of all that were read. One that the catalog does not know has
/// only its place, so it is not asked for again each time.
fn only_these(places: &[EpisodePlace], read: &[CatalogEpisode]) -> Vec<CatalogEpisode> {
    places
        .iter()
        .map(|&place| {
            let found = read.iter().find(|episode| is_at(episode, place));
            found.cloned().unwrap_or_else(|| CatalogEpisode {
                season: place.season,
                number: place.episode,
                ..CatalogEpisode::default()
            })
        })
        .collect()
}

fn is_at(episode: &CatalogEpisode, place: EpisodePlace) -> bool {
    (episode.season, episode.number) == (place.season, place.episode)
}
