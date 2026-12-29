use std::collections::BTreeMap;

use forgaya_core::{CollectionPart, TitleKind, Universe, UniverseSeries, WantedTitle};

use super::match_library::{LOOK_AGAIN_AFTER, Run};
use super::{CatalogError, MatchError, PictureKind, SavedUniverse, SearchHit};

/// What comes last: the other series of the story worlds that the viewer has a series of.
impl Run<'_, '_> {
    /// The worlds that the catalog has to be asked about, or that lack a poster.
    pub(super) fn universes_due(&self, titles: &[WantedTitle]) -> Vec<&Universe> {
        titles
            .iter()
            .filter(|title| title.key.kind == TitleKind::Series)
            .filter_map(|title| {
                let id = self.id_of(title)?;
                let about = &self.saved.titles.get(&(TitleKind::Series, id))?.value;
                self.parts.universes.of(&about.title, about.year)
            })
            .map(|universe| (&universe.name, universe))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .filter(|universe| {
                self.fresh_universe(universe).is_none_or(|series| {
                    series
                        .iter()
                        .any(|part| self.pictures.lacks(part.poster.as_ref()))
                })
            })
            .collect()
    }

    pub(super) fn add_universe(&self, universe: &Universe) -> Result<(), MatchError> {
        if let Some(series) = self.fresh_universe(universe) {
            return self.save_posters(series);
        }

        let mut series = Vec::new();
        for one in &universe.series {
            series.extend(self.find_in_catalog(one)?);
        }
        self.save_posters(&series)?;
        let saved = self.dated(SavedUniverse {
            asked: universe.series.len(),
            series,
        });
        Ok(self.store().save_universe(&universe.name, &saved)?)
    }

    /// The series that are saved of a world, unless it is time to ask again. An update can
    /// bring a longer list, and a series that is new gets its poster and date later.
    fn fresh_universe(&self, universe: &Universe) -> Option<&[CollectionPart]> {
        let saved = self.saved.universes.get(&universe.name)?;
        let is_fresh = self.parts.now - saved.read_at < LOOK_AGAIN_AFTER
            && saved.value.asked == universe.series.len();
        is_fresh.then_some(&saved.value.series)
    }

    /// Asks for one name after the other until the catalog has it.
    fn find_in_catalog(
        &self,
        one: &UniverseSeries,
    ) -> Result<Option<CollectionPart>, CatalogError> {
        for name in &one.names {
            let hits = self
                .catalog
                .search(TitleKind::Series, name, Some(one.year))?;
            let candidates: Vec<_> = hits.iter().map(|hit| hit.candidate.clone()).collect();
            if let Some(id) = one.find(&candidates) {
                return Ok(hits
                    .into_iter()
                    .find(|hit| hit.candidate.id == id)
                    .map(SearchHit::into_part));
            }
        }
        Ok(None)
    }

    fn save_posters(&self, series: &[CollectionPart]) -> Result<(), MatchError> {
        for part in series {
            self.pictures
                .save(PictureKind::Poster, part.poster.as_ref())?;
        }
        Ok(())
    }
}

impl SearchHit {
    fn into_part(self) -> CollectionPart {
        CollectionPart {
            id: self.candidate.id,
            title: self.candidate.title,
            released: self.released,
            poster: self.poster,
        }
    }
}
