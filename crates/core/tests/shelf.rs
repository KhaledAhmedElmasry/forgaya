//! Movies, sets and the parts that are missing from them, with made-up titles.

use forgaya_core::{
    CatalogTitle, Collection, CollectionPart, Knowledge, KnownMovie, KnownTitle, MatchState, Movie,
    MovieCard, TitleKey, arrange_movies,
};

const TODAY: &str = "2026-12-27";
const LANTERN: u32 = 70;
const FERRY: u32 = 80;

/// A shelf that is being filled: files, and what the catalog says about them.
#[derive(Default)]
struct Shelf {
    movies: Vec<Movie>,
    knowledge: Knowledge,
}

impl Shelf {
    fn with(collections: Vec<Collection>) -> Self {
        Self {
            knowledge: Knowledge {
                collections: collections.into_iter().map(|c| (c.id, c)).collect(),
                ..Knowledge::default()
            },
            ..Self::default()
        }
    }

    /// A movie that the catalog was not asked about.
    fn file(mut self, folder: Option<&str>, title: &str, year: u16) -> Self {
        self.movies.push(Movie {
            title: title.to_owned(),
            year: Some(year),
            collection: folder.map(str::to_owned),
            versions: Vec::new(),
        });
        self
    }

    fn state(mut self, state: MatchState) -> Self {
        let key = TitleKey::from(self.movies.last().unwrap());
        self.knowledge
            .titles
            .insert(key, KnownTitle { state, about: None });
        self
    }

    fn matched(mut self, id: u32, collection: Option<u32>) -> Self {
        let movie = self.movies.last().unwrap();
        let about = CatalogTitle {
            id,
            title: movie.title.clone(),
            year: movie.year,
            poster: None,
            collection,
            ..CatalogTitle::default()
        };
        self.knowledge.titles.insert(
            movie.into(),
            KnownTitle {
                state: MatchState::Sure,
                about: Some(about),
            },
        );
        self
    }

    /// Each card as a line: `Lantern: Lantern, Lantern II / missing Lantern III`.
    fn cards(self) -> Vec<String> {
        arrange_movies(self.movies, &self.knowledge, TODAY)
            .iter()
            .map(|card| match card {
                MovieCard::Movie(movie) => movie.title().to_owned(),
                MovieCard::Set(set) => {
                    let movies: Vec<_> = set.movies.iter().map(KnownMovie::title).collect();
                    let missing: Vec<_> = set.missing.iter().map(|p| p.title.as_str()).collect();
                    let line = format!("{}: {}", set.name, movies.join(", "));
                    if missing.is_empty() {
                        line
                    } else {
                        format!("{line} / missing {}", missing.join(", "))
                    }
                }
            })
            .collect()
    }
}

fn collection(id: u32, name: &str, parts: &[(u32, &str, &str)]) -> Collection {
    Collection {
        id,
        name: name.to_owned(),
        poster: None,
        parts: parts
            .iter()
            .map(|(id, title, released)| CollectionPart {
                id: *id,
                title: (*title).to_owned(),
                released: (!released.is_empty()).then(|| (*released).to_owned()),
                poster: None,
            })
            .collect(),
    }
}

fn lantern() -> Collection {
    collection(
        LANTERN,
        "Lantern Collection",
        &[
            (3, "Lantern III", "2007-03-01"),
            (1, "Lantern", "2001-03-01"),
            (2, "Lantern II", "2004-03-01"),
        ],
    )
}

#[test]
fn without_the_catalog_a_folder_of_movies_is_a_set() {
    let cards = Shelf::default()
        .file(Some("Lantern"), "Lantern", 2001)
        .file(Some("Lantern"), "Lantern II", 2004)
        .file(None, "Copper Tide", 1999)
        .cards();

    assert_eq!(cards, ["Copper Tide", "Lantern: Lantern, Lantern II"]);
}

#[test]
fn a_set_shows_the_parts_that_are_missing_from_it() {
    let cards = Shelf::with(vec![lantern()])
        .file(Some("Lantern films"), "Lantern III", 2007)
        .matched(3, Some(LANTERN))
        .file(Some("Lantern films"), "Lantern", 2001)
        .matched(1, Some(LANTERN))
        .cards();

    assert_eq!(
        cards,
        ["Lantern: Lantern, Lantern III / missing Lantern II"]
    );
}

#[test]
fn movies_of_a_set_come_together_from_different_folders() {
    let cards = Shelf::with(vec![lantern()])
        .file(None, "Lantern", 2001)
        .matched(1, Some(LANTERN))
        .file(None, "Lantern II", 2004)
        .matched(2, Some(LANTERN))
        .file(None, "Lantern III", 2007)
        .matched(3, Some(LANTERN))
        .cards();

    assert_eq!(cards, ["Lantern: Lantern, Lantern II, Lantern III"]);
}

// The owner decided this on 27 December 2026.
#[test]
fn one_movie_of_a_set_is_a_set_with_missing_parts() {
    let cards = Shelf::with(vec![lantern()])
        .file(None, "Lantern II", 2004)
        .matched(2, Some(LANTERN))
        .cards();

    assert_eq!(
        cards,
        ["Lantern: Lantern II / missing Lantern, Lantern III"]
    );
}

#[test]
fn parts_that_are_not_out_yet_do_not_count() {
    let mut lantern = lantern();
    lantern.parts.push(CollectionPart {
        id: 4,
        title: "Lantern IV".to_owned(),
        released: Some("2026-12-28".to_owned()),
        poster: None,
    });
    lantern.parts.push(CollectionPart {
        id: 5,
        title: "Lantern V".to_owned(),
        ..CollectionPart::default()
    });
    let cards = Shelf::with(vec![lantern])
        .file(None, "Lantern II", 2004)
        .matched(2, Some(LANTERN))
        .cards();

    assert_eq!(
        cards,
        ["Lantern: Lantern II / missing Lantern, Lantern III"]
    );
}

#[test]
fn a_set_with_only_one_part_out_is_just_a_movie() {
    let ferry = collection(
        FERRY,
        "The Long Ferry Collection",
        &[
            (8, "The Long Ferry", "2019-01-01"),
            (9, "The Long Ferry 2", "2027-06-01"),
        ],
    );
    let cards = Shelf::with(vec![ferry])
        .file(None, "The Long Ferry", 2019)
        .matched(8, Some(FERRY))
        .cards();

    assert_eq!(cards, ["The Long Ferry"]);
}

#[test]
fn a_special_in_the_folder_of_a_set_stays_in_the_set() {
    let cards = Shelf::with(vec![lantern()])
        .file(Some("Lantern"), "Lantern", 2001)
        .matched(1, Some(LANTERN))
        .file(Some("Lantern"), "Ten Years of Light", 2011)
        .matched(50, None)
        .cards();

    assert_eq!(
        cards,
        ["Lantern: Lantern, Ten Years of Light / missing Lantern II, Lantern III"]
    );
}

#[test]
fn a_folder_of_different_movies_is_not_a_set() {
    let cards = Shelf::with(vec![lantern()])
        .file(Some("Comedy"), "Lantern", 2001)
        .matched(1, Some(LANTERN))
        .file(Some("Comedy"), "Copper Tide", 1999)
        .matched(20, None)
        .file(Some("Comedy"), "Lantern Special", 2009)
        .matched(21, None)
        .file(Some("Drama"), "Quiet Engines", 1987)
        .matched(22, None)
        .file(Some("Drama"), "Twelve Violins", 1995)
        .matched(23, None)
        .cards();

    assert_eq!(
        cards,
        [
            "Copper Tide",
            "Lantern: Lantern, Lantern Special / missing Lantern II, Lantern III",
            "Quiet Engines",
            "Twelve Violins",
        ]
    );
}

// The catalog can not say anything about home videos, so the folder decides.
#[test]
fn a_folder_the_catalog_does_not_know_stays_a_set() {
    let cards = Shelf::default()
        .file(Some("Holidays"), "Beach", 2015)
        .state(MatchState::Kept)
        .file(Some("Holidays"), "Snow", 2016)
        .state(MatchState::NotFound)
        .cards();

    assert_eq!(cards, ["Holidays: Beach, Snow"]);
}

#[test]
fn nothing_is_called_missing_while_a_movie_of_the_set_is_unsure() {
    let cards = Shelf::with(vec![lantern()])
        .file(Some("Lantern"), "Lantern", 2001)
        .matched(1, Some(LANTERN))
        .file(Some("Lantern"), "Lantern Two", 2004)
        .state(MatchState::Unsure)
        .cards();

    assert_eq!(cards, ["Lantern: Lantern, Lantern Two"]);
}

#[test]
fn a_file_elsewhere_that_may_be_the_missing_part_keeps_it_from_being_missing() {
    let shelf = |unsure: &str| {
        Shelf::with(vec![lantern()])
            .file(None, "Lantern", 2001)
            .matched(1, Some(LANTERN))
            .file(None, unsure, 2004)
            .state(MatchState::Unsure)
    };

    assert_eq!(shelf("Lantern 2").cards(), ["Lantern", "Lantern 2"]);
    assert_eq!(
        shelf("Paper Boats").cards()[0],
        "Lantern: Lantern / missing Lantern II, Lantern III"
    );
}

// The viewer has that part. They only want the name of its file.
#[test]
fn a_part_whose_file_name_is_kept_is_not_missing() {
    let shelf = |kept: &str, year| {
        Shelf::with(vec![lantern()])
            .file(None, "Lantern", 2001)
            .matched(1, Some(LANTERN))
            .file(None, kept, year)
            .state(MatchState::Kept)
            .cards()
    };

    assert_eq!(
        shelf("Lantern 2", 2004),
        ["Lantern: Lantern / missing Lantern III", "Lantern 2"]
    );
    // A film of another year is not that part.
    assert_eq!(
        shelf("Lantern 2", 2015)[0],
        "Lantern: Lantern / missing Lantern II, Lantern III"
    );
}

#[test]
fn a_file_that_leaves_out_a_word_of_the_set_may_still_be_the_missing_part() {
    let ferry = collection(
        FERRY,
        "The Long Ferry Collection",
        &[
            (8, "The Long Ferry", "2009-01-01"),
            (9, "Long Ferry Returns: Home", "2012-06-01"),
            (10, "The Last Harbor", "2015-06-01"),
        ],
    );
    let shelf = |unsure: &str, year| {
        Shelf::with(vec![ferry.clone()])
            .file(None, "The Long Ferry", 2009)
            .matched(8, Some(FERRY))
            .file(None, unsure, year)
            .state(MatchState::Unsure)
            .cards()
    };

    assert_eq!(
        shelf("Long Ferry Returns", 2012)[1],
        "The Long Ferry: The Long Ferry / missing The Last Harbor"
    );
    assert_eq!(
        shelf("Last Harbor", 2015)[1],
        "The Long Ferry: The Long Ferry / missing Long Ferry Returns: Home"
    );
}
