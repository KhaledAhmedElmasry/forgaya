//! The series that tell one story world, with made-up ones. The last tests read the real
//! list.

use forgaya_core::{
    Candidate, CatalogTitle, CollectionPart, Knowledge, KnownTitle, KnownUniverse, Library,
    MatchState, Series, TitleKey, Universes,
};

const TODAY: &str = "2026-12-29";

fn tides() -> Universes {
    Universes::from_list(
        "// Made up.\n\n# Tide World\n2010 Low Tide\n2015 High Tide | Tide: High\n\
         2020 Ebb\n2030 Flood\n\n# Lanterns\n2001 Wick\n2004 Wick\n",
    )
}

fn part(id: u32, title: &str, released: Option<&str>) -> CollectionPart {
    CollectionPart {
        id,
        title: title.to_owned(),
        released: released.map(str::to_owned),
        poster: None,
    }
}

fn series(title: &str, year: Option<u16>) -> Series {
    Series {
        title: title.to_owned(),
        year,
        seasons: Vec::new(),
    }
}

/// What is known about a library: the first series is `Low Tide`, and the catalog was asked
/// about all of `Tide World`.
fn known(others: &[(&Series, KnownTitle)]) -> Knowledge {
    let mut knowledge = Knowledge::default();
    knowledge.titles.insert(
        TitleKey::from(&series("Low Tide", None)),
        matched(1, "Low Tide", 2010),
    );
    for (series, about) in others {
        knowledge
            .titles
            .insert(TitleKey::from(*series), about.clone());
    }
    knowledge.universes.insert(
        "Tide World".to_owned(),
        vec![
            part(1, "Low Tide", Some("2010-01-01")),
            part(3, "Ebb", Some("2020-01-01")),
            part(2, "High Tide", Some("2015-01-01")),
            part(4, "Flood", Some("2030-01-01")),
            part(5, "Undertow", None),
        ],
    );
    knowledge
}

fn matched(id: u32, title: &str, year: u16) -> KnownTitle {
    KnownTitle {
        state: MatchState::Sure,
        about: Some(CatalogTitle {
            id,
            title: title.to_owned(),
            year: Some(year),
            ..CatalogTitle::default()
        }),
    }
}

fn shown(others: &[(&Series, KnownTitle)]) -> Vec<KnownUniverse> {
    let mut library = Library::default();
    library.series.push(series("Low Tide", None));
    library
        .series
        .extend(others.iter().map(|(series, _)| (*series).clone()));

    tides().in_library(&library, &known(others), TODAY)
}

fn missing(universes: &[KnownUniverse]) -> Vec<&str> {
    universes
        .iter()
        .flat_map(|universe| &universe.missing)
        .map(|part| part.title.as_str())
        .collect()
}

#[test]
fn a_series_is_known_by_any_of_its_names_and_its_year() {
    let tides = tides();
    let world_of = |title, year| tides.of(title, year).map(|universe| universe.name.as_str());

    assert_eq!(world_of("Low Tide", Some(2010)), Some("Tide World"));
    assert_eq!(world_of("low tide!", Some(2010)), Some("Tide World"));
    assert_eq!(world_of("Tide High", Some(2015)), Some("Tide World"));
    assert_eq!(world_of("Wick", Some(2004)), Some("Lanterns"));
    // A series of another year tells another story.
    assert_eq!(world_of("Low Tide", Some(1987)), None);
    assert_eq!(world_of("Low Tide", None), None);
    assert_eq!(world_of("Low Tide Diaries", Some(2010)), None);
}

#[test]
fn of_many_answers_the_one_with_the_name_and_the_year_is_right() {
    let tides = tides();
    let high = &tides.of("High Tide", Some(2015)).unwrap().series[1];
    let candidate = |id, title: &str, year, votes| Candidate {
        id,
        title: title.to_owned(),
        year: Some(year),
        votes,
        ..Candidate::default()
    };

    let answers = [
        candidate(1, "High Tide Tonight", 2015, 900),
        candidate(2, "High Tide", 2014, 900),
        candidate(3, "Tide: High", 2015, 3),
        candidate(4, "High Tide", 2015, 40),
    ];

    assert_eq!(high.find(&answers), Some(4));
    assert_eq!(high.find(&answers[..3]), Some(3));
    assert_eq!(high.find(&answers[..2]), None);
}

#[test]
fn the_series_that_are_out_and_not_there_are_missing_oldest_first() {
    let universes = shown(&[]);

    assert_eq!(universes[0].name, "Tide World");
    assert_eq!(
        universes[0].series,
        [TitleKey::from(&series("Low Tide", None))]
    );
    assert_eq!(missing(&universes), ["High Tide", "Ebb"]);
}

#[test]
fn the_other_series_that_are_there_belong_to_it_too() {
    let ebb = series("Ebb", Some(2020));

    let universes = shown(&[(&ebb, matched(3, "Ebb", 2020))]);

    assert_eq!(universes[0].series.len(), 2);
    assert_eq!(missing(&universes), ["High Tide"]);
}

#[test]
fn nothing_is_missing_that_a_file_without_a_match_could_be() {
    let waiting = series("High Tide S01", None);
    let kept = series("ebb", None);

    let universes = shown(&[
        (&waiting, KnownTitle::default()),
        (
            &kept,
            KnownTitle {
                state: MatchState::Kept,
                about: None,
            },
        ),
    ]);

    assert_eq!(missing(&universes), Vec::<&str>::new());
}

#[test]
fn a_series_alone_in_its_world_is_no_universe() {
    let mut library = Library::default();
    library.series.push(series("Low Tide", None));
    let mut knowledge = known(&[]);

    knowledge
        .universes
        .insert("Tide World".to_owned(), vec![part(1, "Low Tide", None)]);
    assert_eq!(tides().in_library(&library, &knowledge, TODAY), []);

    // The catalog was not asked yet.
    knowledge.universes.clear();
    assert_eq!(tides().in_library(&library, &knowledge, TODAY), []);

    knowledge = known(&[]);
    library.series.clear();
    assert_eq!(tides().in_library(&library, &knowledge, TODAY), []);
}

#[test]
fn every_world_of_the_real_list_has_more_than_one_series() {
    let real = Universes::real();

    assert!(real.all().len() > 60);
    for universe in real.all() {
        assert!(universe.series.len() > 1, "{}", universe.name);
        for member in &universe.series {
            assert!((1950..=2030).contains(&member.year), "{member:?}");
        }
    }
}

#[test]
fn no_series_of_the_real_list_is_in_two_worlds() {
    let real = Universes::real();

    for universe in real.all() {
        for member in &universe.series {
            for name in &member.names {
                let found = real.of(name, Some(member.year)).unwrap();
                assert_eq!(found.name, universe.name, "{name}");
            }
        }
    }
    let names: std::collections::HashSet<_> = real.all().iter().map(|one| &one.name).collect();
    assert_eq!(names.len(), real.all().len());
}

#[test]
fn the_series_that_the_owner_asked_about_is_in_the_real_list() {
    let world = Universes::real()
        .of("Marvel's Agent Carter", Some(2015))
        .unwrap();

    assert_eq!(world.name, "Marvel Cinematic Universe");
}
