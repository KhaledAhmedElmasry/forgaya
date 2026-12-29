//! What comes after the names: descriptions, wide pictures and episodes.

use std::sync::Mutex;

use forgaya_actions::{CatalogError, Dated, MatchError, MatchProgress, TitleDetails};
use forgaya_core::{CatalogEpisode, EpisodePlace, TitleKey, TitleKind, WantedTitle};

use super::fakes::{FakeCatalog, entry, episode};
use super::{App, DAY, NOW, movie, sure};

/// The files of a series, by season and episode.
fn series(title: &str, places: &[(u16, u16)]) -> WantedTitle {
    WantedTitle {
        key: TitleKey::new(TitleKind::Series, title, None),
        title: title.to_owned(),
        last_season: places.iter().map(|(season, _)| *season).max(),
        episodes: places
            .iter()
            .map(|&(season, episode)| EpisodePlace { season, episode })
            .collect(),
    }
}

fn with_backdrop(mut entry: TitleDetails) -> TitleDetails {
    entry.about.backdrop = Some(format!("/wide{}.jpg", entry.about.id));
    entry
}

/// A catalog with one series that has ended: two specials and three seasons of three
/// episodes.
fn harbor() -> FakeCatalog {
    let specials = (1..=2).map(|number| episode(0, number));
    let others = (1..=3).flat_map(|season| (1..=3).map(move |number| episode(season, number)));
    let mut harbor = with_backdrop(entry(5, "Harbor Patrol", 2008));
    harbor.about.last_year = Some(2013);
    FakeCatalog {
        series: vec![harbor],
        episodes: [(5, specials.chain(others).collect())].into(),
        ..FakeCatalog::default()
    }
}

fn harbor_files(places: &[(u16, u16)]) -> [WantedTitle; 1] {
    [series("Harbor Patrol", places)]
}

/// The episodes that the app knows of the series, in order.
fn episodes(app: &App) -> Vec<CatalogEpisode> {
    let mut episodes = app
        .matches
        .0
        .knowledge()
        .episodes
        .remove(&5)
        .unwrap_or_default();
    episodes.sort_by_key(|episode| (episode.season, episode.number));
    episodes
}

fn is_name_or_poster(question: &str) -> bool {
    ["search", "title", "poster", "collection"]
        .iter()
        .any(|start| question.starts_with(start))
}

#[test]
fn only_the_seasons_and_episodes_that_are_there_are_asked_for() {
    let catalog = harbor();
    let titles = harbor_files(&[(0, 2), (2, 1), (2, 3)]);
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    assert_eq!(app.state(&titles[0]), sure("Harbor Patrol"));
    assert_eq!(
        episodes(&app),
        [episode(0, 2), episode(2, 1), episode(2, 3)]
    );
    assert_eq!(
        catalog.questions(),
        [
            "backdrop /wide5.jpg",
            "guide 5",
            "poster /5.jpg",
            "search Harbor Patrol",
            "series 5 [0, 2]",
            "still /s0e2.jpg",
            "still /s2e1.jpg",
            "still /s2e3.jpg",
            "title 5",
        ]
    );
}

#[test]
fn all_names_and_posters_come_before_the_first_detail() {
    let mut catalog = harbor();
    catalog.movies = (10..60)
        .map(|id| with_backdrop(entry(id, &format!("Tide {id}"), 1999)))
        .collect();
    let mut titles = harbor_files(&[(1, 1)]).to_vec();
    titles.extend((10..60).map(|id| movie(&format!("Tide {id}"), Some(1999))));
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    let asked = catalog.take_questions();
    let first_detail = asked.iter().position(|asked| !is_name_or_poster(asked));
    let last_name = asked.iter().rposition(|asked| is_name_or_poster(asked));
    assert!(first_detail > last_name, "{asked:?}");
    assert!(app.posters.names().contains(&"/wide59.jpg".to_owned()));
}

#[test]
fn nothing_is_asked_when_nothing_is_new() {
    let mut catalog = harbor();
    // The catalog has no picture of one, and knows nothing of two others.
    catalog.episodes.get_mut(&5).unwrap()[2].still = None;
    let titles = harbor_files(&[(1, 1), (1, 9), (7, 1)]);
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    assert_eq!(episodes(&app)[1].title, None);
    catalog.take_questions();

    app.run(&catalog, &titles, NOW + 29 * DAY);
    assert_eq!(catalog.questions(), [] as [&str; 0]);

    // New episodes are often still without a description.
    app.run(&catalog, &titles, NOW + 30 * DAY);
    assert_eq!(catalog.questions(), ["series 5 [1, 7]"]);
}

#[test]
fn a_new_episode_or_season_is_asked_for_at_once() {
    let catalog = harbor();
    let mut app = App::default();
    app.run(&catalog, &harbor_files(&[(1, 1), (2, 1)]), NOW);
    catalog.take_questions();

    let titles = harbor_files(&[(1, 1), (1, 2), (2, 1)]);
    app.run(&catalog, &titles, NOW + DAY);
    assert_eq!(catalog.questions(), ["series 5 [1]", "still /s1e2.jpg"]);
    catalog.take_questions();

    let titles = harbor_files(&[(1, 1), (1, 2), (2, 1), (3, 3)]);
    app.run(&catalog, &titles, NOW + 2 * DAY);
    assert_eq!(catalog.questions(), ["series 5 [3]", "still /s3e3.jpg"]);
    assert_eq!(episodes(&app).len(), 4);
}

// TMDB lets nobody keep its data for longer than 6 months, pictures included.
#[test]
fn details_and_their_pictures_are_read_again_long_before_six_months() {
    let catalog = harbor();
    let titles = harbor_files(&[(1, 1), (1, 2)]);
    let mut app = App::default();
    app.run(&catalog, &titles[..], NOW);
    catalog.take_questions();

    let later = NOW + 151 * DAY;
    app.run(&catalog, &titles, later);

    assert_eq!(
        catalog.questions(),
        [
            "backdrop /wide5.jpg",
            "guide 5",
            "poster /5.jpg",
            "series 5 [1]",
            "still /s1e1.jpg",
            "still /s1e2.jpg",
            "title 5",
        ]
    );
    let saved = &app.matches.0.episodes[&5];
    assert!(saved.iter().all(|episode| episode.read_at == later));
}

#[test]
fn one_picture_that_fails_does_not_stop_the_rest() {
    let catalog = FakeCatalog {
        broken_pictures: vec!["/wide5.jpg".to_owned(), "/s1e1.jpg".to_owned()],
        ..harbor()
    };
    let titles = harbor_files(&[(1, 1), (1, 2)]);
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    assert_eq!(app.posters.names(), ["/5.jpg", "/s1e2.jpg"]);
    assert_eq!(episodes(&app).len(), 2);

    // Only what is missing is fetched the next time.
    let catalog = harbor();
    app.run(&catalog, &titles, NOW);
    assert_eq!(
        catalog.questions(),
        ["backdrop /wide5.jpg", "still /s1e1.jpg"]
    );
}

// Without the internet, thousands of pictures would each wait for an answer.
#[test]
fn it_gives_up_when_no_picture_can_be_had() {
    let stills = (1..=200).map(|number| episode(1, number));
    let mut catalog = harbor();
    catalog.episodes.insert(5, stills.clone().collect());
    catalog.broken_pictures = stills.filter_map(|episode| episode.still).collect();
    let places: Vec<_> = (1..=200).map(|number| (1, number)).collect();
    let mut app = App::default();

    let end = app
        .matching(&catalog, NOW)
        .match_library(&harbor_files(&places), &|_| {}, &|| true);

    assert!(matches!(
        end,
        Err(MatchError::Catalog(CatalogError::Unreachable))
    ));
    assert!(catalog.questions().len() < 40);
    // The words are there without the pictures.
    assert_eq!(episodes(&app).len(), 200);
}

#[test]
fn what_an_older_forgaya_saved_stays_and_gets_its_details() {
    let mut catalog = harbor();
    catalog.movies = vec![with_backdrop(entry(1, "Copper Tide", 1999))];
    let [harbor] = harbor_files(&[(1, 1)]);
    let titles = [movie("Copper Tide", Some(1999)), harbor];
    let mut app = App::default();
    // It saved names and posters only.
    app.run(
        &FakeCatalog {
            movies: vec![entry(1, "Copper Tide", 1999)],
            series: vec![entry(5, "Harbor Patrol", 2008)],
            ..FakeCatalog::default()
        },
        &titles,
        NOW,
    );
    app.matches.0.episodes.clear();
    app.matches.0.incomplete = [(TitleKind::Movie, 1), (TitleKind::Series, 5)].into();

    app.run(&catalog, &titles, NOW + 100 * DAY);

    assert_eq!(app.state(&titles[0]), sure("Copper Tide"));
    assert!(app.about(&titles[0]).about.unwrap().backdrop.is_some());
    assert!(app.about(&titles[1]).about.unwrap().backdrop.is_some());
    assert_eq!(episodes(&app), [episode(1, 1)]);
    assert_eq!(
        catalog.questions(),
        [
            "backdrop /wide1.jpg",
            "backdrop /wide5.jpg",
            "guide 5",
            "series 5 [1]",
            "still /s1e1.jpg",
            "title 1",
        ]
    );
    catalog.take_questions();

    app.run(&catalog, &titles, NOW + 101 * DAY);
    assert_eq!(catalog.questions(), [] as [&str; 0]);
}

#[test]
fn a_series_that_the_catalog_removed_keeps_its_name_and_is_not_asked_for_each_time() {
    let catalog = harbor();
    let mut app = App::default();
    app.run(&catalog, &harbor_files(&[(1, 1)]), NOW);
    let catalog = FakeCatalog {
        removed: vec![5],
        ..harbor()
    };
    let titles = harbor_files(&[(1, 1), (1, 2)]);

    app.run(&catalog, &titles, NOW + DAY);
    app.run(&catalog, &titles, NOW + 2 * DAY);

    assert_eq!(catalog.questions(), ["series 5 [1]"]);
    assert_eq!(app.state(&titles[0]), sure("Harbor Patrol"));
    // Nothing was read, so it is as old as before.
    assert_eq!(app.matches.0.titles[&(TitleKind::Series, 5)].read_at, NOW);
}

#[test]
fn progress_goes_on_with_the_details_after_the_names() {
    let catalog = harbor();
    let titles = [
        harbor_files(&[(1, 1), (1, 2)])[0].clone(),
        movie("Home Video", None),
    ];
    let steps = Mutex::new(Vec::new());
    let mut app = App::default();

    let end = app
        .matching(&catalog, NOW)
        .match_library(&titles, &|step| steps.lock().unwrap().push(step), &|| true)
        .unwrap();

    let step = |done, total| MatchProgress { done, total };
    assert_eq!(
        steps.into_inner().unwrap(),
        [step(0, 2), step(1, 2), step(2, 2), step(2, 3), step(3, 3)]
    );
    assert_eq!(end, step(3, 3));
}

#[test]
fn it_stops_between_the_pictures_of_one_series_and_goes_on_the_next_time() {
    let mut catalog = harbor();
    catalog
        .episodes
        .insert(5, (1..=100).map(|number| episode(1, number)).collect());
    let places: Vec<_> = (1..=100).map(|number| (1, number)).collect();
    let titles = harbor_files(&places);
    let mut app = App::default();

    app.matching(&catalog, NOW)
        .match_library(&titles, &|_| {}, &|| catalog.questions().len() < 20)
        .unwrap();

    assert_eq!(catalog.take_questions().len(), 20);
    let there = app.posters.names().len();

    app.run(&catalog, &titles, NOW);
    assert_eq!(app.posters.names().len(), 102);
    // Only the pictures that were not there yet, and the guide.
    assert_eq!(catalog.questions().len(), 102 - there + 1);
}

#[test]
fn a_series_without_files_to_play_asks_for_no_episodes() {
    let catalog = harbor();
    let mut zipped = harbor_files(&[]);
    zipped[0].last_season = Some(2);
    let mut app = App::default();

    app.run(&catalog, &zipped, NOW);

    let asked = catalog.questions();
    assert!(!asked.iter().any(|asked| asked.starts_with("series")));
    assert!(asked.contains(&"backdrop /wide5.jpg".to_owned()));
}

#[test]
fn a_date_belongs_to_each_episode_alone() {
    let catalog = harbor();
    let mut app = App::default();
    app.run(&catalog, &harbor_files(&[(1, 1)]), NOW);
    app.run(&catalog, &harbor_files(&[(1, 1), (1, 2)]), NOW + 9 * DAY);

    let mut dates: Vec<_> = app.matches.0.episodes[&5]
        .iter()
        .map(|Dated { value, read_at }| (value.number, *read_at))
        .collect();
    dates.sort_unstable();

    assert_eq!(dates, [(1, NOW), (2, NOW + 9 * DAY)]);
}

/// The episodes of the guide that the app knows of a series.
fn guide(app: &App) -> usize {
    app.matches.0.knowledge().guides[&5].len()
}

#[test]
fn all_episodes_of_a_series_are_known_also_those_without_a_file() {
    let catalog = harbor();
    let mut app = App::default();

    app.run(&catalog, &harbor_files(&[(1, 1)]), NOW);

    assert_eq!(guide(&app), 11);
}

// It is asked for on its own, because an older Forgaya saved all the rest.
#[test]
fn a_guide_that_is_not_there_is_asked_for_alone() {
    let catalog = harbor();
    let titles = harbor_files(&[(1, 1)]);
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    app.matches.0.guides.clear();
    catalog.take_questions();

    app.run(&catalog, &titles, NOW + DAY);

    assert_eq!(catalog.questions(), ["guide 5"]);
}

#[test]
fn a_series_that_goes_on_is_asked_each_week_for_new_episodes() {
    let mut catalog = harbor();
    catalog.series[0].about.last_year = None;
    let titles = harbor_files(&[(1, 1)]);
    let mut app = App::default();
    app.run(&catalog, &titles, NOW);
    catalog.take_questions();

    app.run(&catalog, &titles, NOW + 6 * DAY);
    assert_eq!(catalog.questions(), [] as [&str; 0]);

    let new = episode(4, 1);
    catalog.episodes.get_mut(&5).unwrap().push(new);
    app.run(&catalog, &titles, NOW + 7 * DAY);
    assert_eq!(catalog.questions(), ["guide 5"]);
    assert_eq!(guide(&app), 12);
}

#[test]
fn two_folders_of_the_same_series_need_its_guide_once() {
    let mut catalog = harbor();
    catalog.series[0].candidate.other_titles = vec!["Harbor Watch".to_owned()];
    let titles = [
        series("Harbor Patrol", &[(1, 1)]),
        series("Harbor Watch", &[(2, 1)]),
    ];
    let mut app = App::default();

    app.run(&catalog, &titles, NOW);

    let asked = catalog.questions();
    assert_eq!(asked.iter().filter(|asked| *asked == "guide 5").count(), 1);
}
