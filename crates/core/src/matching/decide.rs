use super::same_title::is_same_title;
use super::{Candidate, WantedTitle};

/// What the catalog's answers come to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Exactly one candidate fits. This is its id.
    Sure(u32),
    /// Several fit equally well, or only the year or the title fits. The
    /// viewer has to say.
    Unsure,
    /// Nothing was found.
    NotFound,
}

/// Decides which candidate the wanted title is.
#[must_use]
pub fn decide(wanted: &WantedTitle, candidates: &[Candidate]) -> Verdict {
    if candidates.is_empty() {
        return Verdict::NotFound;
    }

    let mut fits: Vec<_> = candidates
        .iter()
        .filter(|candidate| has_title(candidate, &wanted.title))
        .filter(|candidate| has_seasons(candidate, wanted.last_season))
        .collect();

    if let Some(year) = wanted.key.year {
        // The year itself is better than the one before or after it.
        let nearest = fits.iter().filter_map(|fit| distance(fit, year)).min();
        fits.retain(|fit| {
            distance(fit, year).is_some_and(|years| years <= 1 && Some(years) == nearest)
        });
    }

    match fits.as_slice() {
        [only] => Verdict::Sure(only.id),
        several => best_known(several).map_or(Verdict::Unsure, |best| Verdict::Sure(best.id)),
    }
}

fn has_title(candidate: &Candidate, title: &str) -> bool {
    [&candidate.title, &candidate.original_title]
        .into_iter()
        .chain(&candidate.other_titles)
        .any(|name| is_same_title(name, title))
}

fn has_seasons(candidate: &Candidate, last_season: Option<u16>) -> bool {
    match (candidate.last_season, last_season) {
        (Some(there), Some(needed)) => there >= needed,
        _ => true,
    }
}

fn distance(candidate: &Candidate, year: u16) -> Option<u16> {
    candidate.year.map(|candidate| candidate.abs_diff(year))
}

/// The one with at least 20 times the ratings of every other, if there is one.
fn best_known<'a>(candidates: &[&'a Candidate]) -> Option<&'a Candidate> {
    let mut by_votes = candidates.to_vec();
    by_votes.sort_by_key(|candidate| std::cmp::Reverse(candidate.votes));

    match by_votes.as_slice() {
        [best, second, ..] if best.votes >= 100 && best.votes / 20 >= second.votes => Some(best),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TitleKey, TitleKind};

    fn movie(title: &str, year: Option<u16>) -> WantedTitle {
        WantedTitle {
            key: TitleKey::new(TitleKind::Movie, title, year),
            title: title.to_owned(),
            last_season: None,
            episodes: Vec::new(),
        }
    }

    fn series(title: &str, last_season: u16) -> WantedTitle {
        WantedTitle {
            key: TitleKey::new(TitleKind::Series, title, None),
            title: title.to_owned(),
            last_season: Some(last_season),
            episodes: Vec::new(),
        }
    }

    fn found(id: u32, title: &str, year: u16) -> Candidate {
        Candidate {
            id,
            title: title.to_owned(),
            original_title: title.to_owned(),
            year: Some(year),
            votes: 100,
            ..Candidate::default()
        }
    }

    #[test]
    fn the_same_title_and_year_is_sure() {
        let candidates = [
            found(1, "Copper Tide Returns", 1999),
            found(2, "Copper Tide", 1999),
            found(3, "Copper Tide", 2015),
        ];

        assert_eq!(
            decide(&movie("Copper Tide", Some(1999)), &candidates),
            Verdict::Sure(2)
        );
    }

    // A festival shows a film a year before the cinemas do.
    #[test]
    fn a_year_beside_it_is_enough_when_no_other_fits_better() {
        let wanted = movie("Copper Tide", Some(2000));

        assert_eq!(
            decide(&wanted, &[found(2, "Copper Tide", 1999)]),
            Verdict::Sure(2)
        );
        assert_eq!(
            decide(
                &wanted,
                &[found(2, "Copper Tide", 1999), found(3, "Copper Tide", 2000)]
            ),
            Verdict::Sure(3)
        );
        assert_eq!(
            decide(&wanted, &[found(2, "Copper Tide", 1990)]),
            Verdict::Unsure
        );
    }

    #[test]
    fn a_name_from_another_country_counts() {
        let mut candidate = found(2, "Copper Tide", 1999);
        candidate.other_titles = vec!["The Copper Sea".to_owned()];
        let mut original = found(4, "Quiet Engines", 1987);
        original.original_title = "Stille Motoren".to_owned();

        assert_eq!(
            decide(&movie("The Copper Sea", Some(1999)), &[candidate]),
            Verdict::Sure(2)
        );
        assert_eq!(
            decide(&movie("Stille Motoren", Some(1987)), &[original]),
            Verdict::Sure(4)
        );
    }

    #[test]
    fn another_title_is_never_taken_even_when_it_is_the_only_one() {
        let candidates = [found(1, "Copper Tide Returns", 1999)];

        assert_eq!(
            decide(&movie("Copper Tide", Some(1999)), &candidates),
            Verdict::Unsure
        );
    }

    #[test]
    fn two_that_fit_equally_well_are_asked_about() {
        let candidates = [found(1, "Loose Ends", 2001), found(2, "Loose Ends", 2014)];

        assert_eq!(
            decide(&movie("Loose Ends", None), &candidates),
            Verdict::Unsure
        );
    }

    // Catalogs hold many titles that almost nobody has seen, with the same name
    // as a famous one. Asking each time would be a nuisance.
    #[test]
    fn a_known_title_wins_over_one_that_almost_nobody_rated() {
        let mut famous = found(1, "Loose Ends", 2001);
        famous.votes = 9_000;
        let mut unknown = found(2, "Loose Ends", 2014);
        unknown.votes = 3;

        assert_eq!(
            decide(
                &movie("Loose Ends", None),
                &[unknown.clone(), famous.clone()]
            ),
            Verdict::Sure(1)
        );

        unknown.votes = 900;
        assert_eq!(
            decide(&movie("Loose Ends", None), &[unknown, famous]),
            Verdict::Unsure
        );
    }

    #[test]
    fn a_series_without_the_seasons_that_are_there_is_ruled_out() {
        let mut old = found(1, "H.A.R.P.", 1975);
        old.last_season = Some(2);
        let mut new = found(2, "H.A.R.P.", 2017);
        new.last_season = Some(8);

        assert_eq!(
            decide(&series("H.A.R.P", 6), &[old.clone(), new.clone()]),
            Verdict::Sure(2)
        );
        assert_eq!(decide(&series("H.A.R.P", 1), &[old, new]), Verdict::Unsure);
    }

    #[test]
    fn no_candidates_is_not_found() {
        assert_eq!(decide(&movie("Copper Tide", None), &[]), Verdict::NotFound);
    }
}
