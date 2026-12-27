//! The series folder, in the shapes people really keep it in. All titles are made up.

mod common;

use common::{files, unclear};
use forgaya_core::{Library, UnclearReason, sort_library};

fn series(paths: &[&str]) -> Library {
    sort_library(&[], &files(paths))
}

/// Each season as `Title S1: 1 2 3-4 5x2`.
fn seasons(library: &Library) -> Vec<String> {
    library
        .series
        .iter()
        .flat_map(|series| {
            series.seasons.iter().map(move |season| {
                let episodes: Vec<_> = season
                    .episodes
                    .iter()
                    .map(|episode| {
                        let range = if episode.first == episode.last {
                            String::new()
                        } else {
                            format!("-{}", episode.last)
                        };
                        let copies = match episode.versions.len() {
                            1 => String::new(),
                            n => format!("x{n}"),
                        };
                        format!("{}{range}{copies}", episode.first)
                    })
                    .collect();
                format!(
                    "{} S{}: {}",
                    series.title,
                    season.number,
                    episodes.join(" ")
                )
            })
        })
        .collect()
}

#[test]
fn episodes_may_sit_in_the_season_or_in_a_folder_each() {
    let library = series(&[
        "7-2-7/Season 9/7-2-7 S9E10.mp4",
        "7-2-7/Season 9/7-2-7 S9E14.mp4",
        "7-2-7/Season 10/7-2-7.S10E03.1080p..mkv",
        "Tide/Season 1/Tide.S01E01/Tide.S01E01.Glorious.Morning..mkv",
        "Tide/Season 1/Tide.S01E02/Tide.S01E02.1893..mkv",
        "Tide/poster.jpg",
    ]);

    assert_eq!(
        seasons(&library),
        ["7-2-7 S9: 10 14", "7-2-7 S10: 3", "Tide S1: 1 2"]
    );
    assert_eq!(unclear(&library), []);
}

#[test]
fn release_folders_inside_a_season_are_one_season() {
    let library = series(&[
        "Harbour Nine Nine/Season 1/[Part 1] Harbour Nine-Nine (2013) Season 1 S01 (1080p x265)/Harbour Nine-Nine (2013) - S01E01 - Pilot (1080p).mkv",
        "Harbour Nine Nine/Season 1/[Part 2] Harbour Nine-Nine (2013) Season 1 S01 (1080p x265)/Harbour Nine-Nine (2013) - S01E12 - Bandit (1080p).mkv",
        "Vision/Season 1/Vision (2026) S01E06 Deadlock 1080p [Org DDP 5.1 ~ 192Kbps] ESub.mkv - SomeDrive V3.mkv",
    ]);

    assert_eq!(
        seasons(&library),
        ["Harbour Nine Nine S1: 1 12", "Vision S1: 6"]
    );
    assert_eq!(library.series[0].year, Some(2013));
    assert_eq!(library.series[1].year, Some(2026));
}

#[test]
fn seasons_in_folders_of_their_own_are_joined() {
    let library = series(&[
        "Harbour.Lights.S01.1080p.WEB-DL/Harbour.Lights.S01E01.mkv",
        "Harbour.Lights.S02.1080p.WEB-DL/Harbour.Lights.S02E01.mkv",
        "Harbour Lights/Specials/01 - Christmas.mkv",
        "Harbour.Lights.S03E01.mkv",
    ]);

    assert_eq!(
        seasons(&library),
        [
            "Harbour Lights S0: 1",
            "Harbour Lights S1: 1",
            "Harbour Lights S2: 1",
            "Harbour Lights S3: 1",
        ]
    );
}

#[test]
fn the_folder_gives_the_season_when_the_file_does_not() {
    let library = series(&[
        "Tide/Season 2/01.mkv",
        "Tide/Season 2/02 - The Lamp Room.mkv",
        "Tide/Season 2/Tide - 03.mkv",
        "Tide/Season 2/Episode 4.mkv",
        "البحر/الموسم الأول/الحلقة ١.mp4",
        "البحر/الموسم الأول/الحلقة ٢.mp4",
    ]);

    assert_eq!(seasons(&library), ["Tide S2: 1 2 3 4", "البحر S1: 1 2"]);
}

#[test]
fn a_series_without_season_folders_is_season_one() {
    let library = series(&["Tide/Tide - 01.mkv", "Tide/Tide - 02.mkv"]);

    assert_eq!(seasons(&library), ["Tide S1: 1 2"]);
}

#[test]
fn old_names_that_join_season_and_episode_are_split() {
    let library = series(&[
        "Tide/Season 1/tide.101.hdtv.avi",
        "Tide/Season 1/tide.102.hdtv.avi",
        "Long Tide/Season 1/Long Tide - 099.mkv",
        "Long Tide/Season 1/Long Tide - 100.mkv",
        "Long Tide/Season 1/Long Tide - 101.mkv",
    ]);

    assert_eq!(
        seasons(&library),
        ["Long Tide S1: 99 100 101", "Tide S1: 1 2"]
    );
}

#[test]
fn copies_and_double_episodes_are_kept() {
    let library = series(&[
        "Tide/Season 1/Tide.S01E01.720p.mkv",
        "Tide/Season 1/Tide.S01E01.1080p.mkv",
        "Tide/Season 1/Tide.S01E02E03.mkv",
    ]);

    assert_eq!(seasons(&library), ["Tide S1: 1x2 2-3"]);
}

#[test]
fn nothing_that_might_be_an_episode_disappears_silently() {
    let library = series(&[
        "Tide/Season 1/Tide.S01E01.mkv",
        "Tide/Season 1/Tide.S01E01-sample.mkv",
        "Tide/Season 1/the lost tape.mkv",
        "Tide/The Long Night/05.mkv",
        "Tide/Season 1/tide-first-season_arabic.zip",
        "Tide/Big bundle.zip",
    ]);

    assert_eq!(seasons(&library), ["Tide S1: 1"]);
    assert_eq!(
        unclear(&library),
        [
            ("Tide/Big bundle.zip", UnclearReason::Zipped),
            ("Tide/Season 1/the lost tape.mkv", UnclearReason::NoEpisode),
            ("Tide/The Long Night/05.mkv", UnclearReason::NoSeason),
        ]
    );
}

#[test]
fn subtitles_go_to_their_own_episode() {
    let library = series(&[
        "H.A.R.P/Season 2/H.A.R.P.-S2E04-1080P.mp4",
        "H.A.R.P/Season 2/H.A.R.P.-S2E05-1080P.mp4",
        "H.A.R.P/Season 2/subtitles/S2E04.srt",
        "H.A.R.P/Season 2/subtitles/S2E05.srt",
        "H.A.R.P/Season 2/subtitles/S2E06.srt",
        "Tide/Season 1/Tide.S01E01/Tide.S01E01.mkv",
        "Tide/Season 1/Tide.S01E01/English.srt",
        "Tide/Season 1/Tide.S01E02/Tide.S01E02.mkv",
        "Tide/Season 1/Tide.S01E02/English.srt",
    ]);

    let subtitles: Vec<_> = library
        .series
        .iter()
        .flat_map(|series| &series.seasons)
        .flat_map(|season| &season.episodes)
        .map(|episode| episode.versions[0].subtitles.join(", "))
        .collect();
    assert_eq!(
        subtitles,
        [
            "H.A.R.P/Season 2/subtitles/S2E04.srt",
            "H.A.R.P/Season 2/subtitles/S2E05.srt",
            "Tide/Season 1/Tide.S01E01/English.srt",
            "Tide/Season 1/Tide.S01E02/English.srt",
        ]
    );
}

#[test]
fn a_season_that_is_only_there_as_a_zip_is_kept_and_marked() {
    let library = series(&[
        "Old Riders/Big Old Riders (2008) S01 (1080p).zip",
        "Old Riders/Big Old Riders (2008) S02 (1080p).zip",
        "Tide/Season 1/Tide.S01E01.mkv",
        "Tide/Season 1/Big Copy of Tide Season 1 S01.zip",
        "Tide/Season 1/Tide S1.zip",
        "Tide/Season 2/Big pack.zip",
        "Tide/Season 3/tide-third-season_arabic.zip",
    ]);

    let zipped: Vec<_> = library
        .series
        .iter()
        .flat_map(|series| {
            series
                .seasons
                .iter()
                .map(|season| (series.title.as_str(), season.number, season.zips.len()))
        })
        .collect();
    assert_eq!(
        zipped,
        [
            ("Old Riders", 1, 1),
            ("Old Riders", 2, 1),
            ("Tide", 1, 0),
            ("Tide", 2, 1),
        ]
    );
    assert_eq!(library.series[0].year, Some(2008));
    assert_eq!(unclear(&library), []);
}

#[test]
fn a_subtitle_may_write_its_number_without_a_code() {
    let library = series(&[
        "Tide/Season 1/Tide.S01E01.mkv",
        "Tide/Season 1/Tide.S01E02.mkv",
        "Tide/Season 1/Subs/02.srt",
    ]);

    let episodes = &library.series[0].seasons[0].episodes;
    assert_eq!(episodes[0].versions[0].subtitles, [] as [&str; 0]);
    assert_eq!(
        episodes[1].versions[0].subtitles,
        ["Tide/Season 1/Subs/02.srt"]
    );
}
