//! Random things happen on two computers and with the buttons of the website. Then all
//! sync until it is quiet. Each number makes the same story every time, but not at the
//! same moments, because the real TrackIt has the real time.

use crate::computer::Computer;
use crate::{TIDE, Viewer, now, tide};

const STORIES: u64 = 15;
const STEPS: usize = 25;

/// Small numbers that look random (splitmix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((x ^ (x >> 31)) % sides).unwrap()
    }
}

#[test]
fn whatever_happens_all_become_the_same() {
    for number in 0..STORIES {
        let Some(viewer) = Viewer::new() else { return };
        let mut computers = [viewer.computer(), viewer.computer()];
        let mut dice = Dice(number);
        let steps: Vec<_> = (0..STEPS)
            .map(|_| step(&viewer, &mut computers, &mut dice))
            .collect();
        become_quiet(&viewer, &mut computers);

        if viewer.website.title("tv", TIDE).is_null() {
            continue;
        }
        // A new computer knows only what the account says.
        let mut new = viewer.computer();
        new.sync(now());
        for video in (1..=4).map(tide) {
            let known = new.known(&video);
            for computer in &computers {
                let story = format!("story {number}, {video:?}:\n{}", steps.join("\n"));
                assert_eq!(computer.known(&video), known, "{story}");
            }
        }
    }
}

fn step(viewer: &Viewer, computers: &mut [Computer; 2], dice: &mut Dice) -> String {
    let website = &viewer.website;
    let is_there = !website.title("tv", TIDE).is_null();
    let number = dice.roll(2);
    let computer = &mut computers[number];
    let episode = [1, 2, 3, 4][dice.roll(4)];
    let what = dice.roll(10);
    match what {
        0 | 1 => computer.play(&tide(episode), [20, 50, 95][dice.roll(3)], now()),
        2 => computer.mark(&tide(episode), true, now()),
        3 => computer.mark(&tide(episode), false, now()),
        4 | 5 if is_there => website.tick_episode(TIDE, 1, episode),
        6 => website.remove("tv", TIDE),
        7 => website.add("tv", TIDE),
        _ => {
            computer.sync(now());
        }
    }
    format!("{number}: {what} with episode {episode} at {}", now())
}

fn become_quiet(viewer: &Viewer, computers: &mut [Computer; 2]) {
    for _ in 0..6 {
        let before = viewer.website.synced();
        let mut has_changed = false;
        for computer in &mut *computers {
            has_changed |= computer.sync(now());
        }
        if !has_changed && before == viewer.website.synced() {
            return;
        }
    }
    panic!("it never becomes quiet");
}
