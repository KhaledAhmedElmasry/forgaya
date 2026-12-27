use std::collections::HashSet;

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
    let titles = Titles::of(library, same);
    let mut names = Vec::new();
    for video in videos {
        let copies = titles.copies(video);
        if copies.is_empty() {
            // Its file is gone by now, but its name still counts.
            names.push(video.clone());
        }
        names.extend(copies.into_iter().map(|(name, _)| name));
    }

    let shown: HashSet<_> = videos.iter().map(|video| same.shown_video(video)).collect();
    let progress = store.progress()?;
    names.extend(
        progress
            .videos
            .into_keys()
            .filter(|known| shown.contains(&same.shown_video(known))),
    );
    names.sort();
    names.dedup();

    store.change_watches(&names, now, &|watch, now| watch.marked(watched, now))
}
