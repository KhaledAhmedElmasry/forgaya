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
    let kind = wanted.key.kind;
    let mut candidates = Vec::new();

    // First with the year, then without it, because a year can be wrong.
    let years = wanted.key.year.map(Some).into_iter().chain([None]);
    for year in years {
        for hit in catalog.search(kind, &wanted.title, year)? {
            if !candidates
                .iter()
                .any(|known: &Candidate| known.id == hit.candidate.id)
            {
                candidates.push(hit.candidate);
            }
        }
        if let Verdict::Sure(id) = decide(wanted, &candidates) {
            return Ok(Found::Sure(Box::new(catalog.title(kind, id)?)));
        }
    }

    // The names in other countries and the seasons are only in the details.
    let mut details = Vec::new();
    candidates.sort_by_key(|candidate| !could_be(wanted, candidate));
    for candidate in candidates.iter_mut().take(LOOK_CLOSER_AT) {
        let title = catalog.title(kind, candidate.id)?;
        *candidate = title.candidate.clone();
        details.push(title);
    }

    Ok(match decide(wanted, &candidates) {
        Verdict::Sure(id) => details
            .into_iter()
            .find(|title| title.about.id == id)
            .map_or(Found::Unsure, |title| Found::Sure(Box::new(title))),
        Verdict::Unsure => Found::Unsure,
        Verdict::NotFound => Found::Nothing,
    })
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
