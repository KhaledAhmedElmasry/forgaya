//! What stays known about a video, and which episode comes next. All titles are made up.

use std::time::Duration;

use forgaya_core::{
    Episode, EpisodePlace, PlaybackPosition, Progress, Season, Series, TitleKey, VideoKey, Watch,
    episode_after, next_episode,
};

const COPY: &str = "Paper Boats/Paper Boats 1080p.mkv";

/// A place in a video of 100 minutes.
fn minute(minute: u64) -> PlaybackPosition {
    PlaybackPosition::new(Duration::from_mins(minute), Duration::from_mins(100)).unwrap()
}

#[test]
fn stopping_in_the_middle_remembers_the_minute_the_copy_and_the_time() {
    let watch = Watch::default().reached(minute(40), COPY, 1000);

    assert_eq!(
        watch,
        Watch {
            watched: false,
            position: Some(minute(40)),
            version: Some(COPY.to_owned()),
            changed_at: 1000,
            played_at: Some(1000),
            unmarked_at: None,
        }
    );
}

#[test]
fn a_mark_by_hand_does_not_say_that_it_was_played() {
    let marked = Watch::default().marked(true, 1000);
    assert_eq!(marked.played_at, None);

    let played = Watch::default().reached(minute(40), COPY, 1000);
    assert_eq!(played.marked(true, 2000).played_at, Some(1000));
}

#[test]
fn a_finished_video_is_watched_and_starts_from_zero_the_next_time() {
    let watch = Watch::default()
        .reached(minute(89), COPY, 1000)
        .reached(minute(90), COPY, 1060);

    assert!(watch.watched);
    assert_eq!(watch.position, None);
    assert_eq!(watch.changed_at, 1060);
}

#[test]
fn a_video_stays_watched_while_it_is_watched_again() {
    let watch = Watch::default()
        .reached(minute(95), COPY, 1000)
        .reached(minute(10), COPY, 2000);

    assert!(watch.watched);
    assert_eq!(watch.position, Some(minute(10)));
}

#[test]
fn it_is_known_when_the_viewer_took_a_mark_away() {
    let unmarked = Watch::default().marked(true, 1000).marked(false, 2000);
    assert_eq!(unmarked.unmarked_at, Some(2000));

    // Starting it says nothing about the mark, and finishing it does.
    let started = unmarked.reached(minute(10), COPY, 3000);
    assert_eq!(started.unmarked_at, Some(2000));
    assert_eq!(started.clone().marked(true, 4000).unmarked_at, None);
    assert_eq!(started.reached(minute(95), COPY, 4000).unmarked_at, None);
}

#[test]
fn the_very_beginning_is_no_place_to_go_on_from() {
    let watch = Watch::default().reached(minute(0), COPY, 1000);

    assert_eq!(watch.position, None);
    assert!(!watch.watched);
}

#[test]
fn marking_as_watched_leaves_nothing_to_go_on_from() {
    let watch = Watch::default()
        .reached(minute(40), COPY, 1000)
        .marked(true, 2000);

    assert!(watch.watched);
    assert_eq!(watch.position, None);
    assert_eq!(watch.version.as_deref(), Some(COPY));
    assert_eq!(watch.changed_at, 2000);
}

#[test]
fn unmarking_keeps_the_minute_of_a_video_that_is_being_watched_again() {
    let again = Watch::default()
        .reached(minute(95), COPY, 1000)
        .reached(minute(10), COPY, 2000);

    let watch = again.clone().marked(false, 3000);

    assert_eq!(
        watch,
        Watch {
            watched: false,
            changed_at: 3000,
            unmarked_at: Some(3000),
            ..again
        }
    );
}

#[test]
fn marking_what_is_already_so_changes_nothing() {
    let watched = Watch::default().marked(true, 1000);
    let started = Watch::default().reached(minute(40), COPY, 1000);

    assert_eq!(watched.clone().marked(true, 2000), watched);
    assert_eq!(started.clone().marked(false, 2000), started);
}

/// A series from lines such as `1: 1 2 3-4`, which is a season and its files. A season
/// without files is there only as zips.
fn series(seasons: &[&str]) -> Series {
    let number = |text: &str| text.parse::<u16>().unwrap();
    Series {
        title: "Tide".to_owned(),
        year: None,
        seasons: seasons
            .iter()
            .map(|line| {
                let (season, files) = line.split_once(':').unwrap();
                Season {
                    number: number(season),
                    episodes: files
                        .split_whitespace()
                        .map(|file| {
                            let (first, last) = file.split_once('-').unwrap_or((file, file));
                            Episode {
                                first: number(first),
                                last: number(last),
                                versions: Vec::new(),
                            }
                        })
                        .collect(),
                    zips: Vec::new(),
                }
            })
            .collect(),
    }
}

fn place(season: u16, episode: u16) -> EpisodePlace {
    EpisodePlace { season, episode }
}

/// What the viewer did, oldest first.
struct Viewer {
    series: Series,
    progress: Progress,
    now: i64,
}

impl Viewer {
    fn of(seasons: &[&str]) -> Self {
        Self {
            series: series(seasons),
            progress: Progress::default(),
            now: 0,
        }
    }

    fn change(mut self, season: u16, episode: u16, change: impl Fn(Watch, i64) -> Watch) -> Self {
        self.now += 1;
        let key = VideoKey {
            title: TitleKey::from(&self.series),
            episode: Some(place(season, episode)),
        };
        let watch = self.progress.videos.entry(key).or_default();
        *watch = change(watch.clone(), self.now);
        self
    }

    fn finishes(self, season: u16, episode: u16) -> Self {
        self.change(season, episode, |watch, now| {
            watch.reached(minute(97), COPY, now)
        })
    }

    fn starts(self, season: u16, episode: u16) -> Self {
        self.change(season, episode, |watch, now| {
            watch.reached(minute(20), COPY, now)
        })
    }

    /// Marks these as watched by hand, all at the same moment.
    fn ticks(mut self, season: u16, episodes: impl IntoIterator<Item = u16>) -> Self {
        let now = self.now;
        for episode in episodes {
            self.now = now;
            self = self.change(season, episode, |watch, now| watch.marked(true, now));
        }
        self
    }

    fn next(&self) -> Option<(u16, u16)> {
        next_episode(&self.series, &self.progress).map(|place| (place.season, place.episode))
    }
}

#[test]
fn a_new_series_begins_with_its_first_normal_episode() {
    assert_eq!(Viewer::of(&["0: 1", "1: 1 2", "2: 1"]).next(), Some((1, 1)));
    // The first files are not always there.
    assert_eq!(Viewer::of(&["0: 1", "3: 4 5"]).next(), Some((3, 4)));
}

#[test]
fn an_unfinished_episode_goes_on() {
    let viewer = Viewer::of(&["1: 1 2 3"]).finishes(1, 1).starts(1, 2);

    assert_eq!(viewer.next(), Some((1, 2)));
}

#[test]
fn after_an_episode_comes_the_one_after_it_even_if_earlier_ones_were_skipped() {
    let viewer = Viewer::of(&["1: 1 2 3 4 5 6"])
        .finishes(1, 1)
        .finishes(1, 4);

    assert_eq!(viewer.next(), Some((1, 5)));
}

#[test]
fn an_episode_that_was_deleted_after_it_was_watched_still_counts() {
    let mut viewer = Viewer::of(&["0: 1", "1: 1 2 5 6", "2: 1"])
        .finishes(1, 1)
        .finishes(1, 5);
    viewer.series = series(&["0: 1", "1: 1 2 6", "2: 1"]);
    assert_eq!(viewer.next(), Some((1, 6)));

    // One that was not finished can not go on, so the one after it comes.
    let mut viewer = viewer.finishes(1, 6).starts(1, 1);
    viewer.series = series(&["0: 1", "1: 2 6", "2: 1"]);
    assert_eq!(viewer.next(), Some((1, 2)));
}

#[test]
fn after_a_season_comes_the_next_one_that_has_videos() {
    let viewer = Viewer::of(&["1: 1 2", "2:", "3: 1 2"]).finishes(1, 2);

    assert_eq!(viewer.next(), Some((3, 1)));
}

#[test]
fn a_file_with_several_episodes_counts_as_one() {
    let viewer = Viewer::of(&["1: 1-2 2 3"]).finishes(1, 1);

    assert_eq!(viewer.next(), Some((1, 3)));
}

#[test]
fn an_episode_that_was_left_long_ago_does_not_come_back_before_the_next_one() {
    let viewer = Viewer::of(&["1: 1 2 3 4 5"])
        .starts(1, 2)
        .finishes(1, 3)
        .finishes(1, 4);

    assert_eq!(viewer.next(), Some((1, 5)));
}

#[test]
fn episodes_that_were_watched_before_are_passed_over() {
    let viewer = Viewer::of(&["1: 1 2 3 4"])
        .finishes(1, 2)
        .finishes(1, 3)
        .finishes(1, 1);

    assert_eq!(viewer.next(), Some((1, 4)));
}

#[test]
fn several_episodes_marked_at_the_same_moment_go_on_after_the_last_of_them() {
    let viewer = Viewer::of(&["1: 1 2 3 4"]).ticks(1, [3, 1, 2]);

    assert_eq!(viewer.next(), Some((1, 4)));
}

#[test]
fn a_tick_on_an_earlier_episode_does_not_move_the_viewer_back() {
    let viewer = Viewer::of(&["1: 1 2 3 4", "2: 1 2 3 4"]);

    // In the middle of one, and after one.
    let viewer = viewer.starts(2, 2);
    assert_eq!(viewer.next(), Some((2, 2)));
    let viewer = viewer.ticks(1, [2]);
    assert_eq!(viewer.next(), Some((2, 2)));
    let viewer = viewer.finishes(2, 2).ticks(1, [1, 4]);
    assert_eq!(viewer.next(), Some((2, 3)));

    // Without anything that was played, the furthest tick says where they are.
    let viewer = Viewer::of(&["1: 1 2 3 4 5"]).ticks(1, [3]).ticks(1, [1]);
    assert_eq!(viewer.next(), Some((1, 4)));
}

#[test]
fn a_tick_on_a_later_episode_moves_the_viewer_on() {
    let viewer = Viewer::of(&["1: 1 2 3 4 5"]).starts(1, 2);

    // Also on the one that they are in.
    let viewer = viewer.ticks(1, [2]);
    assert_eq!(viewer.next(), Some((1, 3)));
    let viewer = viewer.ticks(1, [4]);
    assert_eq!(viewer.next(), Some((1, 5)));
}

#[test]
fn what_is_played_after_a_tick_says_where_the_viewer_is() {
    let viewer = Viewer::of(&["1: 1 2 3 4 5"]).ticks(1, [4]).starts(1, 2);

    assert_eq!(viewer.next(), Some((1, 2)));
}

#[test]
fn after_the_last_episode_come_those_that_were_skipped() {
    let viewer = Viewer::of(&["1: 1 2 3", "2: 1"])
        .finishes(1, 1)
        .finishes(2, 1);

    assert_eq!(viewer.next(), Some((1, 2)));
}

#[test]
fn nothing_is_next_when_all_normal_episodes_are_watched() {
    let viewer = Viewer::of(&["0: 1", "1: 1 2"])
        .finishes(1, 1)
        .finishes(1, 2);

    assert_eq!(viewer.next(), None);
    assert_eq!(Viewer::of(&["1:"]).next(), None);
}

#[test]
fn an_episode_that_is_being_watched_again_goes_on() {
    let viewer = Viewer::of(&["1: 1 2"])
        .finishes(1, 1)
        .finishes(1, 2)
        .starts(1, 1);

    assert_eq!(viewer.next(), Some((1, 1)));
}

#[test]
fn specials_go_on_only_while_the_viewer_is_in_them() {
    let viewer = Viewer::of(&["0: 1 2 3", "1: 1 2"]).finishes(1, 1);

    let viewer = viewer.starts(0, 1);
    assert_eq!(viewer.next(), Some((0, 1)));
    let viewer = viewer.finishes(0, 1);
    assert_eq!(viewer.next(), Some((0, 2)));
    // After the last special it goes back to where the seasons were left.
    let viewer = viewer.finishes(0, 3);
    assert_eq!(viewer.next(), Some((1, 2)));
}

#[test]
fn a_tick_never_leads_into_the_specials_or_out_of_them() {
    let viewer = Viewer::of(&["0: 1 2 3", "1: 1 2 3", "2: 1"]);

    let viewer = viewer.finishes(1, 2).ticks(0, [1]);
    assert_eq!(viewer.next(), Some((1, 3)));

    let viewer = viewer.finishes(0, 2).ticks(1, [1]);
    assert_eq!(viewer.next(), Some((0, 3)));
    // This one is further than where they were in the seasons, so they left the specials.
    let viewer = viewer.ticks(1, [3]);
    assert_eq!(viewer.next(), Some((2, 1)));
}

#[test]
fn a_title_that_was_taken_out_of_continue_watching_comes_back_when_it_is_played() {
    let mut viewer = Viewer::of(&["1: 1 2 3"]).finishes(1, 1);
    let title = TitleKey::from(&viewer.series);
    let is_put_away = |viewer: &Viewer| viewer.progress.is_put_away(&title);
    assert!(!is_put_away(&viewer));

    viewer.progress.put_away.insert(title.clone(), viewer.now);
    assert!(is_put_away(&viewer));

    // A mark by hand is no playing.
    let viewer = viewer.ticks(1, [2]);
    assert!(is_put_away(&viewer));
    let viewer = viewer.starts(1, 3);
    assert!(!is_put_away(&viewer));
}

#[test]
fn a_series_that_is_only_specials_plays_them() {
    let viewer = Viewer::of(&["0: 1 2"]);
    assert_eq!(viewer.next(), Some((0, 1)));

    let viewer = viewer.finishes(0, 1);
    assert_eq!(viewer.next(), Some((0, 2)));
    assert_eq!(viewer.finishes(0, 2).next(), None);
}

#[test]
fn the_episode_after_one_is_the_next_file_and_never_a_special() {
    let tide = series(&["0: 1 2", "1: 1-2 2 3", "2:", "3: 5"]);
    let after = |season, episode| episode_after(&tide, place(season, episode));

    assert_eq!(after(1, 1), Some(place(1, 3)));
    assert_eq!(after(1, 3), Some(place(3, 5)));
    assert_eq!(after(3, 5), None);
    assert_eq!(after(0, 1), Some(place(0, 2)));
    assert_eq!(after(0, 2), None);
    // Its file is gone, but its place still says what follows.
    assert_eq!(after(2, 9), Some(place(3, 5)));
}
