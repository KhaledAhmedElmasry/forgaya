use std::collections::BTreeSet;

use forgaya_core::{SameTitles, TitleKey};

use super::ProgressStore;
use crate::StoreError;

/// Takes a title out of Continue watching until it is played again. What was watched and
/// the minutes stay. `now` is in seconds since 1970.
///
/// It counts for all names that something of it was watched under, so it stays right if
/// they turn out to be two titles.
pub fn put_away(
    store: &mut dyn ProgressStore,
    same: &SameTitles,
    title: &TitleKey,
    now: i64,
) -> Result<(), StoreError> {
    let shown = same.shown_as(title);
    let mut names: BTreeSet<_> = store
        .progress()?
        .videos
        .into_keys()
        .map(|video| video.title)
        .filter(|name| same.shown_as(name) == shown)
        .collect();
    names.insert(shown.clone());

    let names: Vec<_> = names.into_iter().collect();
    store.put_away(&names, now)
}
