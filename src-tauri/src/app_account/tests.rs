//! The account as the screens see it, with a real SQLite file and a pretend TrackIt. All
//! titles and addresses are made up.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use forgaya_actions::{
    Dated, LibraryFolders, LibraryStore, MatchStore, ProgressStore, SavedMatch, VaultError, Which,
};
use forgaya_core::{CatalogTitle, MatchState, TitleKey, TitleKind, VideoKey};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::memory_vault::MemoryVault;

#[allow(dead_code, reason = "these tests ask only a part of what it can do")]
#[path = "../../../crates/trackit/tests/pretend/mod.rs"]
mod pretend;

use pretend::{PretendTrackIt, Trouble};

const VIEWER: &str = "viewer@example.com";
const OTHER: &str = "other@example.com";
const PASSWORD: &str = "made-up-password1";
const BOATS: pretend::Number = ("movie", 101);

/// Fast enough to test, and slow enough to see what waits.
const FAST: Pace = Pace {
    after_a_mark: Duration::from_millis(150),
    while_playing: Duration::from_millis(400),
    regular: Duration::from_hours(1),
    resting: Duration::from_millis(300),
};

/// The passwords outlive the app, as they do in Windows.
#[derive(Clone, Default)]
struct SharedVault {
    kept: Arc<MemoryVault>,
    is_locked: Arc<AtomicBool>,
}

impl SharedVault {
    /// From now on it can be read, but not changed.
    fn lock(&self) {
        self.is_locked.store(true, Ordering::SeqCst);
    }

    fn may_change(&self) -> Result<(), VaultError> {
        if self.is_locked.load(Ordering::SeqCst) {
            return Err(VaultError("it is locked".into()));
        }
        Ok(())
    }
}

impl KeyVault for SharedVault {
    fn key(&self) -> Result<Option<String>, VaultError> {
        self.kept.key()
    }

    fn save_key(&self, key: &str) -> Result<(), VaultError> {
        self.may_change()?;
        self.kept.save_key(key)
    }

    fn forget_key(&self) -> Result<(), VaultError> {
        self.may_change()?;
        self.kept.forget_key()
    }
}

struct Viewer {
    disk: TempDir,
    site: PretendTrackIt,
    vault: SharedVault,
    /// What showed on the desktop.
    desktop: Arc<Mutex<Vec<String>>>,
}

struct Screens(Receiver<Value>);

impl Screens {
    /// Waits until such an event comes, and passes over the others.
    fn wait_for(&self, is_it: impl Fn(&Value) -> bool) -> Value {
        let end = Instant::now() + Duration::from_secs(10);
        let mut seen = Vec::new();
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            let Ok(event) = self.0.recv_timeout(left) else {
                break;
            };
            if is_it(&event) {
                return event;
            }
            seen.push(event);
        }
        panic!("it did not come: {seen:?}");
    }

    fn wait_for_sync(&self, state: &str) -> Value {
        let event = self.wait_for(|event| event["account"]["sync"]["state"] == state);
        event["account"].clone()
    }

    fn wait_for_state(&self, state: &str) -> Value {
        self.wait_for(|event| event["account"]["state"] == state)["account"].clone()
    }
}

fn boats() -> VideoKey {
    VideoKey {
        title: TitleKey::new(TitleKind::Movie, "Paper Boats", None),
        episode: None,
    }
}

impl Viewer {
    fn new() -> Self {
        let site = PretendTrackIt::start();
        site.add_account(VIEWER, PASSWORD);
        site.add_account(OTHER, PASSWORD);
        site.set_time(1_798_400_000);
        let viewer = Self {
            disk: tempfile::tempdir().unwrap(),
            site,
            vault: SharedVault::default(),
            desktop: Arc::default(),
        };
        viewer.save_a_library();
        viewer
    }

    fn save_a_library(&self) {
        let mut store = self.store();
        store
            .change_folders(&LibraryFolders {
                main: "/media".into(),
                movies: "Films".to_owned(),
                series: "Shows".to_owned(),
            })
            .unwrap();
        let saved = SavedMatch {
            state: MatchState::Sure,
            id: Some(BOATS.1),
            decided_at: 1,
        };
        store.save_match(&boats().title, saved).unwrap();
        let about = Dated {
            value: CatalogTitle {
                id: BOATS.1,
                title: "Paper Boats".to_owned(),
                ..CatalogTitle::default()
            },
            read_at: i64::MAX,
        };
        store.save_title(TitleKind::Movie, &about).unwrap();
    }

    fn saved_in(&self) -> PathBuf {
        self.disk.path().join("forgaya.db")
    }

    fn store(&self) -> SqliteStore {
        SqliteStore::open(&self.saved_in()).unwrap()
    }

    /// Opens Forgaya, and gives what the screens hear, the state now first.
    fn open(&self) -> (AppAccount, Value, Screens) {
        let opened = self.open_without_syncing();
        opened.0.start();
        opened
    }

    fn open_without_syncing(&self) -> (AppAccount, Value, Screens) {
        let account = AppAccount::new(AccountParts {
            saved_in: self.saved_in(),
            vault: Box::new(self.vault.clone()),
            address: self.site.address.clone(),
            pace: FAST,
            desktop: {
                let desktop = Arc::clone(&self.desktop);
                Box::new(move |notices| {
                    let ids = notices.iter().map(|notice| notice.id.clone());
                    desktop.lock().unwrap().extend(ids);
                })
            },
        });
        let (tell, told) = mpsc::channel();
        let now = account
            .follow(move |event| tell.send(json_of(event)).is_ok())
            .unwrap();
        (account, json_of(&now), Screens(told))
    }

    /// Signs in as someone who is let in at once by the website in their browser.
    fn sign_in(&self, account: &AppAccount, email: &str) -> Result<bool, Problem> {
        account.sign_in(|page| {
            let back = self.site.allow(page, email);
            thread::spawn(move || open_in_browser(&back));
            true
        })
    }

    fn signed_in(&self) -> (AppAccount, Screens) {
        let (account, _, screens) = self.open();
        assert_eq!(self.sign_in(&account, VIEWER), Ok(true));
        screens.wait_for_sync("done");
        (account, screens)
    }

    fn mark(&self, watched: bool) {
        self.store()
            .change_watches(&[boats()], now(), &|watch, now| watch.marked(watched, now))
            .unwrap();
    }

    fn is_watched(&self) -> bool {
        self.store().progress().unwrap().about(&boats()).watched
    }

    fn is_watched_there(&self) -> bool {
        let title = self.site.title(VIEWER, BOATS);
        title.is_some_and(|title| title.watched.contains(&None))
    }

    fn times_asked(&self) -> usize {
        let asked = self.site.asked();
        asked
            .iter()
            .filter(|asked| *asked == "GET /api/sync")
            .count()
    }
}

/// What a browser does with an address: it asks for it, and gets a page or another address.
fn open_in_browser(address: &str) -> String {
    let (host, path) = address["http://".len()..].split_once('/').unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    write!(stream, "GET /{path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

fn json_of(message: &impl serde::Serialize) -> Value {
    serde_json::to_value(message).unwrap()
}

fn wait_until(is_it: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_it() {
        assert!(start.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn signing_in_brings_what_was_watched_elsewhere() {
    let viewer = Viewer::new();
    viewer.site.on_the_website(VIEWER, BOATS, |boats| {
        boats.watched.insert(None);
    });
    let (account, at_first, screens) = viewer.open();
    assert_eq!(at_first, json!({ "state": "signedOut", "hasEnded": false }));

    viewer.sign_in(&account, VIEWER).unwrap();

    screens.wait_for(|event| *event == json!({ "kind": "libraryChanged" }));
    let done = screens.wait_for_sync("done");
    assert_eq!(
        done,
        json!({
            "state": "signedIn",
            "email": VIEWER,
            "isVerified": true,
            "sync": { "state": "done", "at": done["sync"]["at"] },
        })
    );
    assert!(done["sync"]["at"].as_i64().unwrap() > 1_700_000_000);
    assert!(viewer.is_watched());
}

#[test]
fn the_browser_hears_how_it_went() {
    let viewer = Viewer::new();
    let (account, _, _) = viewer.open();
    let hears = |email: &str| {
        let (tell, told) = mpsc::channel();
        let result = account.sign_in(|page| {
            let (back, tell) = (viewer.site.allow(page, email), tell.clone());
            thread::spawn(move || tell.send(open_in_browser(&back)));
            true
        });
        (result, told.recv().unwrap())
    };

    let (result, page) = hears(VIEWER);
    assert_eq!(result, Ok(true));
    assert!(page.contains("/connect/done\r\n"), "{page}");

    account.sign_out().unwrap();
    viewer.site.be_in(Trouble::Down);
    let (result, page) = hears(VIEWER);
    assert_eq!(result, Err(Problem::TrackitUnreachable));
    assert!(page.contains("/connect/done?problem=1\r\n"), "{page}");
    wait_until(|| viewer.vault.key().unwrap().is_none());
}

#[test]
fn a_website_without_this_sign_in_and_a_missing_browser_are_told() {
    let viewer = Viewer::new();
    let (account, _, _) = viewer.open();

    viewer.site.be_in(Trouble::NotReady);
    let problem = viewer.sign_in(&account, VIEWER);
    assert_eq!(problem, Err(Problem::TrackitNotReady));
    assert_eq!(account.sign_in(|_| false), Err(Problem::BrowserUnusable));

    assert_eq!(viewer.vault.key().unwrap(), None);
    assert_eq!(viewer.store().account().unwrap(), None);
}

#[test]
fn who_gives_up_is_not_signed_in_and_can_begin_again() {
    let viewer = Viewer::new();
    let (account, _, _) = viewer.open();
    let (tell, told) = mpsc::channel();
    let waiting = {
        let account = account.clone();
        thread::spawn(move || account.sign_in(|page| tell.send(page.to_owned()).is_ok()))
    };
    let old_page = told.recv().unwrap();

    account.stop_signing_in();

    assert_eq!(waiting.join().unwrap(), Ok(false));
    let back = viewer.site.allow(&old_page, VIEWER);
    let host = back["http://".len()..].split_once('/').unwrap().0;
    assert!(TcpStream::connect(host).is_err());
    assert_eq!(viewer.vault.key().unwrap(), None);
    assert_eq!(viewer.sign_in(&account, VIEWER), Ok(true));
}

// TrackIt deletes an account that is not confirmed, and the same address can have a new one.
#[test]
fn a_new_account_with_the_address_of_a_deleted_one_gets_everything_again() {
    let viewer = Viewer::new();
    viewer.mark(true);
    let (account, screens) = viewer.signed_in();
    assert!(viewer.is_watched_there());
    viewer.site.delete_account(VIEWER);
    account.sync_now();
    screens.wait_for_state("signedOut");

    viewer.site.add_account(VIEWER, PASSWORD);
    assert_eq!(viewer.sign_in(&account, VIEWER), Ok(true));
    account.finish();

    let boats = viewer.site.title(VIEWER, BOATS);
    assert!(boats.is_some_and(|boats| boats.watched.contains(&None)));
}

#[test]
fn signing_in_again_says_at_once_that_it_syncs() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    account.sign_out().unwrap();
    let (account, _, screens) = viewer.open_without_syncing();

    viewer.sign_in(&account, VIEWER).unwrap();

    let now = screens.wait_for_state("signedIn");
    assert_eq!(now["sync"], json!({ "state": "running" }));
}

#[test]
fn saved_data_that_can_not_be_read_for_a_while_does_not_end_the_syncing() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    account.finish();
    drop((account, screens));
    viewer.mark(true);
    let (account, _, _screens) = viewer.open_without_syncing();
    let (saved, away) = (viewer.saved_in(), viewer.disk.path().join("away"));
    fs::rename(&saved, &away).unwrap();
    fs::write(&saved, "This is not what was saved. ".repeat(100)).unwrap();
    account.start();
    thread::sleep(Duration::from_millis(300));

    fs::rename(&away, &saved).unwrap();
    account.sync_now();
    account.finish();

    assert!(viewer.is_watched_there());
}

#[test]
fn a_restart_stays_signed_in_and_syncs_at_once() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    account.finish();
    drop((account, screens));
    viewer.mark(true);

    let (_account, at_first, screens) = viewer.open();

    assert_eq!(at_first["state"], "signedIn");
    assert_eq!(at_first["sync"]["state"], "done");
    screens.wait_for_sync("done");
    assert!(viewer.is_watched_there());
}

#[test]
fn a_few_marks_together_become_one_sync() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    let before = viewer.times_asked();

    // Saving can be slow on Windows, and is not what this is about.
    for watched in [true, false, true] {
        viewer.mark(watched);
    }
    for _ in 0..3 {
        account.changed();
    }
    assert!(account.is_busy());
    viewer.site.wait_for("GET /api/sync", before + 1);
    account.finish();

    assert!(viewer.is_watched_there());
    assert_eq!(viewer.times_asked(), before + 1);
}

#[test]
fn one_that_is_asked_for_while_another_runs_comes_after_it() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    let before = viewer.times_asked();
    viewer.site.be_in(Trouble::Hangs);
    account.sync_now();
    viewer.site.wait_for("GET /api/sync", before + 1);

    for _ in 0..5 {
        account.sync_now();
    }
    assert_eq!(viewer.times_asked(), before + 1);
    viewer.site.be_in(Trouble::None);
    account.finish();

    assert_eq!(viewer.times_asked(), before + 2);
}

#[test]
fn while_a_video_plays_it_syncs_now_and_then() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    let before = viewer.times_asked();

    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1_100) {
        account.is_playing();
        thread::sleep(Duration::from_millis(20));
    }

    let times = viewer.times_asked() - before;
    assert!((1..=2).contains(&times), "{times}");
}

#[test]
fn a_sign_in_that_trackit_ended_asks_to_sign_in_again_and_keeps_the_marks() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.mark(true);
    viewer.site.end_sign_ins();

    account.sync_now();

    let ended = screens.wait_for_state("signedOut");
    assert_eq!(ended, json!({ "state": "signedOut", "hasEnded": true }));
    assert_eq!(viewer.vault.key().unwrap(), None);
    assert!(viewer.is_watched());

    viewer.sign_in(&account, VIEWER).unwrap();
    screens.wait_for_sync("done");
    assert!(viewer.is_watched_there());
}

#[test]
fn trouble_does_not_sign_anyone_out() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();

    for (trouble, problem) in [
        (Trouble::Down, "trackitUnreachable"),
        (Trouble::NotReady, "trackitNotReady"),
    ] {
        viewer.site.be_in(trouble);
        account.sync_now();
        let failed = screens.wait_for_sync("failed");
        assert_eq!(failed["sync"]["problem"], json!({ "kind": problem }));
        assert!(failed["sync"]["at"].is_i64());
    }

    viewer.site.be_in(Trouble::None);
    account.sync_now();
    screens.wait_for_sync("done");
}

#[test]
fn signing_out_works_without_the_internet_and_keeps_the_marks() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.mark(true);
    viewer.site.be_in(Trouble::Hangs);

    let start = Instant::now();
    account.sign_out().unwrap();
    assert!(start.elapsed() < Duration::from_secs(2));

    let out = screens.wait_for_state("signedOut");
    assert_eq!(out, json!({ "state": "signedOut", "hasEnded": false }));
    assert_eq!(viewer.vault.key().unwrap(), None);
    assert!(viewer.is_watched());
    // TrackIt hears of it as soon as it can be reached.
    viewer.site.be_in(Trouble::None);
    wait_until(|| viewer.site.sign_ins() == 0);
}

#[test]
fn a_sign_in_that_can_not_be_removed_here_is_ended_there() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.vault.lock();

    let problem = account.sign_out().unwrap_err();

    assert_eq!(json_of(&problem)["kind"], "keyStoreUnusable");
    screens.wait_for_state("signedOut");
    wait_until(|| viewer.site.sign_ins() == 0);
}

#[test]
fn signing_out_in_the_middle_of_a_sync_changes_nothing_more() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.site.on_the_website(VIEWER, BOATS, |boats| {
        boats.watched.insert(None);
    });
    let before = viewer.times_asked();
    viewer.site.be_in(Trouble::Hangs);
    account.sync_now();
    viewer.site.wait_for("GET /api/sync", before + 1);

    account.sign_out().unwrap();
    viewer.site.be_in(Trouble::None);
    screens.wait_for_state("signedOut");
    thread::sleep(Duration::from_millis(200));

    assert!(!viewer.is_watched());
}

#[test]
fn another_account_waits_for_the_answer_also_after_a_restart() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.mark(true);
    account.sync_now();
    screens.wait_for_sync("done");
    account.sign_out().unwrap();
    viewer.sign_in(&account, OTHER).unwrap();

    let asks = json!({ "state": "joining", "email": OTHER, "before": VIEWER });
    assert_eq!(screens.wait_for_state("joining"), asks);
    account.sync_now();
    assert!(!account.is_busy());

    let (again, at_first, screens) = viewer.open();
    assert_eq!(at_first, asks);
    again.answer_joining(false).unwrap();
    let done = screens.wait_for_sync("done");
    assert_eq!(done["email"], OTHER);
    assert!(viewer.site.titles(OTHER).is_empty());
}

#[test]
fn closing_syncs_what_was_marked_just_before() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    viewer.mark(true);
    account.changed();

    account.finish();

    assert!(viewer.is_watched_there());
    assert!(!account.is_busy());
}

#[test]
fn closing_waits_only_for_a_while() {
    let runner = Runner::new(FAST);
    runner.turn(true);
    let start = Instant::now();

    // Nothing runs here, so it never ends by itself.
    runner.finish(Duration::from_millis(200));

    let waited = start.elapsed();
    assert!(waited >= Duration::from_millis(200) && waited < Duration::from_secs(5));
}

#[test]
fn a_sync_that_breaks_off_is_not_the_last_one() {
    let runner = Arc::new(Runner::new(FAST));
    let times = Arc::new(AtomicUsize::new(0));
    let (running, counted) = (Arc::clone(&runner), Arc::clone(&times));
    thread::spawn(move || {
        running.run(
            &|| {
                let is_first = counted.fetch_add(1, Ordering::SeqCst) == 0;
                assert!(!is_first, "this panic is part of the test");
            },
            &|| {},
        );
    });
    runner.turn(true);
    wait_until(|| times.load(Ordering::SeqCst) == 1 && !runner.is_busy());

    runner.ask_within(Duration::ZERO);

    wait_until(|| times.load(Ordering::SeqCst) == 2 && !runner.is_busy());
}

#[test]
fn a_sign_in_that_nobody_uses_is_forgotten_at_the_next_start() {
    let viewer = Viewer::new();
    viewer.vault.save_key("left over").unwrap();

    let _open = viewer.open();

    wait_until(|| viewer.vault.key().unwrap().is_none());
}

#[test]
fn without_the_saved_sign_in_it_has_ended() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.vault.forget_key().unwrap();

    account.sync_now();

    assert_eq!(screens.wait_for_state("signedOut")["hasEnded"], true);
}

#[test]
fn the_sign_in_and_the_password_are_never_in_the_saved_data() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    let sign_in = viewer.vault.key().unwrap().unwrap();
    account.finish();
    drop(screens);

    for file in fs::read_dir(viewer.disk.path()).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap();
        let words = String::from_utf8_lossy(&bytes);
        assert!(!words.contains(PASSWORD));
        assert!(!words.contains(&sign_in));
    }
}

#[test]
fn new_codes_replace_the_old_ones() {
    let viewer = Viewer::new();
    let (account, _, screens) = viewer.open();
    let email = VIEWER;
    assert_eq!(viewer.sign_in(&account, email), Ok(true));
    screens.wait_for_sync("done");
    let old = viewer.site.codes(email);

    assert_eq!(
        json_of(&account.new_codes("wrong").unwrap_err()),
        json!({ "kind": "notYourPassword" })
    );
    assert_eq!(viewer.site.codes(email), old);
    let new = account.new_codes(PASSWORD).unwrap();

    assert_eq!(new.len(), 10);
    assert_ne!(new, old);
    assert_eq!(viewer.site.codes(email), new);
}

#[test]
fn new_codes_say_what_went_wrong() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    let new_codes = || account.new_codes(PASSWORD).unwrap_err();

    viewer.site.be_in(Trouble::NotReady);
    assert_eq!(json_of(&new_codes()), json!({ "kind": "noNewCodesYet" }));
    viewer.site.be_in(Trouble::LosesAnswers);
    assert_eq!(json_of(&new_codes()), json!({ "kind": "newCodesUnsure" }));
    // The new ones are there, and nobody has seen them.
    assert_eq!(viewer.site.codes(VIEWER).len(), 10);
    viewer.site.be_in(Trouble::None);
    account.new_codes(PASSWORD).unwrap();

    // Nothing of this signs anyone out, but TrackIt can have done it.
    assert!(viewer.store().account().unwrap().unwrap().is_signed_in);
    viewer.site.end_sign_ins();
    new_codes();
    assert_eq!(
        screens.wait_for_state("signedOut"),
        json!({ "state": "signedOut", "hasEnded": true })
    );
}

#[test]
fn closing_asks_first_while_codes_are_not_saved() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    let is_question = |event: &Value| *event == json!({ "kind": "askBeforeClosing" });
    assert!(!account.asks_before_closing());
    assert!(!account.has_new_codes());

    account.new_codes(PASSWORD).unwrap();
    assert!(account.has_new_codes());
    assert!(account.asks_before_closing());
    screens.wait_for(is_question);
    // It is asked each time, until the viewer has said something.
    assert!(account.asks_before_closing());
    screens.wait_for(is_question);
    account.codes_are_saved();
    assert!(!account.asks_before_closing());

    account.new_codes(PASSWORD).unwrap();
    assert!(account.asks_before_closing());
    account.codes_are_saved();
    account.new_codes("wrong").unwrap_err();
    assert!(!account.asks_before_closing());
}

#[test]
fn a_wrong_password_does_not_make_codes_saved_that_wait() {
    let viewer = Viewer::new();
    let (account, _screens) = viewer.signed_in();
    account.new_codes(PASSWORD).unwrap();

    account.new_codes("wrong").unwrap_err();

    assert!(account.asks_before_closing());
}

// The page was loaded anew, so the codes are gone, and nothing is left to ask about.
#[test]
fn closing_does_not_ask_when_no_screen_has_the_codes() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    account.new_codes(PASSWORD).unwrap();
    account.follow(|_| true).unwrap();
    assert!(!account.asks_before_closing());

    let viewer = Viewer::new();
    let (account, gone) = viewer.signed_in();
    account.new_codes(PASSWORD).unwrap();
    drop(gone);
    assert!(!account.asks_before_closing());
    drop(screens);
}

#[test]
fn closing_asks_also_while_the_codes_are_on_their_way() {
    let viewer = Viewer::new();
    let (account, screens) = viewer.signed_in();
    viewer.site.be_in(Trouble::Hangs);
    let asking = {
        let account = account.clone();
        thread::spawn(move || account.new_codes(PASSWORD))
    };
    viewer.site.wait_for("POST /api/auth/recovery-codes", 1);

    assert!(account.asks_before_closing());

    viewer.site.be_in(Trouble::None);
    asking.join().unwrap().unwrap();
    drop(screens);
}

const LIGHTS: pretend::Number = ("tv", 202);

/// A viewer with a series on the website, whose new episodes it tells of.
fn with_a_series() -> Viewer {
    let viewer = Viewer::new();
    viewer.site.on_the_website(VIEWER, LIGHTS, |lights| {
        lights.name = "Northern Lights".to_owned();
        lights.notify = true;
    });
    viewer
}

fn is_news(event: &Value) -> bool {
    event["kind"] == "news"
}

#[test]
fn a_new_episode_comes_into_the_list_and_once_on_the_desktop() {
    let viewer = with_a_series();
    let old = "2026-12-29T08:00:12.000Z";
    viewer.site.new_episode(VIEWER, LIGHTS.1, (1, 9), old);
    let (account, screens) = viewer.signed_in();
    let at_first = json_of(&account.news().unwrap());
    assert_eq!(at_first["canNotify"], true);
    assert_eq!(at_first["unread"], 1);
    assert_eq!(
        at_first["switches"],
        json!([{ "series": 202, "isOn": true, "name": "Northern Lights" }])
    );
    // It was there before this computer asked for the first time.
    assert!(viewer.desktop.lock().unwrap().is_empty());

    let new = "2026-12-30T08:00:12.034Z";
    viewer.site.new_episode(VIEWER, LIGHTS.1, (2, 1), new);
    account.sync_now();

    let news = screens.wait_for(|event| is_news(event) && event["news"]["unread"] == 2);
    assert_eq!(
        news["news"]["notices"][0],
        json!({
            "id": news["news"]["notices"][0]["id"],
            "series": 202,
            "title": "New Episode: Northern Lights",
            "words": "Season 2, Episode 1 is now available.",
            "season": 2,
            "episode": 1,
            "episodeName": "Quiet Water",
            "isRead": false,
            "madeAt": 1_798_617_612_034_i64,
        })
    );
    wait_until(|| viewer.desktop.lock().unwrap().len() == 1);
    account.sync_now();
    account.finish();
    assert_eq!(viewer.desktop.lock().unwrap().len(), 1);

    // Opened again, everything shows at once.
    drop(account);
    let (account, _, _) = viewer.open_without_syncing();
    assert_eq!(json_of(&account.news().unwrap()), news["news"]);
}

#[test]
fn reading_deleting_and_switching_are_the_same_on_both() {
    let viewer = with_a_series();
    for minute in 10..13 {
        let made_at = format!("2026-12-29T08:{minute}:12.000Z");
        viewer.site.new_episode(VIEWER, LIGHTS.1, (1, 2), &made_at);
    }
    let (account, screens) = viewer.signed_in();
    let news = || json_of(&account.news().unwrap());
    let id = news()["notices"][1]["id"].as_str().unwrap().to_owned();

    account.mark_read(&Which::These(vec![id.clone()])).unwrap();
    assert_eq!(viewer.site.notices(VIEWER), (3, 2));
    assert_eq!(news()["unread"], 2);
    assert_eq!(news()["notices"][1]["isRead"], true);
    screens.wait_for(|event| is_news(event) && event["news"]["unread"] == 2);
    account.delete_notices(&Which::These(vec![id])).unwrap();
    assert_eq!(viewer.site.notices(VIEWER), (2, 2));
    assert_eq!(news()["notices"].as_array().unwrap().len(), 2);
    account.mark_read(&Which::All).unwrap();
    assert_eq!(viewer.site.notices(VIEWER), (2, 0));

    account
        .switch(LIGHTS.1, "Northern Lights".to_owned(), false)
        .unwrap();
    assert!(!viewer.site.title(VIEWER, LIGHTS).unwrap().notify);
    assert_eq!(news()["switches"][0]["isOn"], false);

    // And the other way round.
    viewer
        .site
        .on_the_website(VIEWER, LIGHTS, |lights| lights.notify = true);
    account.sync_now();
    screens.wait_for(|event| is_news(event) && event["news"]["switches"][0]["isOn"] == true);
}

#[test]
fn without_the_website_nothing_changes_and_it_is_said() {
    let viewer = with_a_series();
    let made_at = "2026-12-29T08:00:12.000Z";
    viewer.site.new_episode(VIEWER, LIGHTS.1, (1, 2), made_at);
    let (account, screens) = viewer.signed_in();
    let before = account.news().unwrap();

    viewer.site.be_in(Trouble::Down);
    let problem = Err(Problem::TrackitUnreachable);
    assert_eq!(account.mark_read(&Which::All), problem);
    assert_eq!(account.delete_notices(&Which::All), problem);
    assert_eq!(account.switch(LIGHTS.1, String::new(), false), problem);
    assert_eq!(account.news().unwrap(), before);

    viewer.site.be_in(Trouble::None);
    viewer.site.end_sign_ins();
    assert_eq!(
        account.mark_read(&Which::All),
        Err(Problem::from(AccountError::Ended))
    );
    screens.wait_for_state("signedOut");
    assert_eq!(json_of(&account.news().unwrap())["canNotify"], false);
}

#[test]
fn an_older_website_and_no_account_have_no_news() {
    let viewer = with_a_series();
    viewer.site.can_not_notify(true);
    let (account, _, _) = viewer.open_without_syncing();
    let none = json!({
        "canNotify": false, "unread": 0, "notices": [], "switches": [], "isOnDesktop": true,
    });
    assert_eq!(json_of(&account.news().unwrap()), none);
    drop(account);

    let (account, _screens) = viewer.signed_in();
    assert_eq!(json_of(&account.news().unwrap()), none);
    let asked = viewer.site.asked();
    assert!(!asked.iter().any(|asked| asked.contains("notifications")));
}

#[test]
fn notices_stay_off_the_desktop_when_the_viewer_does_not_want_them() {
    let viewer = with_a_series();
    let (account, screens) = viewer.signed_in();

    account.show_on_desktop(false).unwrap();
    screens.wait_for(|event| is_news(event) && event["news"]["isOnDesktop"] == false);
    let made_at = "2026-12-30T08:00:12.000Z";
    viewer.site.new_episode(VIEWER, LIGHTS.1, (2, 1), made_at);
    account.sync_now();
    screens.wait_for(|event| is_news(event) && event["news"]["unread"] == 1);
    // An old one does not come later.
    account.show_on_desktop(true).unwrap();
    account.sync_now();
    account.finish();

    assert!(viewer.desktop.lock().unwrap().is_empty());
}

#[test]
fn it_goes_on_while_the_window_is_closed_and_at_once_when_it_opens() {
    let viewer = with_a_series();
    let (account, screens) = viewer.signed_in();

    account.rest(true);
    account.sync_now();
    let made_at = "2026-12-30T08:00:12.000Z";
    viewer.site.new_episode(VIEWER, LIGHTS.1, (2, 1), made_at);
    // Nobody asks for it any more.
    wait_until(|| viewer.desktop.lock().unwrap().len() == 1);

    account.rest(false);
    // The screens look in the folders and for an update then.
    screens.wait_for(|event| event["kind"] == "openedAgain");
    account.finish();
    let asked = viewer.times_asked();
    account.rest(true);
    account.rest(false);
    wait_until(|| viewer.times_asked() > asked);
}
