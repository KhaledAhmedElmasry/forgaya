use std::collections::HashMap;

use forgaya_core::{Candidate, Verdict, WantedTitle, decide};

use super::{CatalogError, TitleCatalog, TitleDetails};

/// How many answers of a search are looked at in full when none is sure yet.
const LOOK_CLOSER_AT: usize = 4;

/// What the catalog's search came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Found {
    Sure(Box<TitleDetails>),
    Unsure,
    Nothing,
}

/// Looks for a title in the catalog. It asks as little as it can: most titles
/// need one search and one look at the details.
pub(super) fn find_title(
    catalog: &dyn TitleCatalog,
    wanted: &WantedTitle,
) -> Result<Found, CatalogError> {
    let mut finder = Finder {
        catalog,
        wanted,
        candidates: Vec::new(),
        details: HashMap::new(),
    };

    // First with the year, then without it, because a year can be wrong.
    let years = wanted.key.year.map(Some).into_iter().chain([None]);
    for year in years {
        finder.search(year)?;
        if let Some(sure) = finder.sure()? {
            return Ok(Found::Sure(Box::new(sure)));
        }
    }

    finder.look_closer()?;
    Ok(match finder.sure()? {
        Some(sure) => Found::Sure(Box::new(sure)),
        None if finder.candidates.is_empty() => Found::Nothing,
        None => Found::Unsure,
    })
}

struct Finder<'a> {
    catalog: &'a dyn TitleCatalog,
    wanted: &'a WantedTitle,
    candidates: Vec<Candidate>,
    /// What was read about the candidates so far, by their id.
    details: HashMap<u32, TitleDetails>,
}

impl Finder<'_> {
    fn search(&mut self, year: Option<u16>) -> Result<(), CatalogError> {
        let kind = self.wanted.key.kind;
        for hit in self.catalog.search(kind, &self.wanted.title, year)? {
            let is_new = self
                .candidates
                .iter()
                .all(|known| known.id != hit.candidate.id);
            if is_new {
                self.candidates.push(hit.candidate);
            }
        }
        Ok(())
    }

    /// The title that fits, if there is one, and still fits with all that the
    /// catalog says about it.
    fn sure(&mut self) -> Result<Option<TitleDetails>, CatalogError> {
        while let Verdict::Sure(id) = decide(self.wanted, &self.candidates) {
            if let Some(details) = self.details.remove(&id) {
                return Ok(Some(details));
            }
            self.read(id)?;
        }
        Ok(None)
    }

    /// The names in other countries and the seasons are only in the details.
    fn look_closer(&mut self) -> Result<(), CatalogError> {
        let wanted = self.wanted;
        self.candidates
            .sort_by_key(|candidate| !could_be(wanted, candidate));
        let ids: Vec<_> = self
            .candidates
            .iter()
            .take(LOOK_CLOSER_AT)
            .map(|candidate| candidate.id)
            .filter(|id| !self.details.contains_key(id))
            .collect();

        ids.into_iter().try_for_each(|id| self.read(id))
    }

    /// Reads all about one candidate. A search may still find a title that was
    /// removed, and that one is no candidate.
    fn read(&mut self, id: u32) -> Result<(), CatalogError> {
        match self.catalog.title(self.wanted.key.kind, id) {
            Ok(details) => {
                for candidate in &mut self.candidates {
                    if candidate.id == id {
                        *candidate = details.candidate.clone();
                    }
                }
                self.details.insert(id, details);
                Ok(())
            }
            Err(CatalogError::Gone) => {
                self.candidates.retain(|candidate| candidate.id != id);
                Ok(())
            }
            Err(problem) => Err(problem),
        }
    }
}

/// The details are worth a look for a title of the right year, or of the right
/// name when there is no year.
fn could_be(wanted: &WantedTitle, candidate: &Candidate) -> bool {
    match wanted.key.year {
        Some(year) => candidate
            .year
            .is_some_and(|other| other.abs_diff(year) <= 1),
        None => decide(wanted, std::slice::from_ref(candidate)) == Verdict::Sure(candidate.id),
    }
}
