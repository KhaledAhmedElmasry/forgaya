use std::collections::{BTreeSet, HashMap};

use forgaya_core::{
    Episode, EpisodePlace, Library, Movie, SameTitles, Series, TitleKey, VideoFile, VideoKey,
};

/// Finds the files behind what the screens show. Files with different names can be
/// shown as one title, but what was watched is saved under the name of each file.
pub(crate) struct Titles<'a> {
    same: &'a SameTitles,
    movies: HashMap<TitleKey, Vec<&'a Movie>>,
    series: HashMap<TitleKey, Vec<&'a Series>>,
}

impl<'a> Titles<'a> {
    /// `library` is as the folders are, before titles that are the same are joined.
    pub(crate) fn of(library: &'a Library, same: &'a SameTitles) -> Self {
        Self {
            same,
            movies: by_title(&library.movies, same),
            series: by_title(&library.series, same),
        }
    }

    /// The copies of a video, each with the name that it is saved under.
    pub(crate) fn copies(&self, video: &VideoKey) -> Vec<(VideoKey, &'a VideoFile)> {
        let shown = self.same.shown_as(&video.title);
        let named = |title: TitleKey, files: Vec<&'a VideoFile>| {
            let key = VideoKey {
                title,
                episode: video.episode,
            };
            files.into_iter().map(move |file| (key.clone(), file))
        };

        match video.episode {
            None => self
                .movies
                .get(shown)
                .into_iter()
                .flatten()
                .flat_map(|movie| named((*movie).into(), movie.versions.iter().collect()))
                .collect(),
            Some(place) => self
                .series
                .get(shown)
                .into_iter()
                .flatten()
                .flat_map(|series| {
                    let files = episodes(series, place).flat_map(|episode| &episode.versions);
                    named((*series).into(), files.collect())
                })
                .collect(),
        }
    }
}

impl Titles<'_> {
    /// Whether there is a file of a title that is shown under this name.
    pub(crate) fn has(&self, shown: &TitleKey) -> bool {
        self.movies.contains_key(shown) || self.series.contains_key(shown)
    }

    /// The names that a change of this video has to go to, so it stays right if they turn
    /// out to be two titles. `known` are the names that something is saved under.
    pub(crate) fn names(
        &self,
        video: &VideoKey,
        known: impl IntoIterator<Item = VideoKey>,
    ) -> BTreeSet<VideoKey> {
        let copies = self.copies(video).into_iter();
        let mut names: BTreeSet<_> = copies.map(|(name, _)| name).collect();
        if names.is_empty() {
            // Its file is gone or was never here, but its name still counts.
            names.insert(video.clone());
        }
        names.extend(known);
        names
    }
}

fn by_title<'a, T>(titles: &'a [T], same: &SameTitles) -> HashMap<TitleKey, Vec<&'a T>>
where
    TitleKey: From<&'a T>,
{
    let mut found: HashMap<TitleKey, Vec<&T>> = HashMap::new();
    for title in titles {
        let shown = same.shown_as(&title.into()).clone();
        found.entry(shown).or_default().push(title);
    }
    found
}

/// More than one file can begin with the same episode, such as `E01` and `E01-E02`.
fn episodes(series: &Series, place: EpisodePlace) -> impl Iterator<Item = &Episode> {
    series
        .seasons
        .iter()
        .filter(move |season| season.number == place.season)
        .flat_map(|season| &season.episodes)
        .filter(move |episode| episode.first == place.episode)
}
