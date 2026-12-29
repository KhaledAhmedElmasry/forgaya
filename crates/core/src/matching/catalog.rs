use std::collections::HashMap;

use super::TitleKey;

/// What a catalog, such as TMDB, says about one title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogTitle {
    pub id: u32,
    pub title: String,
    pub year: Option<u16>,
    /// The name of its poster in the catalog.
    pub poster: Option<String>,
    /// The set a movie belongs to.
    pub collection: Option<u32>,
    /// What it is about, in a few sentences.
    pub overview: Option<String>,
    /// The name of its wide picture in the catalog.
    pub backdrop: Option<String>,
    /// How long a movie is.
    pub minutes: Option<u16>,
    /// The year a series ended. It is `None` while it goes on, and for a movie.
    pub last_year: Option<u16>,
}

/// What the catalog says about one episode.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogEpisode {
    pub season: u16,
    pub number: u16,
    pub title: Option<String>,
    pub overview: Option<String>,
    /// The name of its picture in the catalog.
    pub still: Option<String>,
    pub minutes: Option<u16>,
}

/// One episode in the list of all episodes of a series, whether the viewer has it or not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GuideEpisode {
    pub season: u16,
    pub number: u16,
    pub title: Option<String>,
    /// A date such as `2011-07-12`. An episode without one is only planned.
    pub released: Option<String>,
}

/// A set of movies, as the catalog knows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Collection {
    pub id: u32,
    pub name: String,
    pub poster: Option<String>,
    pub parts: Vec<CollectionPart>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollectionPart {
    pub id: u32,
    pub title: String,
    /// A date such as `2011-07-12`. A part without one is only planned.
    pub released: Option<String>,
    pub poster: Option<String>,
}

/// How far the match of a title has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MatchState {
    /// The catalog was not asked yet.
    #[default]
    Waiting,
    /// The rules found exactly one title that fits.
    Sure,
    /// The viewer chose it. The rules never change this.
    Picked,
    /// Several titles could be it, so the viewer has to say.
    Unsure,
    NotFound,
    /// The viewer wants the name of the file to stay.
    Kept,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnownTitle {
    pub state: MatchState,
    pub about: Option<CatalogTitle>,
}

/// Everything the catalog has said so far.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Knowledge {
    pub titles: HashMap<TitleKey, KnownTitle>,
    pub collections: HashMap<u32, Collection>,
    /// The episodes of a series, by the number of the series in the catalog.
    pub episodes: HashMap<u32, Vec<CatalogEpisode>>,
    /// All episodes of a series, by the number of the series in the catalog.
    pub guides: HashMap<u32, Vec<GuideEpisode>>,
    /// The series that the catalog has of each story world, by the name of the world.
    pub universes: HashMap<String, Vec<CollectionPart>>,
}

impl Knowledge {
    /// A title that was never asked about is waiting.
    #[must_use]
    pub fn about(&self, key: &TitleKey) -> KnownTitle {
        self.titles.get(key).cloned().unwrap_or_default()
    }

    /// The title of the catalog, if the rules are sure of it or the viewer picked it.
    #[must_use]
    pub fn matched(&self, key: &TitleKey) -> Option<&CatalogTitle> {
        let known = self.titles.get(key)?;
        let is_matched = matches!(known.state, MatchState::Sure | MatchState::Picked);

        known.about.as_ref().filter(|_| is_matched)
    }
}

impl KnownTitle {
    /// Nothing about it can still change by itself or by an answer of the viewer.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.about.is_some() || self.state == MatchState::Kept
    }
}

impl CollectionPart {
    pub(crate) fn is_out(&self, today: &str) -> bool {
        is_out(self.released.as_deref(), today)
    }

    #[must_use]
    pub fn year(&self) -> Option<u16> {
        self.released.as_deref()?.get(..4)?.parse().ok()
    }
}

impl GuideEpisode {
    pub(crate) fn is_out(&self, today: &str) -> bool {
        is_out(self.released.as_deref(), today)
    }
}

fn is_out(released: Option<&str>, today: &str) -> bool {
    released.is_some_and(|date| !date.is_empty() && date <= today)
}

/// A poster is called something like `/pB8BM7pdSp6B6Ih7QZ4DrQ3PmJK.jpg`. The name is used in
/// an address and for a file, so nothing else gets through.
#[must_use]
pub fn is_poster_name(name: &str) -> bool {
    name.strip_prefix('/')
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(stem, extension)| {
            !stem.is_empty()
                && stem
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                && matches!(extension, "jpg" | "png")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_of_pictures_are_posters() {
        for name in ["/pB8BM7pdSp6B6Ih7QZ4DrQ3PmJK.jpg", "/a-_1.png"] {
            assert!(is_poster_name(name), "{name}");
        }
        for name in [
            "",
            "/",
            "/.jpg",
            "a.jpg",
            "/a.exe",
            "/a/b.jpg",
            "/../a.jpg",
            "/a.jpg?x",
            "/a.b.jpg",
            r"/a\b.jpg",
            "/C:a.jpg",
            "/صورة.jpg",
        ] {
            assert!(!is_poster_name(name), "{name}");
        }
    }
}
