//! What is missing from a series: the episodes that are out and that no file has.

use std::collections::{BTreeMap, HashSet};

use crate::matching::{GuideEpisode, Knowledge, TitleWords};
use crate::{Library, Series, TitleKey};

/// The specials. Few people look for them, and catalogs do not agree on them.
const SPECIALS: u16 = 0;

/// Episodes of one season that the viewer does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingSeason {
    pub number: u16,
    /// The viewer has nothing of this season.
    pub is_whole: bool,
    /// In their order, and never empty.
    pub episodes: Vec<GuideEpisode>,
}

/// Knows what is missing from each series of a library.
///
/// Nothing is called missing while it could be there: while a video in the folder of the
/// series is unclear, or while another series that waits for its match could be the same.
pub struct MissingEpisodes<'a> {
    knowledge: &'a Knowledge,
    /// A date such as `2011-07-12`.
    today: &'a str,
    /// The folders with a video that no rule could place.
    unclear: HashSet<&'a str>,
    /// The names of the series that the catalog was not asked about, or that wait for the
    /// viewer.
    unsettled: Vec<TitleWords>,
}

impl<'a> MissingEpisodes<'a> {
    #[must_use]
    pub fn of(library: &'a Library, knowledge: &'a Knowledge, today: &'a str) -> Self {
        Self {
            knowledge,
            today,
            unclear: library
                .unclear
                .iter()
                .filter_map(|unclear| folder_of(&unclear.path))
                .collect(),
            unsettled: library
                .series
                .iter()
                .filter(|series| !knowledge.about(&TitleKey::from(*series)).is_settled())
                .map(|series| TitleWords::of(&series.title))
                .collect(),
        }
    }

    #[must_use]
    pub fn in_series(&self, series: &Series) -> Vec<MissingSeason> {
        let guide = self
            .knowledge
            .matched(&TitleKey::from(series))
            .and_then(|about| Some((about, self.knowledge.guides.get(&about.id)?)));
        let Some((about, guide)) = guide else {
            return Vec::new();
        };
        if self.may_be_there(series, &about.title) || has_other_numbers(series, guide) {
            return Vec::new();
        }

        let mut seasons: BTreeMap<u16, Vec<_>> = BTreeMap::new();
        for episode in guide {
            if episode.season != SPECIALS && episode.is_out(self.today) && !has(series, episode) {
                let missing = seasons.entry(episode.season).or_default();
                missing.push(episode.clone());
            }
        }
        seasons
            .into_iter()
            .map(|(number, mut episodes)| {
                episodes.sort_by_key(|episode| episode.number);
                MissingSeason {
                    number,
                    is_whole: series.seasons.iter().all(|season| season.number != number),
                    episodes,
                }
            })
            .collect()
    }

    fn may_be_there(&self, series: &Series, title: &str) -> bool {
        let name = TitleWords::of(title);
        self.unsettled.iter().any(|other| other.mention(&name))
            || series
                .seasons
                .iter()
                .flat_map(|season| &season.episodes)
                .flat_map(|episode| &episode.versions)
                .filter_map(|file| folder_of(&file.path))
                .any(|folder| self.unclear.contains(folder))
    }
}

/// The folder of a series: the first part of a path.
fn folder_of(path: &str) -> Option<&str> {
    path.split_once('/').map(|(folder, _)| folder)
}

/// A season that is there only as zips can hold any episode.
fn has(series: &Series, wanted: &GuideEpisode) -> bool {
    series
        .seasons
        .iter()
        .filter(|season| season.number == wanted.season)
        .any(|season| {
            !season.zips.is_empty()
                || season
                    .episodes
                    .iter()
                    .any(|file| (file.first..=file.last).contains(&wanted.number))
        })
}

/// Whether the files are numbered in another way than the catalog does it, because there
/// is an episode that the catalog does not have.
fn has_other_numbers(series: &Series, guide: &[GuideEpisode]) -> bool {
    let known: HashSet<_> = guide
        .iter()
        .map(|episode| (episode.season, episode.number))
        .collect();
    series
        .seasons
        .iter()
        .filter(|season| season.number != SPECIALS)
        .flat_map(|season| {
            season
                .episodes
                .iter()
                .map(|file| (season.number, file.first))
        })
        .any(|place| !known.contains(&place))
}
