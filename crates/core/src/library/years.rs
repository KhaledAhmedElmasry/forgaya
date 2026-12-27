use std::collections::{BTreeSet, HashMap};

use crate::names::{Title, key};

/// Tells titles with the same name apart by their year.
///
/// A name without a year joins the only year there is. With a remake in the
/// folder too, it stays on its own, because either one would be a guess.
#[derive(Default)]
pub(super) struct Years(HashMap<String, BTreeSet<u16>>);

impl Years {
    pub(super) fn of<'a>(titles: impl IntoIterator<Item = &'a Title>) -> Self {
        let mut years = Self::default();
        for title in titles {
            let known = years.0.entry(key(&title.name)).or_default();
            known.extend(title.year);
        }
        years
    }

    /// The same for two names of one title, and different for a remake.
    pub(super) fn identity(&self, title: &Title) -> (String, Option<u16>) {
        let key = key(&title.name);
        let only_year = self
            .0
            .get(&key)
            .filter(|years| years.len() == 1)
            .and_then(|years| years.first().copied());

        (key, title.year.or(only_year))
    }
}
