//! Whole stories between computers, an account and the website, with real saved data and a
//! pretend TrackIt. All titles and addresses are made up.

#[path = "../agreed/mod.rs"]
mod agreed;
mod computer;
#[allow(dead_code, reason = "these stories ask only a part of what it can do")]
#[path = "../pretend/mod.rs"]
mod pretend;
mod random;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use forgaya_actions::{
    Account, AccountError, AccountStore, Answer, Everything, NewAccount, ProgressStore, SignIn,
    SyncError, TitleNumber, TitleToSend, end_sign_in,
};
use forgaya_core::{AccountTitle, MatchState, TitleKind};
use forgaya_store::SqliteStore;
use forgaya_trackit::TrackIt;

use computer::{Computer, PASSWORD, episode, movie, play};
use pretend::{Number, PretendTrackIt, Trouble, Video};

const VIEWER: &str = "viewer@example.com";
const OTHER: &str = "other@example.com";
const BOATS: Number = ("movie", 101);
const TIDE: Number = ("tv", 202);

fn site() -> PretendTrackIt {
    let site = PretendTrackIt::start();
    site.add_account(VIEWER, PASSWORD);
    site.add_account(OTHER, PASSWORD);
    site.set_time(1_000);
    site
}

/// A computer with a movie and a series, both matched, before anyone signed in.
fn with_a_library(site: &PretendTrackIt) -> Computer {
    let mut computer = Computer::new(&site.address);
    computer.add_movies(&["Paper Boats.mkv"]);
    computer.add_episodes(&[
        "Tide/Tide S00E01.mkv",
        "Tide/Tide S01E01.mkv",
        "Tide/Tide S01E02.mkv",
        "Tide/Tide S01E03-E04.mkv",
    ]);
    match_library(&mut computer);
    computer
}

fn match_library(computer: &mut Computer) {
    computer.match_to(TitleKind::Movie, "Paper Boats", 101, MatchState::Sure);
    computer.match_to(TitleKind::Series, "Tide", 202, MatchState::Sure);
}

fn signed_in(site: &PretendTrackIt) -> Computer {
    let mut computer = with_a_library(site);
    computer.sign_in(VIEWER);
    computer
}

fn is_watched(site: &PretendTrackIt, number: Number, video: Video) -> bool {
    site.title(VIEWER, number)
        .is_some_and(|title| title.watched.contains(&video))
}

fn posts(site: &PretendTrackIt) -> usize {
    let asked = site.asked();
    asked
        .iter()
        .filter(|asked| *asked == "POST /api/sync")
        .count()
}

#[test]
fn the_pretend_trackit_answers_as_the_real_one() {
    let accounts = AtomicUsize::new(0);
    let new_email = || {
        let number = accounts.fetch_add(1, Ordering::SeqCst);
        format!("viewer-{number}@example.com")
    };

    agreed::answers_as_agreed(&PretendTrackIt::start().address, PASSWORD, new_email);
}

#[test]
fn what_was_watched_without_an_account_goes_to_it_at_the_first_sign_in() {
    let site = site();
    let mut computer = with_a_library(&site);
    computer.play(&movie("Paper Boats"), 40, 500);
    computer.mark(&episode("Tide", 0, 1), true, 510);
    computer.mark(&episode("Tide", 1, 3), true, 520);
    computer.sign_in(VIEWER);

    let has_changed_here = computer.sync(1_000);

    assert!(!has_changed_here);
    let boats = site.title(VIEWER, BOATS).unwrap();
    assert_eq!(boats.places[&None].seconds, 40);
    assert_eq!(boats.places[&None].at, 500);
    assert_eq!(boats.name, "Title 101");
    let tide = site.title(VIEWER, TIDE).unwrap();
    // The third file holds two episodes, and season 0 are the specials.
    let watched = [Some((0, 1)), Some((1, 3)), Some((1, 4))];
    assert_eq!(tide.watched, watched.into());
    assert_eq!(tide.years, "2015 - 2019");
    assert_eq!(computer.synced_at(), Some(1_000));
}

#[test]
fn a_sync_with_nothing_new_sends_nothing_and_writes_no_mark() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.play(&movie("Paper Boats"), 40, 500);
    computer.mark(&episode("Tide", 1, 3), true, 520);
    computer.sync(1_000);
    let (progress, remembered) = (computer.store.progress(), computer.store.remembered());
    let sent = posts(&site);

    for now in [1_100, 1_200] {
        site.set_time(now);
        assert!(!computer.sync(now));
    }

    assert_eq!(posts(&site), sent);
    assert_eq!(computer.store.progress().unwrap(), progress.unwrap());
    assert_eq!(computer.store.remembered().unwrap(), remembered.unwrap());
}

#[test]
fn a_title_that_only_sits_in_a_folder_is_not_added() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.mark(&movie("Paper Boats"), false, 501);

    computer.sync(1_000);

    assert!(site.titles(VIEWER).is_empty());
    assert_eq!(posts(&site), 0);
}

#[test]
fn two_computers_and_the_website_follow_each_other() {
    let site = site();
    let (mut home, mut work) = (signed_in(&site), signed_in(&site));
    home.play(&episode("Tide", 1, 1), 95, 1_010);
    home.play(&episode("Tide", 1, 2), 30, 1_020);
    site.set_time(1_030);
    home.sync(1_030);
    assert!(work.sync(1_040));

    assert_eq!(work.known(&episode("Tide", 1, 1)), (true, None));
    assert_eq!(work.known(&episode("Tide", 1, 2)), (false, Some(30)));
    assert_eq!(work.watch(&episode("Tide", 1, 2)).changed_at, 1_020);

    site.set_time(1_050);
    site.on_the_website(VIEWER, TIDE, |tide| {
        tide.watched.remove(&Some((1, 1)));
        // There is no file of it on these computers.
        tide.watched.insert(Some((5, 9)));
    });
    work.play(&episode("Tide", 1, 2), 60, 1_055);
    work.sync(1_060);
    home.sync(1_070);

    for computer in [&home, &work] {
        assert_eq!(computer.known(&episode("Tide", 1, 1)), (false, None));
        assert_eq!(computer.known(&episode("Tide", 1, 2)), (false, Some(60)));
        assert_eq!(computer.known(&episode("Tide", 5, 9)), (true, None));
    }
}

#[test]
fn a_title_is_left_out_until_it_is_matched_for_sure() {
    let site = site();
    let mut computer = Computer::signed_in(&site.address, VIEWER);
    computer.add_movies(&["Paper Boats.mkv"]);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.match_to(TitleKind::Movie, "Paper Boats", 101, MatchState::Unsure);
    computer.sync(1_000);
    assert!(site.titles(VIEWER).is_empty());

    computer.match_to(TitleKind::Movie, "Paper Boats", 101, MatchState::Picked);
    computer.sync(1_100);

    assert!(is_watched(&site, BOATS, None));
}

#[test]
fn a_corrected_match_moves_the_marks_to_the_right_title() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);

    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);
    computer.sync(1_100);

    assert!(is_watched(&site, ("movie", 105), None));
    assert_eq!(site.title(VIEWER, BOATS), None);
    assert!(computer.store.corrected().unwrap().is_empty());
    let sent = posts(&site);
    computer.sync(1_150);
    assert_eq!(posts(&site), sent);

    // Another file is the first title now, and nobody watched that here.
    computer.add_movies(&["The Boats.mkv"]);
    computer.match_to(TitleKind::Movie, "The Boats", 101, MatchState::Picked);
    computer.sync(1_200);
    assert_eq!(site.title(VIEWER, BOATS), None);
    assert_eq!(computer.known(&movie("The Boats")), (false, None));

    // The viewer picks the first one again after all.
    computer.match_to(TitleKind::Movie, "Paper Boats", 101, MatchState::Picked);
    computer.sync(1_300);
    assert!(is_watched(&site, BOATS, None));
    assert_eq!(site.title(VIEWER, ("movie", 105)), None);
}

#[test]
fn a_name_that_is_kept_takes_its_marks_out_of_the_account() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&episode("Tide", 1, 1), true, 500);
    computer.play(&episode("Tide", 1, 2), 40, 510);
    computer.sync(1_000);

    computer.keep_name(TitleKind::Series, "Tide");
    computer.sync(1_100);

    assert_eq!(site.title(VIEWER, TIDE), None);
    assert_eq!(computer.known(&episode("Tide", 1, 1)), (true, None));
}

#[test]
fn a_corrected_match_leaves_what_the_viewer_did_on_the_website() {
    let site = site();
    site.on_the_website(VIEWER, BOATS, |title| {
        title.watched.insert(None);
    });
    site.on_the_website(VIEWER, TIDE, |title| {
        title.watched.insert(Some((1, 1)));
    });
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.mark(&episode("Tide", 1, 1), true, 510);
    computer.mark(&episode("Tide", 1, 2), true, 520);
    computer.sync(1_000);

    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);
    computer.match_to(TitleKind::Series, "Tide", 205, MatchState::Picked);
    computer.sync(1_100);

    assert!(is_watched(&site, BOATS, None));
    assert_eq!(
        site.title(VIEWER, TIDE).unwrap().watched,
        [Some((1, 1))].into()
    );
    let right = site.title(VIEWER, ("tv", 205)).unwrap();
    assert_eq!(right.watched, [Some((1, 1)), Some((1, 2))].into());
    assert!(computer.store.corrected().unwrap().is_empty());
}

#[test]
fn an_older_trackit_keeps_the_wrong_title_without_marks_until_it_can_remove_it() {
    let site = site();
    site.can_not_remove(true);
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);
    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);

    computer.sync(1_100);
    assert!(!is_watched(&site, BOATS, None));
    assert!(site.title(VIEWER, BOATS).is_some());
    let sent = posts(&site);
    computer.sync(1_200);
    assert_eq!(posts(&site), sent);

    site.can_not_remove(false);
    computer.sync(1_300);
    assert_eq!(site.title(VIEWER, BOATS), None);
}

#[test]
fn a_wrong_title_that_the_viewer_rated_stays_and_is_asked_for_only_once() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);
    site.on_the_website(VIEWER, BOATS, |title| title.rating = Some(8));
    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);

    computer.sync(1_100);

    assert!(!is_watched(&site, BOATS, None));
    assert_eq!(site.title(VIEWER, BOATS).unwrap().rating, Some(8));
    let sent = posts(&site);
    computer.sync(1_200);
    assert_eq!(posts(&site), sent);
}

#[test]
fn a_correction_without_the_internet_goes_through_later() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);
    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);

    site.be_in(Trouble::Down);
    computer.sync_with_trouble(1_100);
    site.be_in(Trouble::LosesAnswers);
    computer.sync_with_trouble(1_200);
    site.be_in(Trouble::None);
    computer.sync(1_300);

    assert_eq!(site.title(VIEWER, BOATS), None);
    assert!(is_watched(&site, ("movie", 105), None));
    assert!(computer.store.corrected().unwrap().is_empty());
}

#[test]
fn a_second_file_of_the_wrong_title_keeps_its_marks_there() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.add_movies(&["The Boats.mkv"]);
    computer.match_to(TitleKind::Movie, "The Boats", 101, MatchState::Sure);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);

    computer.match_to(TitleKind::Movie, "Paper Boats", 105, MatchState::Picked);
    computer.sync(1_100);

    assert!(is_watched(&site, BOATS, None));
    assert_eq!(computer.known(&movie("The Boats")), (true, None));
}

#[test]
fn removing_the_tmdb_key_unwatches_nothing_and_a_new_one_goes_on() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.mark(&episode("Tide", 1, 1), true, 510);
    computer.sync(1_000);

    computer.forget_tmdb();
    computer.sync(1_100);
    assert!(is_watched(&site, BOATS, None));
    assert!(is_watched(&site, TIDE, Some((1, 1))));

    // Meanwhile both sides go on.
    site.set_time(1_200);
    site.on_the_website(VIEWER, TIDE, |tide| {
        tide.watched.insert(Some((1, 2)));
    });
    computer.mark(&movie("Paper Boats"), false, 1_210);
    computer.sync(1_220);
    assert!(is_watched(&site, BOATS, None));

    match_library(&mut computer);
    computer.sync(1_300);
    assert!(!is_watched(&site, BOATS, None));
    assert!(is_watched(&site, TIDE, Some((1, 2))));
    assert_eq!(computer.known(&episode("Tide", 1, 2)), (true, None));
    assert_eq!(computer.known(&episode("Tide", 1, 1)), (true, None));
}

#[test]
fn two_names_of_one_title_count_as_one_and_both_hear_of_a_change() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.add_episodes(&[
        "The Tide/The Tide S01E01.mkv",
        "The Tide/The Tide S01E05.mkv",
    ]);
    computer.match_to(TitleKind::Series, "The Tide", 202, MatchState::Sure);
    computer.play(&episode("Tide", 1, 1), 95, 500);
    computer.play(&episode("The Tide", 1, 5), 95, 510);

    computer.sync(1_000);
    let tide = site.title(VIEWER, TIDE).unwrap();
    assert_eq!(tide.watched, [Some((1, 1)), Some((1, 5))].into());

    site.set_time(1_100);
    site.on_the_website(VIEWER, TIDE, |tide| tide.watched.clear());
    computer.sync(1_110);
    let progress = computer.store.progress().unwrap();
    for (name, number) in [("Tide", 1), ("The Tide", 1), ("The Tide", 5)] {
        let watch = progress.about(&episode(name, 1, number));
        assert!(!watch.watched, "{name} {number}");
    }

    // Only one of the names has a match while titles are matched again.
    computer.mark(&episode("The Tide", 1, 5), true, 1_200);
    computer.sync(1_210);
    computer.forget_tmdb();
    match_library(&mut computer);
    computer.sync(1_220);
    assert!(is_watched(&site, TIDE, Some((1, 5))));
}

#[test]
fn files_that_are_gone_keep_their_marks_and_can_come_back() {
    let site = site();
    let mut computer = signed_in(&site);
    let files = ["Tide/Tide S01E01.mkv", "Tide/Tide S01E02.mkv"];
    computer.mark(&episode("Tide", 1, 1), true, 500);
    computer.sync(1_000);

    computer.remove_episodes(&files);
    computer.sync(1_100);
    site.set_time(1_200);
    site.on_the_website(VIEWER, TIDE, |tide| {
        tide.watched.insert(Some((1, 2)));
    });
    computer.sync(1_210);
    computer.add_episodes(&files);
    computer.sync(1_220);

    let tide = site.title(VIEWER, TIDE).unwrap();
    assert_eq!(tide.watched, [Some((1, 1)), Some((1, 2))].into());
    assert_eq!(computer.known(&episode("Tide", 1, 1)), (true, None));
    assert_eq!(computer.known(&episode("Tide", 1, 2)), (true, None));
}

#[test]
fn a_title_removed_on_the_website_comes_back_only_when_it_is_watched_again() {
    let site = site();
    let (mut home, mut work) = (signed_in(&site), signed_in(&site));
    home.mark(&episode("Tide", 1, 1), true, 1_010);
    home.sync(1_020);
    work.sync(1_030);

    site.remove_on_the_website(VIEWER, TIDE);
    for now in [1_040, 1_050] {
        home.sync(now);
        work.sync(now);
        assert_eq!(site.title(VIEWER, TIDE), None);
    }
    assert_eq!(home.known(&episode("Tide", 1, 1)), (true, None));

    work.play(&episode("Tide", 1, 2), 20, 1_060);
    work.sync(1_070);
    home.sync(1_080);
    let tide = site.title(VIEWER, TIDE).unwrap();
    assert_eq!(tide.watched, [Some((1, 1))].into());
    assert_eq!(home.known(&episode("Tide", 1, 2)), (false, Some(20)));
}

#[test]
fn a_title_removed_and_added_again_between_two_syncs_keeps_its_marks() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&episode("Tide", 1, 1), true, 500);
    computer.play(&episode("Tide", 1, 2), 20, 510);
    computer.sync(1_010);

    site.set_time(1_100);
    site.remove_on_the_website(VIEWER, TIDE);
    site.on_the_website(VIEWER, TIDE, |tide| {
        tide.watched.insert(Some((5, 9)));
    });
    computer.sync(1_110);

    let tide = site.title(VIEWER, TIDE).unwrap();
    assert_eq!(tide.watched, [Some((1, 1)), Some((5, 9))].into());
    assert_eq!(tide.places[&Some((1, 2))].seconds, 20);
    assert_eq!(computer.known(&episode("Tide", 1, 1)), (true, None));
    assert_eq!(computer.known(&episode("Tide", 5, 9)), (true, None));
}

#[test]
fn an_older_trackit_that_does_not_say_when_a_title_was_added_works_too() {
    let site = site();
    site.does_not_say_when_titles_were_added();
    let mut computer = signed_in(&site);
    computer.mark(&episode("Tide", 1, 1), true, 500);
    computer.sync(1_010);

    site.on_the_website(VIEWER, TIDE, |tide| tide.watched.clear());
    computer.sync(1_110);

    assert_eq!(computer.known(&episode("Tide", 1, 1)), (false, None));
}

#[test]
fn thousands_of_marks_go_in_parts_at_the_first_sign_in() {
    let site = site();
    let mut computer = Computer::new(&site.address);
    computer.watch_thousands(500);
    // One mark is already in the account, and one is only there.
    site.on_the_website(VIEWER, ("tv", 7), |harbor| {
        harbor.watched.extend([Some((1, 2)), Some((9, 9))]);
    });

    computer.sign_in(VIEWER);
    computer.sync(1_000);

    assert_eq!(site.titles(VIEWER).len(), 151);
    assert_eq!(site.title(VIEWER, ("tv", 7)).unwrap().watched.len(), 2_501);
    // 100 titles, 50 with a part of the series, and the rest of it.
    assert_eq!(posts(&site), 3);
    computer.sync(1_100);
    assert_eq!(posts(&site), 3);
    assert_eq!(computer.known(&episode("Harbor", 9, 9)), (true, None));
}

#[test]
fn signing_out_while_it_syncs_saves_nothing_more() {
    let site = site();
    let mut computer = signed_in(&site);
    site.on_the_website(VIEWER, BOATS, |boats| {
        boats.watched.insert(None);
    });
    site.be_in(Trouble::Hangs);

    let (path, visit) = (computer.path.clone(), computer.visit);
    let end = thread::scope(|scope| {
        let syncing = scope.spawn(|| {
            let trackit = computer.trackit();
            computer.try_sync(&trackit, 1_000)
        });
        site.wait_for("GET /api/sync", 1);
        let mut store = SqliteStore::open(&path).unwrap();
        end_sign_in(&mut store, visit, false).unwrap();
        site.be_in(Trouble::None);
        syncing.join().unwrap()
    });

    assert!(matches!(end.result, Err(SyncError::SignedOut)));
    assert!(!end.has_changed_here);
    assert_eq!(computer.known(&movie("Paper Boats")), (false, None));
}

#[test]
fn what_was_unwatched_while_signed_out_is_sent_when_the_same_account_comes_back() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    computer.sync(1_000);
    computer.sign_out();
    computer.mark(&movie("Paper Boats"), false, 1_100);

    computer.sign_in(VIEWER);
    computer.sync(1_200);

    assert!(!is_watched(&site, BOATS, None));
}

#[test]
fn a_second_account_gets_what_the_viewer_says() {
    for add in [true, false] {
        let site = site();
        let mut computer = signed_in(&site);
        computer.mark(&movie("Paper Boats"), true, 500);
        computer.mark(&episode("Tide", 1, 1), true, 510);
        computer.sync(1_000);
        computer.sign_out();
        site.on_the_website(OTHER, TIDE, |tide| {
            tide.watched.insert(Some((1, 2)));
        });

        computer.sign_in(OTHER);
        assert!(matches!(
            computer.sync_with_trouble(1_100),
            SyncError::SignedOut
        ));
        computer.answer(add);
        computer.sync(1_200);
        computer.sync(1_300);

        // What the other account knows comes here either way.
        assert_eq!(computer.known(&episode("Tide", 1, 2)), (true, None));
        assert_eq!(site.titles(OTHER).contains_key(&BOATS), add);
        let watched = site.title(OTHER, TIDE).unwrap().watched;
        assert_eq!(watched.contains(&Some((1, 1))), add);
        // What is watched from now on goes to it.
        computer.play(&episode("Tide", 0, 1), 95, 1_400);
        computer.sync(1_500);
        let watched = site.title(OTHER, TIDE).unwrap().watched;
        assert!(watched.contains(&Some((0, 1))));
        // The first account hears nothing of it.
        assert_eq!(site.title(VIEWER, TIDE).unwrap().watched.len(), 1);
    }
}

#[test]
fn an_answer_that_is_lost_does_no_harm() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);
    site.be_in(Trouble::LosesAnswers);

    assert!(matches!(
        computer.sync_with_trouble(1_000),
        SyncError::Account(AccountError::Unreachable)
    ));
    assert!(is_watched(&site, BOATS, None));
    // The viewer takes it back before Forgaya hears that it had arrived.
    computer.mark(&movie("Paper Boats"), false, 1_100);
    site.be_in(Trouble::None);
    computer.sync(1_200);

    assert!(!is_watched(&site, BOATS, None));
    assert_eq!(computer.known(&movie("Paper Boats")), (false, None));
}

#[test]
fn trouble_on_the_way_is_told_and_nothing_is_lost() {
    let site = site();
    let mut computer = signed_in(&site);
    computer.mark(&movie("Paper Boats"), true, 500);

    site.be_in(Trouble::Down);
    let problem = computer.sync_with_trouble(1_000);
    assert!(matches!(
        problem,
        SyncError::Account(AccountError::Unreachable)
    ));
    site.be_in(Trouble::NotReady);
    let problem = computer.sync_with_trouble(1_000);
    assert!(matches!(
        problem,
        SyncError::Account(AccountError::NotReady)
    ));
    site.be_in(Trouble::None);
    site.end_sign_ins();
    let problem = computer.sync_with_trouble(1_000);
    assert!(matches!(problem, SyncError::Account(AccountError::Ended)));

    assert_eq!(computer.synced_at(), None);
    assert_eq!(computer.known(&movie("Paper Boats")), (true, None));
}

/// TrackIt until Forgaya is killed, right before one of the calls or right after it.
struct UntilKilled {
    trackit: TrackIt,
    calls_left: AtomicUsize,
    is_after_the_call: bool,
}

impl UntilKilled {
    fn call<T>(&self, call: impl Fn() -> Result<T, AccountError>) -> Result<T, AccountError> {
        if self.calls_left.fetch_sub(1, Ordering::SeqCst) > 1 {
            return call();
        }
        if self.is_after_the_call {
            let _ = call();
        }
        Err(AccountError::Unreachable)
    }
}

impl Account for UntilKilled {
    fn sign_in(&self, _: &str, _: &str) -> Result<SignIn, AccountError> {
        unreachable!("syncing never signs in")
    }

    fn sign_up(&self, _: &str, _: &str) -> Result<NewAccount, AccountError> {
        unreachable!("syncing never signs up")
    }

    fn new_codes(&self, _: &SignIn, _: &str) -> Result<Vec<String>, AccountError> {
        unreachable!()
    }

    fn sign_out(&self, _: &SignIn) -> Result<(), AccountError> {
        unreachable!("syncing never signs out")
    }

    fn everything(&self, sign_in: &SignIn) -> Result<Answer<Everything>, AccountError> {
        self.call(|| self.trackit.everything(sign_in))
    }

    fn send(
        &self,
        sign_in: &SignIn,
        titles: &[TitleToSend],
    ) -> Result<Answer<HashMap<TitleNumber, AccountTitle>>, AccountError> {
        self.call(|| self.trackit.send(sign_in, titles))
    }
}

#[test]
fn it_can_be_killed_at_any_step_and_ends_the_same() {
    for calls_left in 1..=4 {
        for is_after_the_call in [false, true] {
            let site = site();
            let mut computer = signed_in(&site);
            // More titles than go at once.
            let movies: Vec<_> = (0..150)
                .map(|number| format!("Boat {number}x.mkv"))
                .collect();
            computer.add_movies(&movies.iter().map(String::as_str).collect::<Vec<_>>());
            for number in 0..150 {
                let name = format!("Boat {number}x");
                computer.match_to(TitleKind::Movie, &name, 1_000 + number, MatchState::Sure);
                computer.mark(&movie(&name), true, 500);
            }
            site.on_the_website(VIEWER, BOATS, |boats| {
                boats.watched.insert(None);
            });

            let killed = UntilKilled {
                trackit: computer.trackit(),
                calls_left: AtomicUsize::new(calls_left),
                is_after_the_call,
            };
            let _ = computer.try_sync(&killed, 1_000).result;
            computer.sync(1_100);

            assert_eq!(site.titles(VIEWER).len(), 151);
            assert!(
                site.titles(VIEWER)
                    .values()
                    .all(|title| title.watched.len() == 1)
            );
            assert_eq!(computer.known(&movie("Paper Boats")), (true, None));
            let sent = posts(&site);
            assert!(!computer.sync(1_200));
            assert_eq!(posts(&site), sent);
        }
    }
}

#[test]
fn a_video_that_plays_while_it_syncs_keeps_its_newest_minute() {
    let site = site();
    let (mut home, mut work) = (signed_in(&site), signed_in(&site));
    let is_done = AtomicBool::new(false);
    let path = home.path.clone();

    thread::scope(|scope| {
        scope.spawn(|| {
            let mut store = SqliteStore::open(&path).unwrap();
            for second in 1..=80 {
                play(&mut store, &episode("Tide", 1, 1), second, 1_000);
                thread::sleep(Duration::from_millis(2));
            }
            is_done.store(true, Ordering::SeqCst);
        });
        let mut other = 85;
        while !is_done.load(Ordering::SeqCst) {
            // The other computer is somewhere else in the same episode, but earlier.
            other = if other == 85 { 86 } else { 85 };
            work.play(&episode("Tide", 1, 1), other, 900);
            home.sync(1_000);
        }
    });
    home.sync(2_000);
    work.sync(2_000);

    let place = site.title(VIEWER, TIDE).unwrap().places[&Some((1, 1))];
    assert_eq!(place.seconds, 80);
    assert_eq!(home.known(&episode("Tide", 1, 1)), (false, Some(80)));
    assert_eq!(work.known(&episode("Tide", 1, 1)), (false, Some(80)));
}
