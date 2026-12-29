//! Matching a library with a catalog, a store and posters kept in memory.

mod details;
mod fakes;
mod universes;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use forgaya_actions::{
    CatalogError, MatchError, MatchProgress, Matching, TitleDetails, keep_name, search_titles,
};
use forgaya_core::{
    Collection, CollectionPart, KnownTitle, MatchState, TitleKey, TitleKind, Universes, WantedTitle,
};

use fakes::{FakeCatalog, FakeMatches, FakePosters, entry};

const DAY: i64 = 24 * 60 * 60;
const NOW: i64 = 20_000 * DAY;

/// The app between two runs: what is saved stays, and time can pass.
#[derive(Default)]
struct App {
    matches: FakeMatches,
    posters: FakePosters,
    /// None of them, unless a test is about them.
    universes: Universes,
}

impl App {
    fn matching<'a>(&'a mut self, catalog: &'a FakeCatalog, now: i64) -> Matching<'a> {
        self.posters.now = now;
        Matching {
            catalog,
            posters: &self.posters,
            store: Mutex::new(&mut self.matches),
            universes: &self.universes,
            now,
        }
    }

    fn run(&mut self, catalog: &FakeCatalog, titles: &[WantedTitle], now: i64) {
        self.matching(catalog, now)
            .match_library(titles, &|_| {}, &|| true)
            .unwrap();
    }

    fn about(&self, title: &WantedTitle) -> KnownTitle {
        self.matches.0.knowledge().about(&title.key)
    }

    /// The state of the title and the name it got.
    fn state(&self, title: &WantedTitle) -> (MatchState, Option<String>) {
        let known = self.about(title);
        (known.state, known.about.map(|about| about.title))
    }
}

fn movie(title: &str, year: Option<u16>) -> WantedTitle {
    WantedTitle {
        key: TitleKey::new(TitleKind::Movie, title, year),
        title: title.to_owned(),
        last_season: None,
        episodes: Vec::new(),
    }
}

fn sure(name: &str) -> (MatchState, Option<String>) {
    (MatchState::Sure, Some(name.to_owned()))
}

#[test]
fn a_title_gets_its_name_and_poster_with_as_few_questions_as_possible() {
    let catalog = FakeCatalog::with_movies(vec![entry(1, "Copper: Tide", 1999)]);
    let wanted = movie("copper tide", Some(1999));
    let mut app = App::default();

    app.run(&catalog, std::slice::from_ref(&wanted), NOW);

    assert_eq!(app.state(&wanted), sure("Copper: Tide"));
    assert_eq!(app.posters.names(), ["/1.jpg"]);
    assert_eq!(
        catalog.questions(),
        ["poster /1.jpg", "search copper tide 1999", "title 1"]
    );
}

#[test]
fn what_is_known_is_not_asked_again() {
    let catalog = FakeCatalog::with_movies(vec![entry(1, "Copper Tide", 1999)]);
    let titles = [movie("Copper Tide", Some(1999)), movie("Home Video", None)];
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    catalog.asked.lock().unwrap().clear();

    app.run(&catalog, &titles, NOW + 29 * DAY);

    assert_eq!(catalog.questions(), [] as [&str; 0]);
}

#[test]
fn a_wrong_year_in_the_name_still_finds_the_title() {
    let catalog = FakeCatalog::with_movies(vec![entry(1, "Copper Tide", 1999)]);
    let wanted = movie("Copper Tide", Some(2000));
    let mut app = App::default();

    app.run(&catalog, std::slice::from_ref(&wanted), NOW);

    assert_eq!(app.state(&wanted), sure("Copper Tide"));
}

#[test]
fn the_name_from_another_country_is_looked_up_before_asking_the_viewer() {
    let mut tide = entry(1, "Copper Tide", 1999);
    tide.candidate.other_titles = vec!["Copper Sea".to_owned()];
    let catalog = FakeCatalog::with_movies(vec![tide]);
    let wanted = movie("Copper Sea", Some(1999));
    let mut app = App::default();

    app.run(&catalog, std::slice::from_ref(&wanted), NOW);

    assert_eq!(app.state(&wanted), sure("Copper Tide"));
}

#[test]
fn a_series_is_told_apart_by_its_seasons() {
    let mut old = entry(1, "Harbor Patrol", 1975);
    old.candidate.last_season = Some(2);
    let mut new = entry(2, "Harbor Patrol", 2017);
    new.candidate.last_season = Some(8);
    let catalog = FakeCatalog {
        series: vec![old, new],
        ..FakeCatalog::default()
    };
    let wanted = WantedTitle {
        key: TitleKey::new(TitleKind::Series, "Harbor Patrol", None),
        title: "Harbor Patrol".to_owned(),
        last_season: Some(6),
        episodes: Vec::new(),
    };
    let mut app = App::default();

    app.run(&catalog, std::slice::from_ref(&wanted), NOW);

    assert_eq!(app.about(&wanted).about.unwrap().id, 2);
}

#[test]
fn a_series_with_too_few_seasons_is_not_sure_even_when_a_search_finds_no_other() {
    let harbor = |id, year, last_season, votes| {
        let mut entry = entry(id, "Harbor Patrol", year);
        entry.candidate.last_season = Some(last_season);
        entry.candidate.votes = votes;
        entry
    };
    let wanted = WantedTitle {
        key: TitleKey::new(TitleKind::Series, "Harbor Patrol", None),
        title: "Harbor Patrol".to_owned(),
        last_season: Some(6),
        episodes: Vec::new(),
    };
    let state_with = |series| {
        let catalog = FakeCatalog {
            series,
            ..FakeCatalog::default()
        };
        let mut app = App::default();
        app.run(&catalog, std::slice::from_ref(&wanted), NOW);
        let known = app.about(&wanted);
        (known.state, known.about.map(|about| about.id))
    };

    assert_eq!(
        state_with(vec![harbor(1, 1975, 2, 9_000)]),
        (MatchState::Unsure, None)
    );
    // The famous one is not it either.
    assert_eq!(
        state_with(vec![harbor(1, 1975, 2, 9_000), harbor(2, 2017, 8, 5)]),
        (MatchState::Sure, Some(2))
    );
}

#[test]
fn an_unclear_title_says_so_and_gets_no_name() {
    let catalog = FakeCatalog::with_movies(vec![
        entry(1, "Loose Ends", 2001),
        entry(2, "Loose Ends", 2014),
    ]);
    let unsure = movie("Loose Ends", None);
    let nothing = movie("Birthday", Some(2015));
    let mut app = App::default();

    app.run(&catalog, &[unsure.clone(), nothing.clone()], NOW);

    assert_eq!(app.state(&unsure), (MatchState::Unsure, None));
    assert_eq!(app.state(&nothing), (MatchState::NotFound, None));
    assert_eq!(app.posters.names(), [] as [&str; 0]);

    // The catalog may know it a month later.
    let catalog = FakeCatalog::with_movies(vec![entry(3, "Birthday", 2015)]);
    app.run(&catalog, std::slice::from_ref(&nothing), NOW + 31 * DAY);
    assert_eq!(app.state(&nothing), sure("Birthday"));
}

fn lantern() -> (FakeCatalog, [WantedTitle; 2]) {
    let with_collection = |id, title, year| {
        let mut entry: TitleDetails = entry(id, title, year);
        entry.about.collection = Some(70);
        entry
    };
    let mut catalog = FakeCatalog::with_movies(vec![
        with_collection(1, "Lantern", 2001),
        with_collection(2, "Lantern II", 2004),
    ]);
    let part = |id: u32| CollectionPart {
        id,
        poster: Some(format!("/{id}.jpg")),
        ..CollectionPart::default()
    };
    catalog.collections.insert(
        70,
        Collection {
            id: 70,
            name: "Lantern Collection".to_owned(),
            poster: Some("/70.jpg".to_owned()),
            parts: vec![part(1), part(2), part(3)],
        },
    );
    let titles = [
        movie("Lantern", Some(2001)),
        movie("Lantern II", Some(2004)),
    ];
    (catalog, titles)
}

#[test]
fn a_set_is_asked_for_once_with_the_posters_of_all_its_parts() {
    let (catalog, titles) = lantern();
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    let collections = app.matches.0.knowledge().collections;
    assert_eq!(collections[&70].parts.len(), 3);
    assert_eq!(
        app.posters.names(),
        ["/1.jpg", "/2.jpg", "/3.jpg", "/70.jpg"]
    );
    let asked = catalog.questions();
    for question in ["collection 70", "poster /3.jpg", "poster /70.jpg"] {
        let times = asked.iter().filter(|asked| *asked == question).count();
        assert_eq!(times, 1, "{question}");
    }
}

// TMDB lets nobody keep its data for longer than 6 months.
#[test]
fn everything_is_read_again_long_before_six_months() {
    let (catalog, titles) = lantern();
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    catalog.asked.lock().unwrap().clear();

    let later = NOW + 151 * DAY;
    app.run(&catalog, &titles, later);

    let saved = &app.matches.0;
    assert!(saved.titles.values().all(|title| title.read_at == later));
    assert!(saved.collections.values().all(|set| set.read_at == later));
    let asked = catalog.questions();
    assert!(asked.contains(&"poster /3.jpg".to_owned()));
    assert!(!asked.iter().any(|question| question.starts_with("search")));
}

#[test]
fn a_poster_that_was_not_read_again_in_time_is_asked_for_the_next_time() {
    let (catalog, titles) = lantern();
    let later = NOW + 151 * DAY;
    for answers in 0..7 {
        let mut app = App::default();
        app.run(&catalog, &titles, NOW);
        let broken = FakeCatalog {
            breaks: Some((answers, CatalogError::Unreachable)),
            ..lantern().0
        };
        // It ends well when only a picture failed, and with a problem otherwise.
        let _ = app
            .matching(&broken, later)
            .match_library(&titles, &|_| {}, &|| true);
        let read_again = broken.questions().len() - broken.failed();
        catalog.asked.lock().unwrap().clear();

        app.run(&catalog, &titles, later);

        // Two titles, one set and four posters.
        let asked = catalog.questions();
        assert!(asked.len() + read_again >= 7, "{answers}: {asked:?}");
        assert!(app.matches.0.titles.values().all(|t| t.read_at == later));
    }
}

#[test]
fn a_missing_poster_is_fetched_the_next_time() {
    let (catalog, titles) = lantern();
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    catalog.asked.lock().unwrap().clear();
    app.posters.lose("/2.jpg");
    app.posters.lose("/3.jpg");

    app.run(&catalog, &titles, NOW + DAY);

    assert_eq!(catalog.questions(), ["poster /2.jpg", "poster /3.jpg"]);
}

#[test]
fn a_poster_that_can_not_be_reached_does_not_stop_the_other_titles() {
    let entries = vec![
        entry(1, "Copper Tide", 1999),
        entry(2, "Quiet Engines", 1987),
    ];
    let catalog = FakeCatalog {
        broken_pictures: vec!["/1.jpg".to_owned()],
        ..FakeCatalog::with_movies(entries.clone())
    };
    let titles = [
        movie("Copper Tide", Some(1999)),
        movie("Quiet Engines", Some(1987)),
    ];
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    assert_eq!(app.state(&titles[0]), sure("Copper Tide"));
    assert_eq!(app.posters.names(), ["/2.jpg"]);

    let catalog = FakeCatalog::with_movies(entries);
    app.run(&catalog, &titles, NOW);
    assert_eq!(catalog.questions(), ["poster /1.jpg"]);
}

#[test]
fn a_problem_stops_the_run_and_the_next_one_goes_on() {
    let entries = || {
        (1..=40)
            .map(|id| entry(id, &format!("Tide {id}"), 1999))
            .collect()
    };
    let titles: Vec<_> = (1..=40)
        .map(|id| movie(&format!("Tide {id}"), Some(1999)))
        .collect();
    for problem in [CatalogError::Unreachable, CatalogError::KeyRefused] {
        let broken = FakeCatalog {
            breaks: Some((30, problem.clone())),
            ..FakeCatalog::with_movies(entries())
        };
        let mut app = App::default();

        let answer = app
            .matching(&broken, NOW)
            .match_library(&titles, &|_| {}, &|| true);

        assert!(matches!(answer, Err(MatchError::Catalog(p)) if p == problem));
        // Nothing hammers a catalog that is down.
        assert!(
            broken.questions().len() < 45,
            "{}",
            broken.questions().len()
        );
        let known = app.matches.0.matches.len();
        assert!(known > 0 && known < 40, "{known}");

        app.run(&FakeCatalog::with_movies(entries()), &titles, NOW);
        assert_eq!(app.matches.0.matches.len(), 40);
        assert_eq!(app.posters.names().len(), 40);
    }
}

#[test]
fn a_title_the_catalog_lost_does_not_stop_the_others() {
    let mut entries = vec![
        entry(1, "Copper Tide", 1999),
        entry(2, "Quiet Engines", 1987),
    ];
    let catalog = FakeCatalog::with_movies(entries.clone());
    let titles = [
        movie("Copper Tide", Some(1999)),
        movie("Quiet Engines", Some(1987)),
    ];
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);

    entries.remove(0);
    let later = NOW + 151 * DAY;
    app.run(&FakeCatalog::with_movies(entries), &titles, later);

    assert_eq!(app.state(&titles[1]), sure("Quiet Engines"));
    assert_eq!(app.matches.0.titles[&(TitleKind::Movie, 2)].read_at, later);
}

// The catalog removes a title when it was in there twice.
#[test]
fn a_title_that_the_catalog_removed_is_looked_up_again() {
    let wanted = movie("Copper Tide", Some(1999));
    let mut app = App::default();
    let before = FakeCatalog::with_movies(vec![entry(1, "Copper Tide", 1999)]);
    app.run(&before, std::slice::from_ref(&wanted), NOW);

    let after = FakeCatalog::with_movies(vec![entry(2, "Copper Tide", 1999)]);
    app.run(&after, std::slice::from_ref(&wanted), NOW + 151 * DAY);

    assert_eq!(app.about(&wanted).about.unwrap().id, 2);
}

#[test]
fn a_search_may_find_a_title_that_was_removed() {
    let catalog = FakeCatalog {
        removed: vec![1],
        ..FakeCatalog::with_movies(vec![
            entry(1, "Loose Ends", 2001),
            entry(2, "Loose Ends", 2014),
            entry(3, "Quiet Engines", 1987),
        ])
    };
    let titles = [movie("Loose Ends", None), movie("Loose Ends", Some(2001))];
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    assert_eq!(app.about(&titles[0]).about.map(|about| about.id), Some(2));
    assert_eq!(app.state(&titles[1]), (MatchState::Unsure, None));
}

#[test]
fn a_set_that_can_not_be_read_does_not_hide_the_name_of_its_movie() {
    let (mut catalog, titles) = lantern();
    catalog.collections.clear();
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    assert_eq!(app.state(&titles[0]), sure("Lantern"));
    assert_eq!(app.state(&titles[1]), sure("Lantern II"));
}

#[test]
fn progress_counts_up_to_the_titles_that_need_work() {
    let catalog = FakeCatalog::with_movies(vec![entry(1, "Copper Tide", 1999)]);
    let titles = [movie("Copper Tide", Some(1999)), movie("Home Video", None)];
    let mut app = App::default();
    app.run(&catalog, &titles[..1], NOW);
    let steps = Mutex::new(Vec::new());

    let end = app
        .matching(&catalog, NOW)
        .match_library(&titles, &|step| steps.lock().unwrap().push(step), &|| true)
        .unwrap();

    let step = |done| MatchProgress { done, total: 1 };
    assert_eq!(steps.into_inner().unwrap(), [step(0), step(1)]);
    assert_eq!(end, step(1));
}

#[test]
fn it_can_be_stopped_between_titles() {
    let catalog = FakeCatalog::with_movies(vec![]);
    let titles: Vec<_> = (0..100)
        .map(|id| movie(&format!("Tide {id}"), None))
        .collect();
    let mut app = App::default();
    let asked = AtomicUsize::new(0);

    app.matching(&catalog, NOW)
        .match_library(&titles, &|_| {}, &|| {
            asked.fetch_add(1, Ordering::SeqCst) < 10
        })
        .unwrap();

    assert_eq!(app.matches.0.matches.len(), 10);
}

// Who removes their key waits for this, and a large set has many posters.
#[test]
fn it_stops_between_the_posters_of_one_set_too() {
    let (mut catalog, titles) = lantern();
    let set = catalog.collections.get_mut(&70).unwrap();
    set.parts = (100..200)
        .map(|id| CollectionPart {
            id,
            poster: Some(format!("/{id}.jpg")),
            ..CollectionPart::default()
        })
        .collect();
    let mut app = App::default();

    app.matching(&catalog, NOW)
        .match_library(&titles, &|_| {}, &|| catalog.questions().len() < 10)
        .unwrap();

    let asked = catalog.questions().len();
    assert!(asked < 20, "{asked}");
}

#[test]
fn a_choice_is_saved_even_when_its_poster_can_not_be_had_now() {
    let catalog = FakeCatalog {
        breaks: Some((1, CatalogError::Unreachable)),
        ..FakeCatalog::with_movies(vec![entry(2, "Loose Ends", 2014)])
    };
    let wanted = movie("Loose Ends", Some(2001));
    let mut app = App::default();

    app.matching(&catalog, NOW)
        .pick_title(&wanted.key, 2)
        .unwrap();

    assert_eq!(app.about(&wanted).state, MatchState::Picked);

    // The next run brings the poster.
    let catalog = FakeCatalog::with_movies(vec![entry(2, "Loose Ends", 2014)]);
    app.run(&catalog, std::slice::from_ref(&wanted), NOW);
    assert_eq!(app.posters.names(), ["/2.jpg"]);
}

#[test]
fn the_choice_of_the_viewer_is_never_changed() {
    let catalog = FakeCatalog::with_movies(vec![
        entry(1, "Loose Ends", 2001),
        entry(2, "Loose Ends", 2014),
    ]);
    let wanted = movie("Loose Ends", Some(2001));
    let mut app = App::default();
    app.run(&catalog, std::slice::from_ref(&wanted), NOW);
    assert_eq!(app.about(&wanted).about.unwrap().id, 1);

    app.matching(&catalog, NOW)
        .pick_title(&wanted.key, 2)
        .unwrap();

    let known = app.about(&wanted);
    assert_eq!(known.state, MatchState::Picked);
    assert_eq!(known.about.unwrap().year, Some(2014));
    assert!(app.posters.names().contains(&"/2.jpg".to_owned()));

    app.run(&catalog, std::slice::from_ref(&wanted), NOW + 151 * DAY);
    assert_eq!(app.about(&wanted).about.unwrap().id, 2);
}

// A series gets its year from its episodes, and a new one can be the first that has it.
#[test]
fn a_choice_stays_when_the_name_gets_a_year_or_loses_it() {
    let catalog = FakeCatalog::with_movies(vec![
        entry(1, "Loose Ends", 2001),
        entry(2, "Loose Ends", 2014),
    ]);
    let (bare, dated) = (movie("Loose Ends", None), movie("Loose Ends", Some(2001)));
    for (before, after) in [(&bare, &dated), (&dated, &bare)] {
        let mut app = App::default();
        app.matching(&catalog, NOW)
            .pick_title(&before.key, 2)
            .unwrap();
        app.run(&catalog, std::slice::from_ref(after), NOW);
        assert_eq!(app.about(after).state, MatchState::Picked);
        assert_eq!(app.about(after).about.unwrap().id, 2);

        keep_name(&mut app.matches, &before.key, NOW).unwrap();
        app.matches.0.matches.remove(&after.key);
        app.run(&catalog, std::slice::from_ref(after), NOW);
        assert_eq!(app.state(after), (MatchState::Kept, None));
    }

    // With a remake beside it, it could have been about either one.
    let mut app = App::default();
    app.matching(&catalog, NOW)
        .pick_title(&bare.key, 2)
        .unwrap();
    app.run(
        &catalog,
        &[dated.clone(), movie("Loose Ends", Some(2014))],
        NOW,
    );
    assert_eq!(app.about(&dated).about.unwrap().id, 1);
}

#[test]
fn a_kept_name_is_never_looked_up_again() {
    let catalog = FakeCatalog::with_movies(vec![entry(1, "Birthday", 2015)]);
    let wanted = movie("Birthday", Some(2015));
    let mut app = App::default();
    app.run(&catalog, std::slice::from_ref(&wanted), NOW);

    keep_name(&mut app.matches, &wanted.key, NOW).unwrap();
    catalog.asked.lock().unwrap().clear();
    app.run(&catalog, std::slice::from_ref(&wanted), NOW + 200 * DAY);

    assert_eq!(app.state(&wanted), (MatchState::Kept, None));
    assert_eq!(catalog.questions(), [] as [&str; 0]);
}

#[test]
fn a_search_of_the_viewer_may_end_with_the_year() {
    let catalog = FakeCatalog::with_movies(vec![
        entry(1, "Birthday", 1981),
        entry(2, "Birthday", 2015),
        entry(3, "Harbor 2049", 2017),
    ]);
    let ids = |text: &str| -> Vec<u32> {
        search_titles(&catalog, TitleKind::Movie, text)
            .unwrap()
            .iter()
            .map(|hit| hit.candidate.id)
            .collect()
    };

    assert_eq!(ids(" Birthday "), [1, 2]);
    assert_eq!(ids("Birthday 2015"), [2]);
    assert_eq!(ids("Birthday (2015)"), [2]);
    // Here it is a part of the name.
    assert_eq!(ids("Harbor 2049"), [3]);
    assert_eq!(ids("2015"), [] as [u32; 0]);
}

#[test]
fn an_empty_search_asks_nothing() {
    let catalog = FakeCatalog::default();

    assert_eq!(search_titles(&catalog, TitleKind::Movie, "  "), Ok(vec![]));
    assert_eq!(catalog.questions(), [] as [&str; 0]);
}
