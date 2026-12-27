use std::collections::HashMap;

use forgaya_core::{
    Episode, EpisodePlace, Library, Movie, SameTitles, Series, TitleKey, VideoFile, VideoKey,
};

/// Finds the files behind what the screens show. Files with different names can be
/// shown as one title, but what was watched is saved under the name of each file.
pub(super) struct Titles<'a> {
    same: &'a SameTitles,
    movies: HashMap<TitleKey, Vec<&'a Movie>>,
    series: HashMap<TitleKey, Vec<&'a Series>>,
}

impl<'a> Titles<'a> {
    /// `library` is as the folders are, before titles that are the same are joined.
    pub(super) fn of(library: &'a Library, same: &'a SameTitles) -> Self {
        Self {
            same,
            movies: by_title(&library.movies, same),
            series: by_title(&library.series, same),
        }
    }

    /// The copies of a video, each with the name that it is saved under.
    pub(super) fn copies(&self, video: &VideoKey) -> Vec<(VideoKey, &'a VideoFile)> {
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
