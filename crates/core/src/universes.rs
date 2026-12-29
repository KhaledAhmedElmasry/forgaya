//! The series that tell one story world, such as those of one universe of films. The catalog
//! has sets of movies and none of series, so the worlds are a list of our own.

use std::collections::HashSet;
use std::sync::LazyLock;

use crate::matching::{Candidate, CollectionPart, Knowledge, is_same_title};
use crate::shelf::{Unmatched, may_be_there};
use crate::{Library, TitleKey};

static REAL: LazyLock<Universes> =
    LazyLock::new(|| Universes::from_list(include_str!("universes.txt")));

/// All story worlds that Forgaya knows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Universes(Vec<Universe>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Universe {
    pub name: String,
    pub series: Vec<UniverseSeries>,
}

/// One series of a world, before the catalog is asked about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniverseSeries {
    /// The names that the catalog may have it by, and never none.
    pub names: Vec<String>,
    /// The year it began.
    pub year: u16,
}

/// A world that the viewer has a series of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownUniverse {
    pub name: String,
    /// The series of the viewer in it.
    pub series: Vec<TitleKey>,
    /// Those that are out and that the viewer does not have, oldest first.
    ///
    /// One that a file without a match is named after is left out.
    pub missing: Vec<CollectionPart>,
}

impl Universes {
    /// The list that comes with the app.
    #[must_use]
    pub fn real() -> &'static Self {
        &REAL
    }

    /// Reads a list like the one in `universes.txt`. A line that is not as it should be is
    /// left out.
    #[must_use]
    pub fn from_list(list: &str) -> Self {
        let mut universes: Vec<Universe> = Vec::new();
        for line in list.lines() {
            if let Some(name) = line.strip_prefix("# ") {
                universes.push(Universe {
                    name: name.trim().to_owned(),
                    series: Vec::new(),
                });
            } else if let (Some(universe), Some(series)) =
                (universes.last_mut(), UniverseSeries::from_line(line))
            {
                universe.series.push(series);
            }
        }
        Self(universes)
    }

    #[must_use]
    pub fn all(&self) -> &[Universe] {
        &self.0
    }

    /// The world of a series with this name of the catalog, which began in this year.
    #[must_use]
    pub fn of(&self, title: &str, year: Option<u16>) -> Option<&Universe> {
        self.0.iter().find(|universe| universe.has(title, year))
    }

    /// The worlds of the viewer's series that have more than one series in them. `today` is
    /// a date such as `2011-07-12`.
    #[must_use]
    pub fn in_library(
        &self,
        library: &Library,
        knowledge: &Knowledge,
        today: &str,
    ) -> Vec<KnownUniverse> {
        let mut unmatched = Vec::new();
        let mut owned = Vec::new();
        for series in &library.series {
            let key = TitleKey::from(series);
            match knowledge.matched(&key) {
                Some(about) => owned.push((key, about)),
                None => unmatched.push(Unmatched::named(&series.title, series.year)),
            }
        }
        let ids: HashSet<_> = owned.iter().map(|(_, about)| about.id).collect();

        self.0
            .iter()
            .filter_map(|universe| {
                let parts = knowledge.universes.get(&universe.name)?;
                let series: Vec<_> = owned
                    .iter()
                    .filter(|(_, about)| {
                        parts.iter().any(|part| part.id == about.id)
                            || universe.has(&about.title, about.year)
                    })
                    .map(|(key, _)| key.clone())
                    .collect();
                let mut missing: Vec<_> = parts
                    .iter()
                    .filter(|part| part.is_out(today) && !ids.contains(&part.id))
                    .filter(|part| !may_be_there(part, &unmatched))
                    .cloned()
                    .collect();
                missing.sort_by(|a, b| a.released.cmp(&b.released));

                (!series.is_empty() && series.len() + missing.len() > 1).then(|| KnownUniverse {
                    name: universe.name.clone(),
                    series,
                    missing,
                })
            })
            .collect()
    }
}

impl Universe {
    fn has(&self, title: &str, year: Option<u16>) -> bool {
        year.is_some_and(|year| self.series.iter().any(|one| one.is(title, year)))
    }
}

impl UniverseSeries {
    /// Reads `2015 High Tide | Tide: High`.
    fn from_line(line: &str) -> Option<Self> {
        let (year, names) = line.trim().split_once(' ')?;
        Some(Self {
            year: year.parse().ok()?,
            names: names
                .split('|')
                .map(|name| name.trim().to_owned())
                .collect(),
        })
    }

    /// The number of this series, if it is one of these answers of the catalog.
    #[must_use]
    pub fn find(&self, answers: &[Candidate]) -> Option<u32> {
        answers
            .iter()
            .filter(|answer| {
                answer.year.is_some_and(|year| {
                    self.is(&answer.title, year) || self.is(&answer.original_title, year)
                })
            })
            .max_by_key(|answer| answer.votes)
            .map(|answer| answer.id)
    }

    fn is(&self, title: &str, year: u16) -> bool {
        self.year == year && self.names.iter().any(|name| is_same_title(name, title))
    }
}
