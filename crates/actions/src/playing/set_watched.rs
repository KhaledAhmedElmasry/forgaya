use std::collections::{BTreeSet, HashMap};

use forgaya_core::{Library, SameTitles, VideoKey};

use super::ProgressStore;
use super::titles::Titles;
use crate::StoreError;

/// Marks videos as watched or not, by hand. `now` is in seconds since 1970.
///
/// When files with different names are shown as one title, it counts for each of them,
/// so it stays right if they turn out to be two. It counts for names that are gone too.
pub fn set_watched(
    store: &mut dyn ProgressStore,
    library: &Library,
    same: &SameTitles,
    videos: &[VideoKey],
    watched: bool,
    now: i64,
) -> Result<(), StoreError> {
    let mut known: HashMap<VideoKey, Vec<VideoKey>> = HashMap::new();
    for name in store.progress()?.videos.into_keys() {
        known.entry(same.shown_video(&name)).or_default().push(name);
    }
    let titles = Titles::of(library, same);
    let names: BTreeSet<_> = videos
        .iter()
        .flat_map(|video| {
            let known = known.remove(&same.shown_video(video));
            titles.names(video, known.unwrap_or_default())
        })
        .collect();
    let names: Vec<_> = names.into_iter().collect();

    store.change_watches(&names, now, &|watch, now| watch.marked(watched, now))
}
