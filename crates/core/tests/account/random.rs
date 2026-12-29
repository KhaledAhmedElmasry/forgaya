//! Random things happen on some computers and on the website, and then all sync until it
//! is quiet. Each number makes the same story every time.

use std::collections::BTreeSet;

use crate::sides::{Account, Computer, Video, episode};

const EPISODES: u16 = 6;
const STORIES: u64 = 2_000;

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

    fn video(&mut self) -> Video {
        episode(u16::try_from(self.roll(u64::from(EPISODES))).unwrap() + 1)
    }
}

struct Story {
    dice: Dice,
    computers: Vec<Computer>,
    account: Account,
    now: i64,
    told: Vec<String>,
}

impl Story {
    fn new(number: u64) -> Self {
        let mut dice = Dice(number);
        let count = 1 + usize::try_from(dice.roll(3)).unwrap();
        let mut computers = vec![Computer::default(); count];
        for computer in &mut computers {
            if dice.roll(3) == 0 {
                computer.holds_until(1, 2);
            }
        }
        Self {
            dice,
            computers,
            account: Account::default(),
            now: 1_000,
            told: Vec::new(),
        }
    }

    fn with_wrong_clocks(mut self) -> Self {
        for computer in &mut self.computers {
            computer.clock = [0, 0, 5_000, -900][usize::try_from(self.dice.roll(4)).unwrap()];
        }
        self
    }

    fn one_computer(&mut self) -> usize {
        let count = u64::try_from(self.computers.len()).unwrap();
        usize::try_from(self.dice.roll(count)).unwrap()
    }

    /// A file that is on this computer.
    fn file(&mut self, computer: usize) -> Video {
        let video = self.dice.video();
        let here = &self.computers[computer].here;
        let is_double = here.get(&episode(1)).is_some_and(|file| file.last == 2);
        if is_double && video == episode(2) {
            episode(1)
        } else {
            video
        }
    }

    fn time(&mut self) -> i64 {
        self.now += 1 + i64::try_from(self.dice.roll(400)).unwrap();
        self.now
    }

    fn watch_something(&mut self) {
        let now = self.time();
        let number = self.one_computer();
        let video = self.file(number);
        let to = [20, 40, 60, 95][usize::try_from(self.dice.roll(4)).unwrap()];
        let computer = &mut self.computers[number];
        if self.dice.roll(3) == 0 {
            computer.mark(video, true, now);
            self.told.push(format!("{number} marks {video:?}"));
        } else {
            computer.play(video, to, now);
            self.told
                .push(format!("{number} plays {video:?} to {to} at {now}"));
        }
    }

    fn mark_on_the_website(&mut self, watched: bool) {
        let (now, video) = (self.time(), self.dice.video());
        self.account.mark(video, watched, now);
        self.told
            .push(format!("website says {watched} for {video:?} at {now}"));
    }

    fn take_a_mark_away(&mut self) {
        if self.dice.roll(2) == 0 {
            return self.mark_on_the_website(false);
        }
        let now = self.time();
        let number = self.one_computer();
        let video = self.file(number);
        self.computers[number].mark(video, false, now);
        self.told.push(format!("{number} unmarks {video:?}"));
    }

    fn change_the_title_on_the_website(&mut self) {
        if self.dice.roll(2) == 0 {
            self.account.0 = None;
        } else {
            let now = self.time();
            self.account.add_again(now);
        }
        self.told
            .push(format!("website has it: {}", self.account.has()));
    }

    fn sync_one(&mut self) {
        let number = self.one_computer();
        let now = self.time();
        match self.dice.roll(4) {
            0 => {
                self.computers[number].sync_without_an_answer(&mut self.account, now);
                self.told.push(format!("{number} syncs without an answer"));
            }
            1 => {
                // It was closed before it could send.
                self.computers[number].join(&self.account, now, false);
                self.told.push(format!("{number} begins to sync"));
            }
            _ => {
                self.computers[number].sync(&mut self.account, now);
                self.told.push(format!("{number} syncs"));
            }
        }
    }

    /// The match of the title is removed after a sync. It comes back later, with files
    /// that have other names.
    fn lose_the_names(&mut self) {
        let (number, now) = (self.one_computer(), self.time());
        self.computers[number].sync(&mut self.account, now);
        self.computers[number].here.clear();
        self.told.push(format!("{number} loses the names"));
    }

    /// Everyone syncs until nothing changes any more, which has to come soon.
    fn become_quiet(&mut self) {
        for _ in 0..6 {
            let before = (self.account.0.clone(), self.watches());
            for number in 0..self.computers.len() {
                let now = self.time();
                self.computers[number].sync(&mut self.account, now);
            }
            if before == (self.account.0.clone(), self.watches()) {
                for number in 0..self.computers.len() {
                    let now = self.time();
                    let again = self.computers[number].join(&self.account, now, false);
                    assert_eq!(again, forgaya_core::JoinedTitle::default(), "{self}");
                }
                return;
            }
        }
        panic!("it never becomes quiet: {self}");
    }

    fn watches(&self) -> Vec<Vec<(bool, Option<u64>, i64)>> {
        let videos = |computer: &Computer| {
            (1..=EPISODES)
                .map(|number| computer.known(episode(number)))
                .collect()
        };
        self.computers.iter().map(videos).collect()
    }

    fn assert_all_agree(&self) {
        if !self.account.has() {
            return;
        }
        for (number, computer) in self.computers.iter().enumerate() {
            for file in &computer.here {
                let (video, last) = (*file.0, file.1.last);
                let first = video.unwrap().episode;
                let (watched, second, _) = computer.known(video);
                let there = (first..=last).all(|number| self.account.known(episode(number)).0);
                assert_eq!(watched, there, "computer {number}, {video:?}: {self}");
                assert_eq!(
                    second,
                    self.account.known(video).1,
                    "computer {number}, {video:?}: {self}"
                );
            }
            for video in self.account.all().keys() {
                let (watched, second, _) = computer.known(*video);
                let is_in_a_double = [episode(1), episode(2)].contains(video)
                    && computer
                        .here
                        .get(&episode(1))
                        .is_some_and(|file| file.last == 2);
                if !is_in_a_double {
                    assert_eq!((watched, second), self.account.known(*video), "{self}");
                }
            }
        }
    }
}

impl std::fmt::Display for Story {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(formatter, "\n{}", self.told.join("\n"))?;
        writeln!(formatter, "account: {:?}", self.account.0)?;
        for computer in &self.computers {
            writeln!(formatter, "computer: {:?}", computer.here)?;
            writeln!(formatter, "  remembers: {:?}", computer.remembered)?;
        }
        Ok(())
    }
}

#[test]
fn whatever_happens_all_become_the_same() {
    for number in 0..STORIES {
        let mut story = Story::new(number).with_wrong_clocks();
        story.told.push(format!("story {number}"));
        for _ in 0..story.dice.roll(25) {
            match story.dice.roll(10) {
                0..=3 => story.watch_something(),
                4 => story.mark_on_the_website(true),
                5 => story.take_a_mark_away(),
                6 => story.change_the_title_on_the_website(),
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
        let mut story = Story::new(number).with_wrong_clocks();
        story.told.push(format!("story {number}"));
        let mut watched = BTreeSet::new();
        for _ in 0..story.dice.roll(25) {
            match story.dice.roll(10) {
                0..=3 => story.watch_something(),
                4 => story.mark_on_the_website(true),
                5 => story.lose_the_names(),
                6 => {
                    // What no computer has heard of is gone with it.
                    let now = story.time();
                    story.account.add_again(now);
                    story.told.push("website adds it again".to_owned());
                    watched.clear();
                }
                _ => story.sync_one(),
            }
            for computer in &story.computers {
                for (video, file) in &computer.here {
                    if file.watch.watched {
                        let first = video.unwrap().episode;
                        watched.extend(first..=file.last);
                    }
                }
            }
            for (video, known) in story.account.all() {
                watched.extend(known.watched.then_some(video.unwrap().episode));
            }
        }
        story.become_quiet();
        story.assert_all_agree();
        for one in &watched {
            assert!(story.account.known(episode(*one)).0, "{one}: {story}");
        }
    }
}

// When everyone is online, what was done last is what all have.
#[test]
fn with_the_internet_the_last_thing_that_was_done_counts() {
    for number in 0..STORIES {
        let mut story = Story::new(number);
        story.told.push(format!("story {number}"));
        for _ in 0..story.dice.roll(15) {
            let now = story.time();
            let computer = story.one_computer();
            let video = story.file(computer);
            let last = story.computers[computer]
                .here
                .get(&video)
                .map_or(video.unwrap().episode, |file| file.last);
            let expected = match story.dice.roll(4) {
                0 => {
                    let was_watched = story.computers[computer].known(video).0;
                    story.computers[computer].mark(video, true, now);
                    // Marking it once more changes nothing, not even its place.
                    (!was_watched).then_some((true, None))
                }
                1 => {
                    let was_watched = story.computers[computer].known(video).0;
                    story.computers[computer].mark(video, false, now);
                    was_watched.then_some((false, None))
                }
                2 => {
                    story.computers[computer].play(video, 30, now);
                    None
                }
                _ => {
                    story.account.mark(video, true, now);
                    None
                }
            };
            story
                .told
                .push(format!("{computer} {video:?} to {expected:?}"));
            let before = story.computers[computer].known(video);
            story.become_quiet();
            story.assert_all_agree();
            if let Some(expected) = expected {
                for number in video.unwrap().episode..=last {
                    let known = story.account.known(episode(number));
                    // A video that was being watched again keeps its place.
                    assert_eq!(known.0, expected.0, "{story}");
                    assert!(!expected.0 || known == expected, "{story}");
                }
            } else if story.account.has() && last == video.unwrap().episode {
                let after = story.computers[computer].known(video);
                assert!(!before.0 || after.0, "{story}");
                assert!(
                    before.1.is_none() || after.1 == before.1 || after.0,
                    "{story}"
                );
            }
        }
    }
}

// Only what the first computer put there goes, whoever did what before.
#[test]
fn correcting_a_title_leaves_what_others_did() {
    for number in 0..STORIES {
        let mut story = Story::new(number).with_wrong_clocks();
        story.told.push(format!("story {number}"));
        let mut of_others: BTreeSet<Video> = BTreeSet::new();
        for _ in 0..story.dice.roll(15) {
            let now = story.time();
            let watched = story.dice.roll(3) > 0;
            let was_watched =
                |story: &Story, video: &Video| story.account.has() && story.account.known(*video).0;
            let (computer, videos) = if story.dice.roll(3) == 0 {
                let video = story.dice.video();
                (None, vec![video])
            } else {
                let computer = story.one_computer();
                let first = story.file(computer);
                let last = story.computers[computer]
                    .here
                    .get(&first)
                    .map_or(first.unwrap().episode, |file| file.last);
                let videos = (first.unwrap().episode..=last).map(episode).collect();
                (Some(computer), videos)
            };
            story
                .told
                .push(format!("{computer:?} says {watched} for {videos:?}"));
            // Taking a mark away from a file that has none changes nothing.
            let is_change =
                computer.is_none_or(|number| watched || story.computers[number].known(videos[0]).0);
            for video in videos.iter().filter(|_| is_change) {
                if !watched {
                    of_others.remove(video);
                } else if computer != Some(0) && !was_watched(&story, video) {
                    of_others.insert(*video);
                }
            }
            if let Some(number) = computer {
                story.computers[number].mark(videos[0], watched, now);
                if story.dice.roll(2) == 0 {
                    story.computers[number].sync_without_an_answer(&mut story.account, now);
                }
            } else {
                story.account.mark(videos[0], watched, now);
            }
            story.become_quiet();
        }
        if !story.account.has() {
            continue;
        }

        story.computers.truncate(1);
        story.computers[0].correct(|_| true);
        let now = story.time();
        story.computers[0].sync(&mut story.account, now);

        let left = story.account.all().into_iter();
        let left: BTreeSet<_> = left
            .filter_map(|(video, known)| known.watched.then_some(video))
            .collect();
        assert_eq!(left, of_others, "{story}");
    }
}
