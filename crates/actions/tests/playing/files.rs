//! Which file is played, and under which name its progress is saved.

use std::path::{Path, PathBuf};

use forgaya_actions::{
    LibraryFolders, ProgressStore, VideoMissing, VideoToPlay, WantedVideo, find_video, put_away,
    set_watched,
};
use forgaya_core::{
    CatalogTitle, EpisodePlace, FoundFile, Knowledge, KnownTitle, Library, MatchState, Progress,
    SameTitles, TitleKey, TitleKind, VideoKey, Watch, join_same_titles, sort_library,
};

use crate::fakes::{FakeProgress, second};

struct Shelf {
    library: Library,
    same: SameTitles,
}

/// `The Paper Boats` and `Paper Boats` are the same movie, and so are the two folders
/// of `Tide`.
fn shelf() -> Shelf {
    let files = |paths: &[&str]| -> Vec<_> {
        paths
            .iter()
            .map(|path| FoundFile {
                path: (*path).to_owned(),
                size: 900_000_000,
                modified: 0,
            })
            .collect()
    };
    let library = sort_library(
        &files(&[
            "Paper Boats/Paper Boats 720p.mkv",
            "Paper Boats/Paper Boats 1080p.mkv",
            "The Paper Boats.mkv",
            "Quiet Engines/Quiet Engines.mkv",
            "Quiet Engines/Quiet Engines.ar.srt",
            "Quiet Engines/Subs/English.srt",
        ]),
        &files(&[
            "Tide/Season 1/Tide S01E01.mkv",
            "Tide/Season 1/Tide S01E02-E03.mkv",
            "Tide Again/Season 1/Tide Again S01E01.mkv",
        ]),
    );
    let is_same = |id| KnownTitle {
        state: MatchState::Sure,
        about: Some(CatalogTitle {
            id,
            ..CatalogTitle::default()
        }),
    };
    let knowledge = Knowledge {
        titles: [
            (boats(), is_same(5)),
            (the_boats(), is_same(5)),
            (tide(), is_same(6)),
            (tide_again(), is_same(6)),
        ]
        .into(),
        ..Knowledge::default()
    };
    let (_, same) = join_same_titles(library.clone(), &knowledge, &Progress::default());
    Shelf { library, same }
}

fn boats() -> TitleKey {
    TitleKey::new(TitleKind::Movie, "Paper Boats", None)
}

fn the_boats() -> TitleKey {
    TitleKey::new(TitleKind::Movie, "The Paper Boats", None)
}

fn engines() -> TitleKey {
    TitleKey::new(TitleKind::Movie, "Quiet Engines", None)
}

fn tide() -> TitleKey {
    TitleKey::new(TitleKind::Series, "Tide", None)
}

fn tide_again() -> TitleKey {
    TitleKey::new(TitleKind::Series, "Tide Again", None)
}

fn movie(title: TitleKey) -> VideoKey {
    VideoKey {
        title,
        episode: None,
    }
}

fn episode(title: TitleKey, episode: u16) -> VideoKey {
    VideoKey {
        title,
        episode: Some(EpisodePlace { season: 1, episode }),
    }
}

fn played_last(version: &str) -> Watch {
    Watch::default().reached(second(40), version, 1000)
}

/// Finds a video on a disk without the files in `gone`.
fn find(
    video: VideoKey,
    version: Option<&str>,
    watch: &Watch,
    gone: &[&str],
) -> Result<VideoToPlay, VideoMissing> {
    let folders = LibraryFolders {
        main: PathBuf::from("/media"),
        movies: "Films".to_owned(),
        series: "Shows".to_owned(),
    };
    let Shelf { library, same } = shelf();
    let is_there = |file: &Path| !gone.iter().any(|gone| file.ends_with(gone));

    find_video(
        &library,
        &same,
        &folders,
        &WantedVideo {
            video,
            version: version.map(str::to_owned),
        },
        watch,
        &is_there,
    )
}

fn found(video: VideoKey, version: Option<&str>, watch: &Watch, gone: &[&str]) -> String {
    find(video, version, watch, gone).unwrap().version
}

const SMALL: &str = "Paper Boats/Paper Boats 720p.mkv";
const LARGE: &str = "Paper Boats/Paper Boats 1080p.mkv";
const OTHER: &str = "The Paper Boats.mkv";

#[test]
fn it_plays_the_copy_that_was_picked() {
    for copy in [SMALL, LARGE, OTHER] {
        let version = found(movie(boats()), Some(copy), &played_last(SMALL), &[]);
        assert_eq!(version, copy);
    }
}

#[test]
fn it_goes_on_with_the_copy_that_was_played_last() {
    for copy in [SMALL, LARGE, OTHER] {
        let version = found(movie(boats()), None, &played_last(copy), &[]);
        assert_eq!(version, copy);
    }
}

#[test]
fn if_the_copy_that_was_played_last_is_gone_another_one_goes_on() {
    let removed = "Paper Boats/Paper Boats 480p.mkv";
    let watch = played_last(removed);

    // The screens may ask for no copy, or still for the one that was removed.
    for asked in [None, Some(removed)] {
        assert_eq!(found(movie(boats()), asked, &watch, &[]), SMALL);
    }
    // The last check of the folders does not know yet that this one is gone.
    let watch = played_last(LARGE);
    assert_eq!(found(movie(boats()), None, &watch, &[LARGE]), SMALL);
}

#[test]
fn a_file_that_is_not_there_is_named_with_its_whole_path() {
    let missing = find(movie(boats()), Some(SMALL), &Watch::default(), &[SMALL]);
    assert_eq!(
        Path::new(&missing.unwrap_err().0),
        Path::new("/media/Films/Paper Boats/Paper Boats 720p.mkv")
    );

    let missing = find(
        episode(tide(), 2),
        None,
        &Watch::default(),
        &["Tide S01E02-E03.mkv"],
    );
    assert_eq!(
        Path::new(&missing.unwrap_err().0),
        Path::new("/media/Shows/Tide/Season 1/Tide S01E02-E03.mkv")
    );
}

#[test]
fn only_files_of_that_title_are_ever_played() {
    for path in [
        "/etc/passwd",
        "../secret.mkv",
        "Paper Boats/../../secret.mkv",
        "Quiet Engines/Quiet Engines.mkv",
        "",
    ] {
        let answer = find(movie(boats()), Some(path), &Watch::default(), &[]);
        assert_eq!(answer, Err(VideoMissing(path.to_owned())), "{path}");
    }

    for unknown in [
        movie(TitleKey::new(TitleKind::Movie, "Copper Tide", None)),
        episode(tide(), 7),
        movie(tide()),
    ] {
        assert!(find(unknown, None, &Watch::default(), &[]).is_err());
    }
}

#[test]
fn an_english_subtitle_comes_first_of_all_that_belong_to_the_video() {
    let video = find(movie(engines()), None, &Watch::default(), &[]).unwrap();

    assert_eq!(
        video.file,
        Path::new("/media/Films/Quiet Engines/Quiet Engines.mkv")
    );
    assert_eq!(
        video.subtitles,
        [
            Path::new("/media/Films/Quiet Engines/Subs/English.srt"),
            Path::new("/media/Films/Quiet Engines/Quiet Engines.ar.srt"),
        ]
    );
}

// So it stays right if the match was wrong and they are shown as two again.
#[test]
fn progress_is_saved_under_the_name_of_the_file_that_plays() {
    let name = |version| {
        find(movie(boats()), Some(version), &Watch::default(), &[])
            .unwrap()
            .name
    };

    assert_eq!(name(SMALL), movie(boats()));
    assert_eq!(name(OTHER), movie(the_boats()));
}

#[test]
fn marking_a_joined_title_counts_for_each_of_its_files() {
    let Shelf { library, same } = shelf();
    let mut store = FakeProgress::default();
    let videos = [
        movie(boats()),
        episode(tide(), 1),
        episode(tide(), 2),
        // This one is not in the folders any more.
        episode(tide(), 9),
    ];

    set_watched(&mut store, &library, &same, &videos, true, 1000).unwrap();

    let mut marked: Vec<_> = store.progress().unwrap().videos.into_iter().collect();
    marked.sort_by(|(a, _), (b, _)| a.cmp(b));
    assert!(marked.iter().all(|(_, watch)| watch.watched));
    let names: Vec<_> = marked.into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            movie(boats()),
            movie(the_boats()),
            episode(tide(), 1),
            episode(tide(), 2),
            episode(tide(), 9),
            episode(tide_again(), 1),
        ]
    );

    set_watched(&mut store, &library, &same, &videos[..1], false, 2000).unwrap();

    for name in [boats(), the_boats()] {
        assert!(!store.progress.about(&movie(name)).watched);
    }
    assert!(store.progress.about(&episode(tide(), 1)).watched);
}

#[test]
fn a_title_is_put_away_under_each_of_its_names() {
    let Shelf { library, same } = shelf();
    let mut store = FakeProgress::default();
    let videos = [episode(tide(), 1), movie(boats())];
    set_watched(&mut store, &library, &same, &videos, true, 1000).unwrap();

    put_away(&mut store, &same, &tide(), 2000).unwrap();

    let progress = store.progress().unwrap();
    let names: Vec<_> = progress.put_away.keys().cloned().collect();
    assert_eq!(names, [tide(), tide_again()]);
    assert!(progress.is_put_away(&tide()));
    assert!(!progress.is_put_away(&boats()));
}
