//! Movies, sets and the parts that are missing from them, with made-up titles.

use forgaya_core::{
    CatalogTitle, Collection, CollectionPart, Episode, Knowledge, KnownMovie, KnownTitle, Library,
    MatchState, Movie, MovieCard, Progress, SameTitles, Season, Series, TitleKey, TitleKind,
    VideoFile, VideoKey, Watch, arrange_movies, join_same_titles,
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

/// A library, and what the catalog says about its titles.
#[derive(Default)]
struct Files {
    library: Library,
    knowledge: Knowledge,
}

impl Files {
    fn movie(mut self, title: &str, paths: &[&str], state: MatchState, id: u32) -> Self {
        let movie = Movie {
            title: title.to_owned(),
            year: None,
            collection: None,
            versions: versions(paths),
        };
        self.know(TitleKey::from(&movie), state, id);
        self.library.movies.push(movie);
        self
    }

    /// `seasons` are a number, the first episode of each file, and the zips.
    fn series(mut self, title: &str, seasons: &[(u16, &[u16], &[&str])], id: u32) -> Self {
        let series = Series {
            title: title.to_owned(),
            year: None,
            seasons: seasons
                .iter()
                .map(|(number, episodes, zips)| Season {
                    number: *number,
                    episodes: episodes
                        .iter()
                        .map(|episode| Episode {
                            first: *episode,
                            last: *episode,
                            versions: versions(&[&format!("{title}/{number}/{episode}.mkv")]),
                        })
                        .collect(),
                    zips: zips.iter().map(|zip| (*zip).to_owned()).collect(),
                })
                .collect(),
        };
        self.know(TitleKey::from(&series), MatchState::Sure, id);
        self.library.series.push(series);
        self
    }

    fn know(&mut self, key: TitleKey, state: MatchState, id: u32) {
        let about = Some(CatalogTitle {
            id,
            ..CatalogTitle::default()
        });
        self.knowledge
            .titles
            .insert(key, KnownTitle { state, about });
    }

    fn join(self) -> (Library, SameTitles) {
        join_same_titles(self.library, &self.knowledge, &Progress::default())
    }
}

fn versions(paths: &[&str]) -> Vec<VideoFile> {
    paths
        .iter()
        .map(|path| VideoFile {
            path: (*path).to_owned(),
            size: 1,
            modified: 0,
            subtitles: Vec::new(),
        })
        .collect()
}

fn paths(versions: &[VideoFile]) -> Vec<&str> {
    versions.iter().map(|file| file.path.as_str()).collect()
}

fn movie_key(title: &str) -> TitleKey {
    TitleKey::new(TitleKind::Movie, title, None)
}

#[test]
fn files_of_one_title_with_different_names_are_one_movie_with_their_copies() {
    let (library, same) = Files::default()
        .movie("Paper Boats", &["a.mkv", "b.mkv"], MatchState::Sure, 5)
        .movie("Quiet Engines", &["c.mkv"], MatchState::Sure, 6)
        .movie("The Paper Boats", &["d.mkv"], MatchState::Sure, 5)
        .join();

    let movies: Vec<_> = library
        .movies
        .iter()
        .map(|movie| (movie.title.as_str(), paths(&movie.versions)))
        .collect();
    assert_eq!(
        movies,
        [
            ("Paper Boats", vec!["a.mkv", "b.mkv", "d.mkv"]),
            ("Quiet Engines", vec!["c.mkv"]),
        ]
    );
    for name in ["The Paper Boats", "Paper Boats"] {
        assert_eq!(
            same.shown_as(&movie_key(name)),
            &movie_key("Paper Boats"),
            "{name}"
        );
    }
}

#[test]
fn titles_that_are_unsure_or_keep_their_name_are_never_joined() {
    for state in [
        MatchState::Unsure,
        MatchState::Kept,
        MatchState::Waiting,
        MatchState::NotFound,
    ] {
        let (library, _) = Files::default()
            .movie("Paper Boats", &["a.mkv"], MatchState::Sure, 5)
            .movie("The Paper Boats", &["b.mkv"], state, 5)
            .join();

        assert_eq!(library.movies.len(), 2, "{state:?}");
    }
}

// The viewer can then correct the match that the rules made, and not their own.
#[test]
fn a_joined_movie_goes_by_the_file_that_the_rules_matched() {
    let (library, _) = Files::default()
        .movie("Paper Boats", &["a.mkv"], MatchState::Picked, 5)
        .movie("The Paper Boats", &["b.mkv"], MatchState::Sure, 5)
        .join();

    assert_eq!(library.movies[0].title, "The Paper Boats");
    assert_eq!(paths(&library.movies[0].versions), ["b.mkv", "a.mkv"]);
}

#[test]
fn a_movie_and_a_series_with_one_number_are_two_titles() {
    let (library, _) = Files::default()
        .movie("Tide", &["a.mkv"], MatchState::Sure, 5)
        .series("Tide", &[(1, &[1], &[])], 5)
        .join();

    assert_eq!((library.movies.len(), library.series.len()), (1, 1));
}

#[test]
fn a_series_in_two_folders_is_one_series_with_all_its_seasons() {
    let (library, same) = Files::default()
        .series("Tide", &[(1, &[1, 3], &[]), (2, &[], &["2.zip"])], 5)
        .series("Tide Again", &[(1, &[1, 2], &[]), (2, &[1], &[])], 5)
        .join();

    let [tide] = &library.series[..] else {
        panic!("{:?}", library.series);
    };
    let episodes: Vec<_> = tide
        .seasons
        .iter()
        .flat_map(|season| {
            let number = season.number;
            season
                .episodes
                .iter()
                .map(move |episode| (number, episode.first, paths(&episode.versions)))
        })
        .collect();
    assert_eq!(
        episodes,
        [
            (1, 1, vec!["Tide/1/1.mkv", "Tide Again/1/1.mkv"]),
            (1, 2, vec!["Tide Again/1/2.mkv"]),
            (1, 3, vec!["Tide/1/3.mkv"]),
            (2, 1, vec!["Tide Again/2/1.mkv"]),
        ]
    );
    // The season is there as videos now, so its zip is only a copy.
    assert_eq!(tide.seasons[1].zips, Vec::<String>::new());
    let key = |title| TitleKey::new(TitleKind::Series, title, None);
    assert_eq!(same.shown_as(&key("Tide Again")), &key("Tide"));
}

#[test]
fn what_was_watched_of_each_file_counts_for_the_joined_movie() {
    let (_, same) = Files::default()
        .movie("Paper Boats", &["a.mkv"], MatchState::Sure, 5)
        .movie("The Paper Boats", &["b.mkv"], MatchState::Sure, 5)
        .join();
    let video = |title| VideoKey {
        title: movie_key(title),
        episode: None,
    };
    let older = Watch {
        watched: true,
        version: Some("a.mkv".to_owned()),
        changed_at: 1000,
        ..Watch::default()
    };
    let newer = Watch {
        watched: false,
        version: Some("b.mkv".to_owned()),
        changed_at: 2000,
        ..Watch::default()
    };

    for (first, second) in [(&older, &newer), (&newer, &older)] {
        let progress = Progress {
            videos: [
                (video("Paper Boats"), first.clone()),
                (video("The Paper Boats"), second.clone()),
                (video("Quiet Engines"), older.clone()),
            ]
            .into(),
            put_away: [(movie_key("The Paper Boats"), 2500)].into(),
        }
        .joined(&same);

        let expected = Watch {
            watched: true,
            ..newer.clone()
        };
        assert_eq!(progress.about(&video("Paper Boats")), expected);
        assert_eq!(progress.about(&video("Quiet Engines")), older);
        assert!(progress.is_put_away(&movie_key("Paper Boats")));
    }
}

/// The title that is shown for each name that something was watched under.
fn shown_for(files: Files, watched: &[(&str, Option<u16>)]) -> Vec<(String, Option<u16>)> {
    let keys = watched
        .iter()
        .map(|(title, year)| TitleKey::new(TitleKind::Movie, title, *year));
    let progress = Progress {
        videos: keys
            .clone()
            .map(|title| {
                (
                    VideoKey {
                        title,
                        episode: None,
                    },
                    Watch::default(),
                )
            })
            .collect(),
        ..Progress::default()
    };
    let (_, same) = join_same_titles(files.library, &files.knowledge, &progress);
    keys.map(|key| same.shown_as(&key).clone())
        .map(|key| (key.name, key.year))
        .collect()
}

fn boats(year: Option<u16>) -> Movie {
    Movie {
        title: "Boats".to_owned(),
        year,
        collection: None,
        versions: versions(&["Boats.mkv"]),
    }
}

fn files_of(movies: Vec<Movie>) -> Files {
    let mut files = Files::default();
    files.library.movies = movies;
    files
}

#[test]
fn a_name_that_got_or_lost_its_year_is_still_the_same_title() {
    let name = |year| ("boats".to_owned(), year);

    let shown = shown_for(files_of(vec![boats(Some(2001))]), &[("Boats", None)]);
    assert_eq!(shown, [name(Some(2001))]);
    let shown = shown_for(files_of(vec![boats(None)]), &[("Boats", Some(2001))]);
    assert_eq!(shown, [name(None)]);
}

#[test]
fn what_was_watched_is_never_given_to_a_remake() {
    let name = |year| ("boats".to_owned(), year);

    // Another year is another movie.
    let shown = shown_for(files_of(vec![boats(Some(2020))]), &[("Boats", Some(2001))]);
    assert_eq!(shown, [name(Some(2001))]);
    // It could be either one.
    let both = vec![boats(Some(2001)), boats(Some(2020))];
    let shown = shown_for(files_of(both), &[("Boats", None)]);
    assert_eq!(shown, [name(None)]);
    let both = [("Boats", Some(2001)), ("Boats", Some(2020))];
    let shown = shown_for(files_of(vec![boats(None)]), &both);
    assert_eq!(shown, [name(Some(2001)), name(Some(2020))]);
}

#[test]
fn a_name_that_is_gone_goes_by_what_the_catalog_said_first() {
    let mut files = files_of(vec![boats(Some(2001))]);
    let about = |id| KnownTitle {
        state: MatchState::Sure,
        about: Some(CatalogTitle {
            id,
            ..CatalogTitle::default()
        }),
    };
    files.knowledge.titles = [
        (TitleKey::from(&boats(Some(2001))), about(5)),
        (movie_key("Old Boats"), about(5)),
        (movie_key("Boats"), about(6)),
    ]
    .into();

    let shown = shown_for(files, &[("Old Boats", None), ("Boats", None)]);

    assert_eq!(
        shown,
        [("boats".to_owned(), Some(2001)), ("boats".to_owned(), None)]
    );
}
