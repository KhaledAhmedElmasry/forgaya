//! Finds the video each subtitle belongs to.

use std::collections::HashMap;

use super::FoundFile;
use super::files::parent;
use crate::names::stem;

/// A video whose place in the library is known. Two videos with the same
/// `place` are versions of the same movie or episode.
pub(super) struct PlacedVideo<'a, P> {
    pub(super) path: &'a str,
    pub(super) place: P,
}

/// Gives each video its subtitles, nearest first, in the order of `videos`.
///
/// `place_of` reads the place of a subtitle from its own path, if it says one.
pub(super) fn assign<'a, P: PartialEq>(
    subtitles: impl Iterator<Item = &'a FoundFile>,
    videos: &[PlacedVideo<P>],
    place_of: impl Fn(&str) -> Option<P>,
) -> Vec<Vec<String>> {
    let mut found: Vec<Vec<String>> = videos.iter().map(|_| Vec::new()).collect();
    let mut below: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_stem: HashMap<String, Vec<usize>> = HashMap::new();

    for (index, video) in videos.iter().enumerate() {
        let mut folder = parent(video.path);
        loop {
            below.entry(folder).or_default().push(index);
            if folder.is_empty() {
                break;
            }
            folder = parent(folder);
        }
        by_stem
            .entry(stem(video.path).to_lowercase())
            .or_default()
            .push(index);
    }

    for subtitle in subtitles {
        let mut folder = parent(&subtitle.path);
        let near = loop {
            match below.get(folder) {
                Some(near) => break near.as_slice(),
                None if folder.is_empty() => break &[],
                None => folder = parent(folder),
            }
        };

        for index in belongs_to(&subtitle.path, near, &by_stem, videos, &place_of) {
            found[index].push(subtitle.path.clone());
        }
    }

    for paths in &mut found {
        paths.sort_by_key(|path| (path.matches('/').count(), path.clone()));
    }
    found
}

fn belongs_to<P: PartialEq>(
    subtitle: &str,
    near: &[usize],
    by_stem: &HashMap<String, Vec<usize>>,
    videos: &[PlacedVideo<P>],
    place_of: &impl Fn(&str) -> Option<P>,
) -> Vec<usize> {
    // `Film.2010.en.srt` belongs to `Film.2010.mkv`.
    let name = stem(subtitle).to_lowercase();
    let mut name = name.as_str();
    loop {
        let same_name: Vec<_> = by_stem
            .get(name)
            .into_iter()
            .flatten()
            .copied()
            .filter(|index| near.contains(index))
            .collect();
        if !same_name.is_empty() {
            return same_name;
        }
        match name.rfind('.') {
            Some(dot) => name = &name[..dot],
            None => break,
        }
    }

    // Any name will do beside a single movie or episode.
    if let [first, rest @ ..] = near
        && rest
            .iter()
            .all(|index| videos[*index].place == videos[*first].place)
    {
        return near.to_vec();
    }

    let Some(place) = place_of(subtitle) else {
        return Vec::new();
    };
    near.iter()
        .copied()
        .filter(|index| videos[*index].place == place)
        .collect()
}
