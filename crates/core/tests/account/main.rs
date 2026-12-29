//! How a computer and an account become the same. All titles are made up.

mod random;
mod sides;

use forgaya_core::{PlaceToSend, Standing, Watch};

use sides::{Account, COPY, Computer, episode, second};

const MOVIE: sides::Video = None;

#[test]
fn a_title_that_was_never_started_is_not_sent() {
    let mut computer = Computer::default();
    computer.mark(MOVIE, false, 10);
    let mut account = Account::default();

    assert_eq!(computer.sync(&mut account, 100), []);
    assert!(!account.has());
    assert_eq!(computer.remembered, None);
}

#[test]
fn what_was_started_here_goes_to_the_account_with_its_time() {
    let mut computer = Computer::default();
    computer.play(MOVIE, 40, 50);
    let mut account = Account::default();

    let sent = computer.sync(&mut account, 100);

    assert_eq!(sent.len(), 1);
    assert_eq!((sent[0].at, sent[0].watched), (50, None));
    assert_eq!(sent[0].place, PlaceToSend::At(second(40)));
    assert_eq!(account.known(MOVIE), (false, Some(40)));
}

#[test]
fn a_sync_that_finds_nothing_new_changes_nothing() {
    let mut computer = Computer::default();
    computer.play(MOVIE, 40, 50);
    let mut account = Account::default();
    computer.sync(&mut account, 100);

    let again = computer.join(&account, 200, false);

    assert_eq!(again, forgaya_core::JoinedTitle::default());
}

#[test]
fn the_first_time_watched_on_either_side_is_watched_on_both() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    let mut account = Account::watched(&[episode(2)], 90);

    computer.sync(&mut account, 100);

    for number in [1, 2] {
        assert_eq!(account.known(episode(number)), (true, None));
        assert!(computer.known(episode(number)).0, "{number}");
    }
    // It was not watched now, but when the account changed.
    assert_eq!(computer.known(episode(2)).2, 90);
}

#[test]
fn the_first_time_the_newest_minute_wins() {
    for (here_at, wins) in [(50, 30), (150, 60)] {
        let mut elsewhere = Computer::default();
        elsewhere.play(MOVIE, 30, 100);
        let mut account = Account::default();
        elsewhere.sync(&mut account, 110);

        let mut computer = Computer::default();
        computer.play(MOVIE, 60, here_at);
        computer.sync(&mut account, 200);

        assert_eq!(account.known(MOVIE), (false, Some(wins)));
        assert_eq!(computer.known(MOVIE).1, Some(wins));
    }
}

#[test]
fn an_old_minute_does_not_come_back_after_the_end() {
    let mut elsewhere = Computer::default();
    elsewhere.play(MOVIE, 30, 100);
    let mut account = Account::default();
    elsewhere.sync(&mut account, 110);

    let mut computer = Computer::default();
    computer.play(MOVIE, 95, 150);
    computer.sync(&mut account, 200);
    elsewhere.sync(&mut account, 210);

    assert_eq!(account.known(MOVIE), (true, None));
    assert_eq!(elsewhere.known(MOVIE).1, None);
    assert!(elsewhere.known(MOVIE).0);
}

#[test]
fn marks_go_both_ways_and_can_be_taken_away_on_either_side() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    account.mark(episode(1), false, 30);
    computer.sync(&mut account, 40);
    assert!(!computer.known(episode(1)).0);

    account.mark(episode(1), true, 50);
    computer.sync(&mut account, 60);
    assert!(computer.known(episode(1)).0);

    computer.mark(episode(1), false, 70);
    computer.sync(&mut account, 80);
    assert_eq!(account.known(episode(1)), (false, None));
    assert!(!computer.known(episode(1)).0);
}

#[test]
fn both_changed_while_there_was_no_internet() {
    let mut computer = Computer::default();
    for number in 1..=4 {
        computer.mark(episode(number), true, 10);
    }
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    computer.mark(episode(1), false, 30);
    computer.mark(episode(5), true, 30);
    account.mark(episode(2), false, 35);
    account.mark(episode(3), false, 35);
    account.mark(episode(6), true, 35);
    computer.sync(&mut account, 40);

    for (number, watched) in [
        (1, false),
        (2, false),
        (3, false),
        (4, true),
        (5, true),
        (6, true),
    ] {
        assert_eq!(account.known(episode(number)).0, watched, "{number}");
        assert_eq!(computer.known(episode(number)).0, watched, "{number}");
    }
}

#[test]
fn the_newest_minute_wins_when_both_went_on() {
    for (here_at, there_at, wins) in [(50, 40, 70), (40, 50, 80)] {
        let (mut one, mut two) = (Computer::default(), Computer::default());
        let mut account = Account::default();
        one.play(MOVIE, 10, 10);
        one.sync(&mut account, 20);
        two.sync(&mut account, 21);

        one.play(MOVIE, 70, here_at);
        two.play(MOVIE, 80, there_at);
        two.sync(&mut account, 60);
        one.sync(&mut account, 61);
        two.sync(&mut account, 62);

        assert_eq!(account.known(MOVIE).1, Some(wins));
        assert_eq!(one.known(MOVIE).1, Some(wins));
        assert_eq!(two.known(MOVIE).1, Some(wins));
    }
}

#[test]
fn a_video_that_is_marked_on_the_website_is_not_offered_to_go_on() {
    let mut computer = Computer::default();
    computer.play(MOVIE, 40, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    account.mark(MOVIE, true, 30);
    computer.sync(&mut account, 40);

    assert_eq!(computer.known(MOVIE), (true, None, 30));
    assert_eq!(account.known(MOVIE), (true, None));
}

#[test]
fn watching_again_keeps_the_mark_and_brings_the_minute() {
    let (mut one, mut two) = (Computer::default(), Computer::default());
    let mut account = Account::default();
    one.play(MOVIE, 95, 10);
    one.sync(&mut account, 20);
    two.sync(&mut account, 21);

    one.play(MOVIE, 15, 30);
    one.sync(&mut account, 40);
    two.sync(&mut account, 41);

    assert_eq!(account.known(MOVIE), (true, Some(15)));
    assert_eq!(two.known(MOVIE), (true, Some(15), 30));
}

// One name of the title was watched and another one is being watched again, and only now
// both are matched to it.
#[test]
fn a_mark_for_a_video_that_is_being_watched_again_keeps_its_minute() {
    let (mut computer, mut elsewhere) = (Computer::default(), Computer::default());
    computer.play(MOVIE, 40, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);
    elsewhere.sync(&mut account, 21);

    // The mark is older than the minute.
    computer.here.get_mut(&MOVIE).unwrap().watch.watched = true;
    computer.sync(&mut account, 40);
    elsewhere.sync(&mut account, 50);

    assert_eq!(account.known(MOVIE), (true, Some(40)));
    assert_eq!(computer.known(MOVIE), (true, Some(40), 10));
    assert_eq!(elsewhere.known(MOVIE), (true, Some(40), 10));
    assert_eq!(computer.sync(&mut account, 60), []);
}

#[test]
fn what_comes_from_the_account_keeps_the_copy_and_is_never_later_than_now() {
    let mut computer = Computer::default();
    computer.play(MOVIE, 10, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);
    let mut ahead = Computer::default();
    ahead.sync(&mut account, 20);
    // The clock of the other computer is wrong.
    ahead.play(MOVIE, 50, 9_000);
    ahead.sync(&mut account, 30);

    computer.sync(&mut account, 40);

    assert_eq!(computer.known(MOVIE), (false, Some(50), 40));
    let watch = &computer.here[&MOVIE].watch;
    assert_eq!(watch.version.as_deref(), Some(COPY));

    // The place in the account is from the future, and going on here still counts.
    computer.play(MOVIE, 60, 50);
    computer.sync(&mut account, 60);
    assert_eq!(account.known(MOVIE).1, Some(60));
    ahead.sync(&mut account, 70);
    assert_eq!(ahead.known(MOVIE).1, Some(60));
}

#[test]
fn the_answer_that_got_lost_is_not_taken_for_a_change() {
    let mut computer = Computer::default();
    let mut account = Account::default();
    computer.mark(MOVIE, true, 10);
    computer.sync_without_an_answer(&mut account, 20);
    assert!(account.known(MOVIE).0);

    // The viewer takes it back before the next sync.
    computer.mark(MOVIE, false, 30);
    computer.sync_without_an_answer(&mut account, 40);
    assert!(!account.known(MOVIE).0);

    computer.mark(MOVIE, true, 50);
    computer.sync(&mut account, 60);
    assert!(account.known(MOVIE).0);
    assert!(computer.known(MOVIE).0);
}

#[test]
fn a_mark_that_never_arrived_is_sent_again() {
    let mut computer = Computer::default();
    let mut account = Account::watched(&[episode(9)], 5);
    computer.sync(&mut account, 6);
    computer.mark(episode(1), true, 10);
    computer.join(&account, 20, false);

    computer.sync(&mut account, 40);

    assert!(account.known(episode(1)).0);
}

#[test]
fn a_title_removed_from_the_account_stays_here_and_goes_back_when_it_is_watched_again() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    computer.mark(episode(2), true, 11);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    account.0 = None;
    for now in [30, 40] {
        assert_eq!(computer.sync(&mut account, now), []);
        assert!(!account.has());
        assert!(computer.known(episode(1)).0);
    }
    let standing = computer.remembered.as_ref().unwrap().standing;
    assert_eq!(standing, Standing::Removed { after: 11 });
    // Taking a mark away is not watching.
    computer.mark(episode(2), false, 50);
    computer.sync(&mut account, 60);
    assert!(!account.has());

    computer.play(episode(3), 20, 70);
    computer.sync(&mut account, 80);

    assert!(account.known(episode(1)).0);
    assert!(!account.known(episode(2)).0);
    assert_eq!(account.known(episode(3)), (false, Some(20)));
}

#[test]
fn a_title_that_was_watched_here_before_forgaya_knew_that_it_was_removed_goes_back() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    account.0 = None;
    computer.mark(episode(2), true, 30);
    computer.sync(&mut account, 40);

    assert_eq!(account.all().len(), 2);
}

#[test]
fn a_title_that_comes_back_to_the_account_empty_takes_no_marks_away_here() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    let mut account = Account::default();
    computer.sync(&mut account, 20);
    account.0 = None;
    computer.sync(&mut account, 30);

    account.0 = Some(forgaya_core::AccountTitle::default());
    computer.sync(&mut account, 50);

    assert!(computer.known(episode(1)).0);
    assert!(account.known(episode(1)).0);
}

#[test]
fn a_title_that_was_removed_and_added_again_between_two_syncs_takes_no_marks_away() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    computer.play(episode(2), 30, 11);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    account.add_again(30);
    account.mark(episode(3), true, 31);
    computer.sync(&mut account, 40);

    for number in [1, 3] {
        assert_eq!(account.known(episode(number)), (true, None), "{number}");
        assert!(computer.known(episode(number)).0, "{number}");
    }
    assert_eq!(account.known(episode(2)), (false, Some(30)));
    assert_eq!(computer.known(episode(2)), (false, Some(30), 11));

    // From then on it is like any other title.
    account.mark(episode(1), false, 50);
    computer.sync(&mut account, 60);
    assert!(!computer.known(episode(1)).0);
}

// An older TrackIt does not say when a title was added.
#[test]
fn a_title_is_the_same_one_while_the_account_does_not_say_when_it_was_added() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    let mut account = Account::default();
    account.mark(episode(2), true, 15);
    let added_at = |account: &mut Account, at| account.0.as_mut().unwrap().added_at = at;
    added_at(&mut account, None);
    computer.sync(&mut account, 20);

    account.mark(episode(1), false, 30);
    computer.sync(&mut account, 40);
    assert!(!computer.known(episode(1)).0);

    // It says so for the first time, and then not again.
    for at in [Some(15), None] {
        account.mark(episode(2), false, 50);
        added_at(&mut account, at);
        computer.sync(&mut account, 60);
        assert!(!computer.known(episode(2)).0, "{at:?}");
        account.mark(episode(2), true, 70);
        computer.sync(&mut account, 80);
    }
    account.add_again(90);
    computer.sync(&mut account, 100);
    assert!(computer.known(episode(2)).0);
}

// The title goes between the two calls of one sync, and sending makes it anew.
#[test]
fn a_title_that_is_removed_while_something_is_sent_keeps_all_marks() {
    let mut computer = Computer::default();
    for number in 1..=5 {
        computer.mark(episode(number), true, 10);
    }
    let mut account = Account::default();
    computer.sync(&mut account, 20);
    computer.play(episode(6), 30, 30);

    let sent = computer.join(&account, 40, false).send;
    account.0 = None;
    account.receive(&sent, 40);
    let again = computer.join(&account, 40, true).send;
    account.receive(&again, 40);
    computer.join(&account, 40, true);
    computer.sync(&mut account, 50);

    assert_eq!(account.all().len(), 6);
    assert!((1..=5).all(|number| computer.known(episode(number)).0));
}

#[test]
fn a_file_with_two_episodes_counts_for_both_and_needs_both() {
    let mut computer = Computer::default();
    computer.holds_until(1, 2);
    let mut account = Account::watched(&[episode(1)], 5);

    computer.sync(&mut account, 10);
    assert!(!computer.known(episode(1)).0);
    // Starting it says nothing about the first episode, which stays watched.
    computer.play(episode(1), 20, 20);
    computer.sync(&mut account, 30);
    assert_eq!(account.known(episode(1)), (true, Some(20)));
    assert_eq!(account.known(episode(2)), (false, None));

    account.mark(episode(2), true, 40);
    computer.sync(&mut account, 50);
    assert!(computer.known(episode(1)).0);

    computer.mark(episode(1), false, 60);
    computer.sync(&mut account, 70);
    assert!(!account.known(episode(1)).0);
    assert!(!account.known(episode(2)).0);

    computer.play(episode(1), 95, 80);
    computer.sync(&mut account, 90);
    assert_eq!(account.known(episode(1)), (true, None));
    assert_eq!(account.known(episode(2)), (true, None));
}

#[test]
fn a_minute_in_the_second_episode_of_a_file_is_left_alone_until_the_file_is_finished() {
    let (mut computer, mut elsewhere) = (Computer::default(), Computer::default());
    computer.holds_until(1, 2);
    let mut account = Account::default();
    elsewhere.mark(episode(1), true, 10);
    elsewhere.play(episode(2), 30, 20);
    elsewhere.sync(&mut account, 30);

    computer.sync(&mut account, 40);
    computer.sync(&mut account, 41);
    assert_eq!(account.known(episode(2)), (false, Some(30)));
    assert_eq!(computer.known(episode(1)), (false, None, 0));
    assert!(!computer.here.contains_key(&episode(2)));

    computer.mark(episode(1), true, 50);
    computer.sync(&mut account, 60);
    elsewhere.sync(&mut account, 70);
    assert_eq!(account.known(episode(2)), (true, None));
    assert_eq!(elsewhere.known(episode(2)).1, None);
}

// A name can leave a title when its match is corrected, or while titles are matched again.
#[test]
fn a_mark_that_is_missing_here_was_not_taken_away_by_the_viewer() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    computer.play(episode(2), 30, 11);
    let mut account = Account::default();
    computer.sync(&mut account, 20);

    computer.here.clear();
    computer.sync(&mut account, 30);

    assert!(account.known(episode(1)).0);
    assert_eq!(account.known(episode(2)).1, Some(30));
    assert!(computer.known(episode(1)).0);
    assert_eq!(computer.known(episode(2)), (false, Some(30), 11));
}

// One of two names was watched last, and then its match is corrected.
#[test]
fn a_mark_that_was_taken_away_long_ago_is_not_taken_away_again() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    computer.mark(episode(1), false, 11);
    let other_name = computer.here.clone();
    computer.mark(episode(1), true, 20);
    let mut account = Account::default();
    computer.sync(&mut account, 30);

    computer.here = other_name;
    computer.sync(&mut account, 40);

    assert!(account.known(episode(1)).0);
    assert!(computer.known(episode(1)).0);
}

#[test]
fn marks_that_were_made_under_a_new_name_are_sent_although_they_are_old() {
    let mut computer = Computer::default();
    let mut account = Account::default();
    computer.mark(episode(2), true, 50);
    computer.sync(&mut account, 60);

    let old = Watch::default().marked(true, 10);
    computer.change(episode(1), 0, |_, _| old);
    computer.sync(&mut account, 70);

    assert!(account.known(episode(1)).0);
}

#[test]
fn what_was_watched_before_a_second_account_is_never_sent_to_it() {
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 10);
    computer.play(episode(2), 30, 20);
    computer.starts_at = 20;
    let mut account = Account::watched(&[episode(3), episode(4)], 5);

    computer.sync(&mut account, 30);
    assert!(computer.known(episode(3)).0);
    computer.mark(episode(4), false, 40);
    computer.play(episode(5), 95, 41);
    computer.sync(&mut account, 50);
    computer.sync(&mut account, 51);

    assert_eq!(account.all().len(), 2);
    assert!(account.known(episode(3)).0);
    assert!(account.known(episode(5)).0);
    assert!(computer.known(episode(1)).0);
    assert_eq!(computer.known(episode(2)).1, Some(30));

    // It goes back with what this account had, and still without the rest.
    account.0 = None;
    computer.sync(&mut account, 60);
    computer.mark(episode(6), true, 70);
    computer.sync(&mut account, 80);
    let back: Vec<_> = account.all().into_keys().collect();
    assert_eq!(back, [episode(3), episode(5), episode(6)]);
}

#[test]
fn the_place_that_was_saved_last_stays_the_last_thing_that_was_played() {
    let (mut one, mut two) = (Computer::default(), Computer::default());
    let mut account = Account::default();
    one.mark(episode(3), true, 1_000);
    one.play(episode(8), 40, 1_100);
    one.sync(&mut account, 1_130);

    two.sync(&mut account, 2_000);

    assert!(two.known(episode(3)).2 < two.known(episode(8)).2);
}

#[test]
fn less_than_a_second_is_no_place() {
    let mut computer = Computer::default();
    computer.change(MOVIE, 10, |_, now| Watch {
        position: forgaya_core::PlaybackPosition::new(
            std::time::Duration::from_millis(400),
            std::time::Duration::from_secs(100),
        ),
        changed_at: now,
        ..Watch::default()
    });
    let mut account = Account::default();

    assert_eq!(computer.sync(&mut account, 20), []);
}

#[test]
fn times_that_can_not_be_right_do_no_harm() {
    for (placed_at, changed_at) in [
        (i64::MAX, i64::MAX),
        (i64::MIN, i64::MIN),
        (i64::MIN, i64::MAX),
        (i64::MAX, i64::MIN),
    ] {
        let mut account = Account::watched(&[episode(2)], changed_at);
        account.place(episode(1), 30, placed_at);
        let mut computer = Computer::default();

        computer.sync(&mut account, 100);

        assert_eq!(computer.known(episode(1)).1, Some(30));
        assert!(computer.known(episode(2)).0);
        // What the viewer does next is still the last thing that was done.
        assert!((1..=100).contains(&computer.newest()));
        computer.play(episode(1), 60, 200);
        computer.sync(&mut account, 210);
        assert_eq!(account.known(episode(1)), (false, Some(60)));
    }
}

/// Whether the mark and the place of a video came to the account from this computer.
fn from_here(computer: &Computer, video: sides::Video) -> (bool, bool) {
    let remembered = computer.remembered.as_ref().unwrap();
    let video = remembered.videos.get(&video).copied().unwrap_or_default();
    (video.marked_here, video.placed_here)
}

fn is_added_here(computer: &Computer) -> bool {
    computer.remembered.as_ref().unwrap().added_here
}

#[test]
fn it_is_known_what_this_computer_put_in_the_account() {
    let mut account = Account::watched(&[episode(1)], 90);
    let mut computer = Computer::default();
    computer.mark(episode(2), true, 100);
    computer.play(episode(3), 40, 110);
    computer.sync(&mut account, 200);

    // The viewer added the title and the first mark on the website.
    assert!(!is_added_here(&computer));
    assert_eq!(from_here(&computer, episode(1)), (false, false));
    assert_eq!(from_here(&computer, episode(2)), (true, false));
    assert_eq!(from_here(&computer, episode(3)), (false, true));

    // It stays so, also when there is nothing new.
    computer.sync(&mut account, 300);
    assert_eq!(from_here(&computer, episode(2)), (true, false));
    assert_eq!(from_here(&computer, episode(3)), (false, true));

    // The viewer takes the mark away on the website, and makes it again there.
    account.mark(episode(2), false, 400);
    computer.sync(&mut account, 410);
    account.mark(episode(2), true, 420);
    computer.sync(&mut account, 430);
    assert_eq!(from_here(&computer, episode(2)), (false, false));
}

#[test]
fn a_title_that_this_computer_added_is_known_also_without_an_answer() {
    for is_answered in [true, false] {
        let mut account = Account::default();
        let mut computer = Computer::default();
        computer.mark(MOVIE, true, 100);
        if is_answered {
            computer.sync(&mut account, 200);
        } else {
            computer.sync_without_an_answer(&mut account, 200);
            computer.sync(&mut account, 300);
        }

        assert!(is_added_here(&computer), "{is_answered}");
        assert_eq!(from_here(&computer, MOVIE), (true, false));

        // The viewer removes it and adds it again, so now it is theirs.
        account.add_again(400);
        computer.sync(&mut account, 500);
        assert!(!is_added_here(&computer));
    }
}

#[test]
fn what_another_computer_put_in_the_account_is_not_from_here() {
    let mut account = Account::default();
    let mut elsewhere = Computer::default();
    elsewhere.mark(episode(1), true, 100);
    elsewhere.play(episode(2), 40, 110);
    elsewhere.sync(&mut account, 200);

    let mut computer = Computer::default();
    computer.sync(&mut account, 300);
    computer.sync(&mut account, 400);

    assert!(!is_added_here(&computer));
    assert_eq!(from_here(&computer, episode(1)), (false, false));
    assert_eq!(from_here(&computer, episode(2)), (false, false));
}

#[test]
fn a_corrected_title_loses_what_this_computer_put_in_it() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 100);
    computer.mark(episode(2), true, 110);
    computer.play(episode(3), 40, 120);
    computer.sync(&mut account, 200);

    computer.correct(|_| true);
    assert!(computer.is_all_ours(&account));
    computer.sync(&mut account, 300);

    assert!(account.all().is_empty());
    assert!(computer.is_all_ours(&account));
    assert_eq!(account.all(), std::collections::BTreeMap::new());
}

#[test]
fn a_corrected_title_keeps_what_the_viewer_did_on_the_website() {
    let mut account = Account::watched(&[episode(1)], 90);
    account.place(episode(4), 70, 80);
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 100);
    computer.mark(episode(2), true, 110);
    computer.sync(&mut account, 200);
    account.mark(episode(3), true, 210);
    computer.sync(&mut account, 220);

    computer.correct(|_| true);
    assert!(!computer.is_all_ours(&account));
    computer.sync(&mut account, 300);

    assert_eq!(account.known(episode(1)), (true, None));
    assert_eq!(account.known(episode(2)), (false, None));
    assert_eq!(account.known(episode(3)), (true, None));
    assert_eq!(account.known(episode(4)), (false, Some(70)));
}

#[test]
fn a_title_that_the_viewer_added_on_the_website_stays_there_without_marks() {
    let mut account = Account::default();
    account.mark(MOVIE, true, 80);
    account.mark(MOVIE, false, 90);
    let mut computer = Computer::default();
    computer.mark(MOVIE, true, 100);
    computer.sync(&mut account, 200);

    computer.correct(|_| true);
    computer.sync(&mut account, 300);

    assert_eq!(account.known(MOVIE), (false, None));
    assert!(!computer.is_all_ours(&account));
}

#[test]
fn a_correction_leaves_the_other_files_of_the_title_alone() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.mark(episode(1), true, 100);
    computer.holds_until(2, 3);
    computer.mark(episode(2), true, 110);
    computer.play(episode(4), 40, 120);
    computer.sync(&mut account, 200);

    computer.correct(|video| video == episode(1));
    computer.sync(&mut account, 300);

    let watched = |number| account.known(episode(number)).0;
    assert_eq!([1, 2, 3].map(watched), [false, true, true]);
    assert_eq!(account.known(episode(4)), (false, Some(40)));
    assert!(computer.known(episode(2)).0);
    assert!(!computer.is_all_ours(&account));
}

#[test]
fn a_correction_leaves_a_newer_place_of_another_computer() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.play(MOVIE, 40, 100);
    computer.sync(&mut account, 200);
    let mut elsewhere = Computer::default();
    elsewhere.sync(&mut account, 210);
    elsewhere.play(MOVIE, 60, 220);
    elsewhere.sync(&mut account, 230);

    computer.correct(|_| true);
    computer.sync(&mut account, 300);

    assert_eq!(account.known(MOVIE), (false, Some(60)));
}

#[test]
fn a_correction_takes_the_mark_and_leaves_the_place_of_the_website() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.mark(MOVIE, true, 100);
    computer.sync(&mut account, 200);
    account.place(MOVIE, 30, 210);

    computer.correct(|_| true);
    computer.sync(&mut account, 300);

    assert_eq!(account.known(MOVIE), (false, Some(30)));
}

#[test]
fn a_correction_works_when_the_answer_is_lost_and_with_a_wrong_clock() {
    for clock in [-5_000, 0, 5_000] {
        let mut account = Account::default();
        let mut computer = Computer {
            clock,
            ..Computer::default()
        };
        computer.mark(MOVIE, true, 10_000);
        computer.sync(&mut account, 10_100);

        computer.correct(|_| true);
        computer.join(&account, 10_200, false);
        computer.sync_without_an_answer(&mut account, 10_300);
        assert_eq!(account.known(MOVIE), (false, None), "{clock}");
        assert_eq!(computer.sync(&mut account, 10_400), []);
    }
}

#[test]
fn a_correction_that_is_taken_back_puts_the_marks_back() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.mark(MOVIE, true, 100);
    computer.sync(&mut account, 200);
    let before = computer.here.clone();
    computer.correct(|_| true);
    computer.sync(&mut account, 300);

    computer.here = before;
    computer.is_corrected = false;
    computer.sync(&mut account, 400);

    assert_eq!(account.known(MOVIE), (true, None));
    assert!(computer.known(MOVIE).0);
}

#[test]
fn a_correction_takes_a_place_away_whose_answer_was_lost() {
    let mut account = Account::default();
    let mut computer = Computer::default();
    computer.play(MOVIE, 40, 100);
    computer.sync_without_an_answer(&mut account, 200);

    computer.correct(|_| true);
    assert!(computer.is_all_ours(&account));
    computer.sync(&mut account, 300);

    assert_eq!(account.known(MOVIE), (false, None));
}
