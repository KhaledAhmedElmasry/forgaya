//! The seasons and episodes that are out and that the viewer does not have, with made-up
//! series.

use forgaya_core::{
    CatalogTitle, Episode, GuideEpisode, Knowledge, KnownTitle, Library, MatchState,
    MissingEpisodes, Season, Series, TitleKey, Unclear, UnclearReason, VideoFile,
};

const TODAY: &str = "2026-12-29";
const HARBOR: u32 = 7;

fn file(path: String) -> VideoFile {
    VideoFile {
        path,
        size: 1,
        modified: 0,
        subtitles: Vec::new(),
    }
}

/// A series with these files. The last number is for a file with several episodes.
fn series(title: &str, files: &[(u16, u16, u16)]) -> Series {
    let mut seasons: Vec<Season> = Vec::new();
    for &(number, first, last) in files {
        let episode = Episode {
            first,
            last,
            versions: vec![file(format!("{title}/Season {number}/E{first}.mkv"))],
        };
        match seasons.iter_mut().find(|season| season.number == number) {
            Some(season) => season.episodes.push(episode),
            None => seasons.push(Season {
                number,
                episodes: vec![episode],
                zips: Vec::new(),
            }),
        }
    }
    Series {
        title: title.to_owned(),
        year: None,
        seasons,
    }
}

fn out(season: u16, number: u16) -> GuideEpisode {
    on(season, number, "2020-01-01")
}

fn on(season: u16, number: u16, date: &str) -> GuideEpisode {
    GuideEpisode {
        season,
        number,
        title: Some(format!("Tide {season}.{number}")),
        released: (!date.is_empty()).then(|| date.to_owned()),
    }
}

/// Two seasons of three episodes, a third one of two, and a special.
fn guide() -> Vec<GuideEpisode> {
    vec![
        out(0, 1),
        out(1, 1),
        out(1, 2),
        out(1, 3),
        out(2, 1),
        out(2, 2),
        out(2, 3),
        out(3, 1),
        out(3, 2),
    ]
}

fn state(knowledge: &mut Knowledge, series: &Series, state: MatchState, id: Option<u32>) {
    let about = id.map(|id| CatalogTitle {
        id,
        title: series.title.clone(),
        ..CatalogTitle::default()
    });
    let known = KnownTitle { state, about };
    knowledge.titles.insert(TitleKey::from(series), known);
}

/// The catalog is sure of the first series, and has this guide of it.
fn known(library: &Library, guide: Vec<GuideEpisode>) -> Knowledge {
    let mut knowledge = Knowledge::default();
    state(
        &mut knowledge,
        &library.series[0],
        MatchState::Sure,
        Some(HARBOR),
    );
    knowledge.guides.insert(HARBOR, guide);
    knowledge
}

type Found = Vec<(u16, bool, Vec<u16>)>;

/// The missing episodes of the first series: the season, whether all of it is missing, and
/// the numbers.
fn missing(library: &Library, knowledge: &Knowledge) -> Found {
    MissingEpisodes::of(library, knowledge, TODAY)
        .in_series(&library.series[0])
        .into_iter()
        .map(|season| {
            let numbers = season.episodes.iter().map(|episode| episode.number);
            (season.number, season.is_whole, numbers.collect())
        })
        .collect()
}

fn with(files: &[(u16, u16, u16)], guide: Vec<GuideEpisode>) -> Found {
    let library = Library {
        series: vec![series("Harbor", files)],
        ..Library::default()
    };
    missing(&library, &known(&library, guide))
}

#[test]
fn episodes_and_whole_seasons_that_no_file_has_are_missing() {
    let found = with(&[(1, 1, 1), (1, 3, 3), (3, 1, 1), (3, 2, 2)], guide());

    assert_eq!(found, [(1, false, vec![2]), (2, true, vec![1, 2, 3])]);
}

#[test]
fn a_missing_episode_keeps_its_name() {
    let library = Library {
        series: vec![series("Harbor", &[(1, 1, 1)])],
        ..Library::default()
    };
    let knowledge = known(&library, vec![out(1, 1), out(1, 2)]);

    let found = MissingEpisodes::of(&library, &knowledge, TODAY).in_series(&library.series[0]);

    assert_eq!(found[0].episodes, [out(1, 2)]);
}

#[test]
fn one_file_can_hold_several_episodes() {
    assert_eq!(
        with(&[(1, 1, 3)], vec![out(1, 1), out(1, 2), out(1, 3)]),
        []
    );
}

#[test]
fn what_is_not_out_yet_is_not_missing() {
    let guide = vec![
        out(1, 1),
        on(1, 2, TODAY),
        on(1, 3, "2026-12-30"),
        on(1, 4, ""),
        on(2, 1, "2027-03-01"),
    ];

    assert_eq!(with(&[(1, 1, 1)], guide), [(1, false, vec![2])]);
}

#[test]
fn specials_are_never_missing() {
    let guide = vec![out(0, 1), out(0, 2), out(1, 1)];

    assert_eq!(with(&[(0, 1, 1), (1, 1, 1)], guide), []);
}

// Some number all episodes from 1 on, where the catalog begins anew each season. Then
// the numbers say nothing about what is missing.
#[test]
fn nothing_is_missing_from_a_series_with_other_numbers() {
    assert_eq!(with(&[(1, 1, 1), (1, 7, 7)], guide()), []);
    assert_eq!(with(&[(1, 1, 1), (9, 1, 1)], guide()), []);
}

#[test]
fn a_last_episode_that_the_catalog_counts_as_one_does_not_hide_the_others() {
    assert_eq!(
        with(
            &[(1, 1, 1), (1, 3, 4)],
            vec![out(1, 1), out(1, 2), out(1, 3)]
        ),
        [(1, false, vec![2])]
    );
}

#[test]
fn a_season_that_is_zipped_is_there() {
    let mut library = Library {
        series: vec![series("Harbor", &[(1, 1, 1), (1, 2, 2), (1, 3, 3)])],
        ..Library::default()
    };
    library.series[0].seasons.push(Season {
        number: 2,
        episodes: Vec::new(),
        zips: vec!["Harbor/Season 2.zip".to_owned()],
    });
    let knowledge = known(&library, guide());

    assert_eq!(missing(&library, &knowledge), [(3, true, vec![1, 2])]);
}

// A video that nobody understands could be the one that seems to be missing.
#[test]
fn nothing_is_missing_while_a_video_in_its_folder_is_unclear() {
    let mut library = Library {
        series: vec![series("Harbor", &[(1, 1, 1)])],
        ..Library::default()
    };
    let knowledge = known(&library, guide());
    let unclear = |path: &str| Unclear {
        path: path.to_owned(),
        reason: UnclearReason::NoEpisode,
    };

    library.unclear = vec![unclear("Harbor/Season 1/the storm.mkv")];
    assert_eq!(missing(&library, &knowledge), []);

    library.unclear = vec![unclear("Other/the storm.mkv"), unclear("Harbor.mkv")];
    assert_eq!(missing(&library, &knowledge).len(), 3);
}

#[test]
fn nothing_is_missing_while_another_folder_could_be_the_same_series() {
    let library = Library {
        series: vec![
            series("Harbor", &[(1, 1, 1)]),
            series("Harbor The Second Season", &[(2, 1, 1)]),
        ],
        ..Library::default()
    };
    let mut knowledge = known(&library, guide());

    assert_eq!(
        missing(&library, &knowledge),
        [],
        "it waits for the catalog"
    );

    state(&mut knowledge, &library.series[1], MatchState::Kept, None);
    assert_eq!(
        missing(&library, &knowledge).len(),
        3,
        "the viewer said that it is another"
    );

    state(
        &mut knowledge,
        &library.series[1],
        MatchState::Sure,
        Some(8),
    );
    assert_eq!(missing(&library, &knowledge).len(), 3, "it is another one");
}

#[test]
fn nothing_is_missing_from_a_series_that_the_catalog_is_not_sure_of() {
    let library = Library {
        series: vec![series("Harbor", &[(1, 1, 1)])],
        ..Library::default()
    };
    let mut knowledge = known(&library, guide());
    knowledge.guides.clear();
    assert_eq!(missing(&library, &knowledge), []);

    assert_eq!(missing(&library, &Knowledge::default()), []);
}
