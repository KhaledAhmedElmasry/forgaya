//! Puts movies on the shelf: one card for a movie, and one for a whole set.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::matching::{Collection, CollectionPart, Knowledge, KnownTitle, TitleWords};
use crate::{Movie, TitleKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MovieCard {
    Movie(KnownMovie),
    Set(MovieSet),
}

/// A movie of the viewer, with what the catalog says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownMovie {
    pub movie: Movie,
    pub known: KnownTitle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovieSet {
    /// Set when the catalog knows this set, and not only the viewer's folder.
    pub collection: Option<u32>,
    pub name: String,
    pub poster: Option<String>,
    /// Oldest first.
    pub movies: Vec<KnownMovie>,
    /// The parts that are out and that the viewer does not have, oldest first.
    ///
    /// It stays empty while a movie that could be one of them waits for its match,
    /// and leaves out a part that a file without a match is named after.
    pub missing: Vec<CollectionPart>,
}

/// Arranges the movies in cards, sorted by name. `today` is a date such as
/// `2011-07-12`.
#[must_use]
pub fn arrange_movies(movies: Vec<Movie>, knowledge: &Knowledge, today: &str) -> Vec<MovieCard> {
    let collections = &knowledge.collections;
    let movies: Vec<_> = movies
        .into_iter()
        .map(|movie| KnownMovie {
            known: knowledge.about(&TitleKey::from(&movie)),
            movie,
        })
        .collect();
    let owned: HashSet<_> = movies.iter().filter_map(KnownMovie::id).collect();
    let unmatched: Vec<_> = movies.iter().filter_map(Unmatched::of).collect();
    let folders = Folders::of(&movies, collections);

    let mut cards = Vec::new();
    let mut sets: BTreeMap<SetOf, Vec<KnownMovie>> = BTreeMap::new();
    for movie in movies {
        match folders.set_of(&movie) {
            Some(set) => sets.entry(set).or_default().push(movie),
            None => cards.push(MovieCard::Movie(movie)),
        }
    }
    for (set, movies) in sets {
        cards.push(match set {
            SetOf::Collection(id) => {
                let collection = &collections[&id];
                let name = TitleWords::of(base_name(collection));
                let all_known = movies.iter().all(|movie| movie.known.is_settled())
                    && !unmatched
                        .iter()
                        .any(|file| !file.is_settled && file.words.mention(&name));
                known_set(
                    collection,
                    movies,
                    if all_known {
                        missing_parts(collection, &owned, &unmatched, today)
                    } else {
                        Vec::new()
                    },
                )
            }
            SetOf::Folder(name) => set_or_movie(MovieSet {
                collection: None,
                name,
                poster: None,
                movies,
                missing: Vec::new(),
            }),
        });
    }

    cards.sort_by_cached_key(|card| card.name().to_lowercase());
    cards
}

fn known_set(
    collection: &Collection,
    movies: Vec<KnownMovie>,
    missing: Vec<CollectionPart>,
) -> MovieCard {
    set_or_movie(MovieSet {
        collection: Some(collection.id),
        name: base_name(collection).to_owned(),
        poster: collection.poster.clone(),
        movies,
        missing,
    })
}

fn missing_parts(
    collection: &Collection,
    owned: &HashSet<u32>,
    unmatched: &[Unmatched],
    today: &str,
) -> Vec<CollectionPart> {
    let mut missing: Vec<_> = collection
        .parts
        .iter()
        .filter(|part| part.is_out(today) && !owned.contains(&part.id))
        .filter(|part| !may_be_there(part, unmatched))
        .cloned()
        .collect();
    missing.sort_by(|a, b| a.released.cmp(&b.released));
    missing
}

/// A movie or series without a title of the catalog, so only its file says what it is.
pub(crate) struct Unmatched {
    words: TitleWords,
    year: Option<u16>,
    is_settled: bool,
}

impl Unmatched {
    fn of(movie: &KnownMovie) -> Option<Self> {
        movie.known.about.is_none().then(|| Self {
            is_settled: movie.known.is_settled(),
            ..Self::named(movie.title(), movie.year())
        })
    }

    pub(crate) fn named(title: &str, year: Option<u16>) -> Self {
        Self {
            words: TitleWords::of(title),
            year,
            is_settled: false,
        }
    }
}

/// Whether one of the files is named after the part, and of about the same year.
pub(crate) fn may_be_there(part: &CollectionPart, unmatched: &[Unmatched]) -> bool {
    let (words, year) = (TitleWords::of(&part.title), part.year());

    unmatched
        .iter()
        .filter(|file| match (file.year, year) {
            (Some(file), Some(part)) => file.abs_diff(part) <= 1,
            _ => true,
        })
        .any(|file| file.words.mention(&words) || words.mention(&file.words))
}

/// One movie with nothing missing beside it is not a set.
fn set_or_movie(mut set: MovieSet) -> MovieCard {
    if set.movies.len() == 1 && set.missing.is_empty() {
        return MovieCard::Movie(set.movies.remove(0));
    }

    set.movies
        .sort_by_key(|movie| (movie.year().is_none(), movie.year()));
    MovieCard::Set(set)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum SetOf {
    Collection(u32),
    Folder(String),
}

/// What the catalog's sets say about the folders of the viewer.
struct Folders<'a> {
    collections: &'a HashMap<u32, Collection>,
    /// The collections of the movies in each folder that looks like a set.
    found: HashMap<String, Vec<u32>>,
    /// The folders with a movie that the catalog does not know, or not yet.
    unknown: HashSet<String>,
}

impl<'a> Folders<'a> {
    fn of(movies: &[KnownMovie], collections: &'a HashMap<u32, Collection>) -> Self {
        let mut folders = Self {
            collections,
            found: HashMap::new(),
            unknown: HashSet::new(),
        };
        for movie in movies {
            let Some(folder) = &movie.movie.collection else {
                continue;
            };
            let found = folders.found.entry(folder.clone()).or_default();
            found.extend(movie.collection().filter(|id| collections.contains_key(id)));
            if movie.known.about.is_none() {
                folders.unknown.insert(folder.clone());
            }
        }
        folders
    }

    fn set_of(&self, movie: &KnownMovie) -> Option<SetOf> {
        if let Some(id) = movie
            .collection()
            .filter(|id| self.collections.contains_key(id))
        {
            return Some(SetOf::Collection(id));
        }

        let folder = movie.movie.collection.as_ref()?;
        let found = &self.found[folder];
        // The catalog leaves specials out of its sets, but the viewer put this
        // one beside them. A folder such as `Comedy` proves nothing, so the name
        // of the set has to be in the name of the folder or of the movie.
        let (title, words) = (TitleWords::of(movie.title()), TitleWords::of(folder));
        let home = found.iter().find(|id| {
            let name = TitleWords::of(base_name(&self.collections[*id]));
            words.mention(&name) || name.mention(&words) || title.mention(&name)
        });

        match home {
            Some(id) => Some(SetOf::Collection(*id)),
            None if found.is_empty() && self.unknown.contains(folder) => {
                Some(SetOf::Folder(folder.clone()))
            }
            None => None,
        }
    }
}

/// `Lantern Collection` is shown as `Lantern`.
fn base_name(collection: &Collection) -> &str {
    collection
        .name
        .strip_suffix(" Collection")
        .unwrap_or(&collection.name)
}

impl MovieCard {
    fn name(&self) -> &str {
        match self {
            Self::Movie(movie) => movie.title(),
            Self::Set(set) => &set.name,
        }
    }
}

impl KnownMovie {
    fn id(&self) -> Option<u32> {
        self.known.about.as_ref().map(|about| about.id)
    }

    fn collection(&self) -> Option<u32> {
        self.known.about.as_ref().and_then(|about| about.collection)
    }

    /// The name in the catalog, or the one read from the file.
    #[must_use]
    pub fn title(&self) -> &str {
        self.known
            .about
            .as_ref()
            .map_or(&self.movie.title, |about| &about.title)
    }

    #[must_use]
    pub fn year(&self) -> Option<u16> {
        self.known
            .about
            .as_ref()
            .and_then(|about| about.year)
            .or(self.movie.year)
    }
}
