//! Random things happen on two computers and on the website, over the real calls and with
//! the real saved data. Then all sync until it is quiet. Each number makes the same story
//! every time. The rules alone are tried with far more stories in `crates/core`.

use std::collections::BTreeSet;

use forgaya_core::{MatchState, TitleKind, VideoKey};

use crate::computer::{Computer, episode, movie};
use crate::pretend::{Number, PretendTrackIt, Trouble, Video};
use crate::{BOATS, TIDE, VIEWER, site};

const STORIES: u64 = 40;
/// No file is these titles.
const WRONG: [u32; 2] = [901, 902];

/// Small numbers that look random (splitmix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (x ^ (x >> 31)) % sides
    }

    fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        let sides = u64::try_from(from.len()).unwrap();
        &from[usize::try_from(self.roll(sides)).unwrap()]
    }
}

struct Story {
    dice: Dice,
    site: PretendTrackIt,
    computers: [Computer; 2],
    clocks: [i64; 2],
    /// Whether the viewer picked a title on each computer. The rules do not touch it then.
    has_picked: [bool; 2],
    now: i64,
    told: Vec<String>,
    /// All that was ever watched, while nobody takes a mark away.
    watched: BTreeSet<(Number, Video)>,
}

fn videos(number: usize) -> Vec<(VideoKey, Vec<(Number, Video)>)> {
    let tide = |name: &str, first: u16, last: u16| {
        let holds = (first..=last).map(|episode| (TIDE, Some((1, episode))));
        (episode(name, 1, first), holds.collect())
    };
    if number == 0 {
        // Its series is in two folders with different names.
        vec![
            (movie("Paper Boats"), vec![(BOATS, None)]),
            tide("Tide", 1, 1),
            tide("Tide", 2, 2),
            tide("Tide", 3, 3),
            tide("The Tide", 3, 3),
            tide("The Tide", 4, 4),
        ]
    } else {
        // It has two episodes in one file, and one that the other does not have.
        vec![
            (movie("The Boats"), vec![(BOATS, None)]),
            tide("Tide", 1, 2),
            tide("Tide", 4, 4),
            tide("Tide", 5, 5),
        ]
    }
}

const FILES: [&[&str]; 2] = [
    &[
        "Tide/Tide S01E01.mkv",
        "Tide/Tide S01E02.mkv",
        "Tide/Tide S01E03.mkv",
        "The Tide/The Tide S01E03.mkv",
        "The Tide/The Tide S01E04.mkv",
    ],
    &[
        "Tide/Tide S01E01-E02.mkv",
        "Tide/Tide S01E04.mkv",
        "Tide/Tide S01E05.mkv",
    ],
];

fn match_all(computer: &mut Computer, number: usize, is_picked: bool) {
    let movie = ["Paper Boats", "The Boats"][number];
    let state = if is_picked {
        MatchState::Picked
    } else {
        MatchState::Sure
    };
    computer.match_to(TitleKind::Movie, movie, BOATS.1, state);
    computer.match_to(TitleKind::Series, "Tide", TIDE.1, state);
    if number == 0 {
        computer.match_to(TitleKind::Series, "The Tide", TIDE.1, MatchState::Sure);
    }
}

impl Story {
    fn new(number: u64) -> Self {
        let site = site();
        let mut dice = Dice(number);
        let computers = [0, 1].map(|number| {
            let mut computer = Computer::new(&site.address);
            computer.add_movies(&[["Paper Boats.mkv", "The Boats.mkv"][number]]);
            computer.add_episodes(FILES[number]);
            match_all(&mut computer, number, false);
            if dice.roll(2) == 0 {
                computer.sign_in(VIEWER);
            }
            computer
        });
        Self {
            has_picked: [false; 2],
            clocks: [0, *dice.pick(&[0, 9_000, -900])],
            dice,
            site,
            computers,
            now: 2_000,
            told: vec![format!("story {number}")],
            watched: BTreeSet::new(),
        }
    }

    fn tell(&mut self, what: String) {
        self.told.push(what);
    }

    fn time(&mut self) -> i64 {
        self.now += 1 + i64::try_from(self.dice.roll(400)).unwrap();
        self.site.set_time(self.now);
        self.now
    }

    fn watch_something(&mut self) {
        let number = usize::from(self.dice.roll(2) == 0);
        let now = self.time() + self.clocks[number];
        let (video, holds) = self.dice.pick(&videos(number)).clone();
        let second = *self.dice.pick(&[20, 40, 60, 95, 100]);
        if second == 100 {
            self.computers[number].mark(&video, true, now);
        } else {
            self.computers[number].play(&video, second, now);
        }
        if second > 90 {
            self.watched.extend(holds);
        }
        self.tell(format!("{number}: {video:?} to {second} at {now}"));
    }

    fn mark_on_the_website(&mut self) {
        self.time();
        let marks = [
            (BOATS, None),
            (TIDE, Some((1, 2))),
            (TIDE, Some((1, 5))),
            (TIDE, Some((2, 1))),
        ];
        let (number, video) = *self.dice.pick(&marks);
        self.site.on_the_website(VIEWER, number, |title| {
            title.watched.insert(video);
        });
        self.watched.insert((number, video));
        self.tell(format!("website: {number:?} {video:?}"));
    }

    fn take_a_mark_away(&mut self) {
        let number = usize::from(self.dice.roll(2) == 0);
        let now = self.time() + self.clocks[number];
        let (video, holds) = self.dice.pick(&videos(number)).clone();
        if self.dice.roll(2) == 0 {
            self.computers[number].mark(&video, false, now);
            self.tell(format!("{number}: {video:?} is not watched"));
        } else {
            for (title, video) in &holds {
                if self.site.title(VIEWER, *title).is_some() {
                    self.site.on_the_website(VIEWER, *title, |title| {
                        title.watched.remove(video);
                    });
                }
            }
            self.tell(format!("website: {holds:?} is not watched"));
        }
    }

    fn remove_on_the_website(&mut self) {
        let number = *self.dice.pick(&[BOATS, TIDE]);
        self.time();
        self.site.remove_on_the_website(VIEWER, number);
        let is_added_again = self.dice.roll(2) == 0;
        if is_added_again {
            self.site.on_the_website(VIEWER, number, |_| {});
        }
        self.tell(format!(
            "website: {number:?} is removed, and added again: {is_added_again}"
        ));
    }

    fn sync_one(&mut self) {
        let number = usize::from(self.dice.roll(2) == 0);
        let now = self.time() + self.clocks[number];
        let trouble = *self.dice.pick(&[
            Trouble::None,
            Trouble::None,
            Trouble::LosesAnswers,
            Trouble::Down,
        ]);
        let computer = &mut self.computers[number];
        if computer.sign_in.is_none() {
            computer.sign_in(VIEWER);
        }
        self.site.be_in(trouble);
        let trackit = computer.trackit();
        let _ = computer.try_sync(&trackit, now).result;
        self.site.be_in(Trouble::None);
        self.tell(format!("{number} syncs with {trouble:?}"));
    }

    /// The viewer changes something in Settings or in the folders.
    fn change_the_library(&mut self) {
        let number = usize::from(self.dice.roll(2) == 0);
        let computer = &mut self.computers[number];
        let what = self.dice.roll(6);
        match what {
            0 => computer.forget_tmdb(),
            1 => match_all(computer, number, self.has_picked[number]),
            4 | 5 => {
                self.has_picked[number] = true;
                let movie = ["Paper Boats", "The Boats"][number];
                let state = MatchState::Picked;
                computer.match_to(TitleKind::Movie, movie, WRONG[0], state);
                computer.match_to(TitleKind::Series, "Tide", WRONG[1], state);
            }
            2 => computer.remove_episodes(&FILES[number][1..]),
            _ => computer.add_episodes(FILES[number]),
        }
        self.tell(format!("{number}: change {what} of the library"));
    }

    fn become_quiet(&mut self) {
        for number in 0..2 {
            let computer = &mut self.computers[number];
            computer.add_episodes(FILES[number]);
            match_all(computer, number, self.has_picked[number]);
            if computer.sign_in.is_none() {
                computer.sign_in(VIEWER);
            }
        }
        for _ in 0..6 {
            let before = self.site.titles(VIEWER);
            let mut has_changed = false;
            for number in 0..2 {
                let now = self.time() + self.clocks[number];
                has_changed |= self.computers[number].sync(now);
            }
            if !has_changed && before == self.site.titles(VIEWER) {
                return;
            }
        }
        panic!("it never becomes quiet: {}", self.told.join("\n"));
    }

    fn assert_all_agree(&self) {
        let story = self.told.join("\n");
        let titles = self.site.titles(VIEWER);
        for number in [("movie", WRONG[0]), ("tv", WRONG[1])] {
            // When both computers had the same wrong title, one added it and the other left
            // it last. Then it stays, and has nothing in it.
            let is_gone = titles.get(&number).is_none_or(|title| {
                let both = self.has_picked == [true, true];
                both && title.watched.is_empty() && title.places.is_empty()
            });
            assert!(is_gone, "{number:?}\n{story}\n{:?}", titles.get(&number));
        }
        for (number, computer) in self.computers.iter().enumerate() {
            for (video, holds) in videos(number) {
                let Some(title) = titles.get(&holds[0].0) else {
                    continue;
                };
                let known = computer.known(&video);
                let is_watched = holds.iter().all(|(_, one)| title.watched.contains(one));
                let second = title.places.get(&holds[0].1).map(|place| place.seconds);
                assert_eq!(
                    known,
                    (is_watched, second),
                    "computer {number}, {video:?}\n{story}\n{title:?}"
                );
            }
        }
    }
}

#[test]
fn whatever_happens_all_become_the_same() {
    for number in 0..STORIES {
        let mut story = Story::new(number);
        for _ in 0..10 + story.dice.roll(20) {
            match story.dice.roll(12) {
                0..=4 => story.watch_something(),
                5 => story.mark_on_the_website(),
                6 => story.take_a_mark_away(),
                7 => story.remove_on_the_website(),
                8 => story.change_the_library(),
                _ => story.sync_one(),
            }
        }
        story.become_quiet();
        story.assert_all_agree();
    }
}

#[test]
fn what_was_watched_anywhere_is_never_lost() {
    for number in 0..STORIES {
        let mut story = Story::new(1_000 + number);
        for _ in 0..10 + story.dice.roll(20) {
            match story.dice.roll(10) {
                0..=4 => story.watch_something(),
                5 => story.mark_on_the_website(),
                6 => story.change_the_library(),
                _ => story.sync_one(),
            }
        }
        story.become_quiet();
        story.assert_all_agree();
        let titles = story.site.titles(VIEWER);
        for (title, video) in &story.watched {
            assert!(
                titles
                    .get(title)
                    .is_some_and(|title| title.watched.contains(video)),
                "{title:?} {video:?}\n{}",
                story.told.join("\n")
            );
        }
    }
}
