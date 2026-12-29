//! Asking the catalog about the other series of a story world.

use forgaya_actions::CatalogError;
use forgaya_core::{TitleKey, TitleKind, WantedTitle};

use super::fakes::{FakeCatalog, entry};
use super::{App, DAY, NOW};

const WORLD: &str = "# Tide World\n2010 Low Tide\n2015 High Tide | Surge\n2020 Ebb\n";

fn low_tide() -> WantedTitle {
    WantedTitle {
        key: TitleKey::new(TitleKind::Series, "Low Tide", None),
        title: "Low Tide".to_owned(),
        last_season: None,
        episodes: Vec::new(),
    }
}

/// A catalog that has one of the series by its other name, and does not have the last.
fn catalog() -> FakeCatalog {
    FakeCatalog {
        series: vec![
            entry(1, "Low Tide", 2010),
            entry(2, "Surge", 2015),
            entry(3, "Surge", 1980),
        ],
        ..FakeCatalog::default()
    }
}

fn app() -> App {
    App {
        universes: forgaya_core::Universes::from_list(WORLD),
        ..App::default()
    }
}

/// The numbers of the series that are known to be in the world.
fn known(app: &App) -> Vec<u32> {
    let universes = app.matches.0.knowledge().universes;
    let series = universes.get("Tide World").into_iter().flatten();
    series.map(|part| part.id).collect()
}

fn searches(catalog: &FakeCatalog) -> Vec<String> {
    let mut asked = catalog.take_questions();
    asked.retain(|question| question.starts_with("search"));
    asked.sort();
    asked
}

#[test]
fn the_other_series_of_the_world_are_found_with_their_posters() {
    let (catalog, mut app) = (catalog(), app());

    app.run(&catalog, &[low_tide()], NOW);

    assert_eq!(known(&app), [1, 2]);
    let part = &app.matches.0.knowledge().universes["Tide World"][1];
    assert_eq!(part.title, "Surge");
    assert_eq!(part.released.as_deref(), Some("2015-01-01"));
    assert_eq!(app.posters.names(), ["/1.jpg", "/2.jpg"]);
}

#[test]
fn a_series_of_no_world_asks_nothing_more() {
    let catalog = FakeCatalog {
        series: vec![entry(1, "Low Tide", 1987)],
        ..FakeCatalog::default()
    };
    let mut app = app();

    app.run(&catalog, &[low_tide()], NOW);

    assert_eq!(searches(&catalog), ["search Low Tide"]);
    assert!(app.matches.0.universes.is_empty());
}

#[test]
fn the_world_is_asked_about_again_after_a_month() {
    let (catalog, mut app) = (catalog(), app());
    app.run(&catalog, &[low_tide()], NOW);
    catalog.take_questions();

    app.run(&catalog, &[low_tide()], NOW + 29 * DAY);
    assert_eq!(searches(&catalog), Vec::<String>::new());

    app.run(&catalog, &[low_tide()], NOW + 30 * DAY);
    assert_eq!(
        searches(&catalog),
        [
            "search Ebb 2020",
            "search High Tide 2015",
            "search Low Tide 2010",
            "search Surge 2015"
        ]
    );
}

// An update of the app can bring a longer list.
#[test]
fn a_list_with_another_series_is_asked_about_at_once() {
    let (catalog, mut app) = (catalog(), app());
    app.run(&catalog, &[low_tide()], NOW);
    catalog.take_questions();

    app.universes = forgaya_core::Universes::from_list(&format!("{WORLD}2024 Flood\n"));
    app.run(&catalog, &[low_tide()], NOW);

    assert_eq!(searches(&catalog).len(), 5);
}

#[test]
fn a_poster_that_is_lost_comes_back_without_a_search() {
    let (catalog, mut app) = (catalog(), app());
    app.run(&catalog, &[low_tide()], NOW);
    catalog.take_questions();
    app.posters.lose("/2.jpg");

    app.run(&catalog, &[low_tide()], NOW);

    assert_eq!(catalog.take_questions(), ["poster /2.jpg"]);
}

#[test]
fn a_world_is_saved_whole_or_not_at_all() {
    let mut app = app();
    app.run(
        &FakeCatalog {
            series: vec![entry(1, "Low Tide", 2010)],
            ..FakeCatalog::default()
        },
        &[low_tide()],
        NOW,
    );
    let before = app.matches.0.universes.clone();
    let broken = FakeCatalog {
        breaks: Some((2, CatalogError::Unreachable)),
        ..catalog()
    };

    let later = NOW + 30 * DAY;
    let end = app
        .matching(&broken, later)
        .match_library(&[low_tide()], &|_| {}, &|| true);

    assert!(end.is_err());
    assert_eq!(app.matches.0.universes, before);
}
