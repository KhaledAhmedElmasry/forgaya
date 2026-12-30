//! The account on TrackIt: who is signed in, and syncing in the background.
//!
//! Nothing in the app waits for it. Playing and marking only say that something changed.

mod news;
mod runner;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use forgaya_actions::{
    Account, AccountError, AccountStore, KeyVault, SavedAccount, SignIn, SignedIn, SyncEnd,
    SyncError, answer_joining, end_sign_in, start_sign_in, sync, tell_apart,
};
use forgaya_store::SqliteStore;
use forgaya_trackit::TrackIt;
use forgaya_trackit::browser::{Returned, Visit};
use time::OffsetDateTime;

use crate::messages::{AccountEventMessage, AccountMessage, NewsMessage, Problem, SyncMessage};
use runner::Runner;

pub use news::Desktop;
pub use runner::Pace;

/// How long the app may stay open after its window is closed, to sync what was watched
/// last.
const LAST_SYNC: Duration = Duration::from_secs(10);
/// How long the viewer has for signing in on the website.
const BROWSER_WITHIN: Duration = Duration::from_mins(10);

/// What is different between the real app and one in a test.
pub struct AccountParts {
    /// The file where everything is saved.
    pub saved_in: PathBuf,
    /// Keeps the sign-in.
    pub vault: Box<dyn KeyVault>,
    /// Where TrackIt is.
    pub address: String,
    pub pace: Pace,
    /// Shows new notices on the desktop.
    pub desktop: Desktop,
}

/// Every copy of it is about the same account.
#[derive(Clone)]
pub struct AppAccount(Arc<Shared>);

struct Shared {
    parts: AccountParts,
    trackit: TrackIt,
    runner: Runner,
    /// Held while someone signs in or out, so what is in the vault and what is saved always
    /// go together.
    signing: Mutex<()>,
    /// Goes up whenever the viewer goes to the browser or gives that up, so only the last
    /// time counts.
    asking: AtomicU64,
    /// Held while the news are read and saved, but not while the website is asked.
    news: Mutex<()>,
    /// Goes up when the viewer changes something in the news. What the website said before
    /// that is too old then.
    news_changes: AtomicU64,
    /// Why the last sync failed.
    problem: Mutex<Option<Problem>>,
    /// Recovery codes that the viewer has not saved yet, or that are on their way.
    has_new_codes: AtomicBool,
    listeners: Mutex<Listeners>,
}

/// It says whether anyone still listens.
type Listener = Box<dyn Fn(&AccountEventMessage) -> bool + Send>;

#[derive(Default)]
struct Listeners {
    all: Vec<Listener>,
    /// What they know already.
    told: Option<AccountMessage>,
    told_news: Option<NewsMessage>,
}

impl AppAccount {
    pub fn new(parts: AccountParts) -> Self {
        Self(Arc::new(Shared {
            trackit: TrackIt::new(&parts.address),
            runner: Runner::new(parts.pace),
            parts,
            signing: Mutex::default(),
            asking: AtomicU64::default(),
            news: Mutex::default(),
            news_changes: AtomicU64::default(),
            problem: Mutex::default(),
            has_new_codes: AtomicBool::default(),
            listeners: Mutex::default(),
        }))
    }

    /// Syncs from now on, on a thread of its own, for as long as the app is open.
    pub fn start(&self) {
        let account = self.clone();
        thread::spawn(move || {
            account.tidy();
            account.0.follow_saved();
            let shared = &account.0;
            shared.runner.run(&|| shared.sync_once(), &|| shared.tell());
        });
    }

    /// Gives the account as it is now, and calls `listener` for all that happens later.
    pub fn follow(
        &self,
        listener: impl Fn(&AccountEventMessage) -> bool + Send + 'static,
    ) -> Result<AccountMessage, Problem> {
        let mut listeners = locked(&self.0.listeners);
        let account = self.0.message()?;
        // A screen that begins anew has no codes to save any more.
        self.codes_are_saved();
        listeners.all.push(Box::new(listener));
        listeners.told = Some(account.clone());
        // They ask for the news themselves.
        listeners.told_news = None;
        Ok(account)
    }

    /// Signs in with the browser of the viewer. `open` shows a page in it. The answer comes
    /// when the viewer is back, and is `false` when they gave up here or there.
    pub fn sign_in(&self, open: impl Fn(&str) -> bool) -> Result<bool, Problem> {
        let turn = self.0.asking.fetch_add(1, Ordering::SeqCst) + 1;
        // If one of these can not be used, it is better to know before the browser opens.
        self.0.store()?;
        self.0.parts.vault.key()?;

        let visit = Visit::begin(&self.0.parts.address).map_err(|_| Problem::BrowserUnusable)?;
        if !open(&visit.page()) {
            return Err(Problem::BrowserUnusable);
        }
        let goes_on = || self.0.asking.load(Ordering::SeqCst) == turn;
        let (permission, browser) = match visit.wait(Instant::now() + BROWSER_WITHIN, goes_on) {
            Returned::Allowed(permission, browser) => (permission, browser),
            Returned::Refused | Returned::Nobody => return Ok(false),
        };

        let _signing = locked(&self.0.signing);
        let trackit = &self.0.trackit;
        let kept = trackit
            .sign_in(&permission)
            .map_err(Problem::from)
            .and_then(|signed_in| self.0.keep(&signed_in));
        browser.show_end(kept.is_ok());
        kept.map(|()| true)
    }

    /// Nobody waits for the browser any more. A page that is still open there leads nowhere.
    pub fn stop_signing_in(&self) {
        self.0.asking.fetch_add(1, Ordering::SeqCst);
    }

    /// Makes new recovery codes for the account that is signed in. The old ones stop
    /// working. These too come only once.
    pub fn new_codes(&self, password: &str) -> Result<Vec<String>, Problem> {
        let visit = self.0.store()?.account()?.map_or(0, |saved| saved.visit);
        let codes = match self.0.parts.vault.key()?.map(SignIn::new) {
            Some(sign_in) => self.ask_for_codes(|| self.0.trackit.new_codes(&sign_in, password)),
            None => Err(AccountError::Ended),
        };
        codes.map_err(|error| match error {
            AccountError::NotReady => Problem::NoNewCodesYet,
            error => self.0.problem_of(error, visit),
        })
    }

    /// Closing asks first from the moment that there may be codes. If there are none, it is
    /// as before.
    fn ask_for_codes<T>(
        &self,
        ask: impl FnOnce() -> Result<T, AccountError>,
    ) -> Result<T, AccountError> {
        let before = self.0.has_new_codes.swap(true, Ordering::SeqCst);
        let answer = ask();
        if answer.is_err() {
            self.0.has_new_codes.store(before, Ordering::SeqCst);
        }
        answer
    }

    /// The viewer has the recovery codes, or does without them.
    pub fn codes_are_saved(&self) {
        self.0.has_new_codes.store(false, Ordering::SeqCst);
    }

    /// Whether there may be recovery codes that the viewer has not saved.
    pub fn has_new_codes(&self) -> bool {
        self.0.has_new_codes.load(Ordering::SeqCst)
    }

    /// Whether the window has to stay open, because a screen asks about recovery codes that
    /// are not saved yet. If no screen hears it, nobody could answer.
    pub fn asks_before_closing(&self) -> bool {
        self.has_new_codes() && {
            let mut listeners = locked(&self.0.listeners);
            listeners.send(&AccountEventMessage::AskBeforeClosing);
            !listeners.all.is_empty()
        }
    }

    pub fn answer_joining(&self, add: bool) -> Result<(), Problem> {
        answer_joining(&mut self.0.store()?, add)?;
        self.0.account_changed();
        Ok(())
    }

    /// Works without the internet too. Then TrackIt keeps that sign-in until it runs out,
    /// but nobody has it any more.
    pub fn sign_out(&self) -> Result<(), Problem> {
        let _signing = locked(&self.0.signing);
        let sign_in = self.0.parts.vault.key();
        let mut store = self.0.store()?;
        let visit = store.account()?.map_or(0, |account| account.visit);
        end_sign_in(&mut store, visit, false)?;
        self.0.account_changed();

        // This comes first, because it counts most if the vault can not forget it.
        if let Ok(Some(sign_in)) = sign_in {
            let account = self.clone();
            thread::spawn(move || account.0.trackit.sign_out(&SignIn::new(sign_in)));
        }
        Ok(self.0.parts.vault.forget_key()?)
    }

    pub fn sync_now(&self) {
        self.0.runner.ask_within(Duration::ZERO);
    }

    /// The window is closed, or open again.
    pub fn rest(&self, is_resting: bool) {
        let was_resting = self.0.runner.rest(is_resting);
        if was_resting && !is_resting {
            locked(&self.0.listeners).send(&AccountEventMessage::OpenedAgain);
        }
    }

    /// Something was marked or matched. A few of these together become one sync.
    pub fn changed(&self) {
        self.0.runner.ask_within(self.0.parts.pace.after_a_mark);
    }

    /// A video is playing.
    pub fn is_playing(&self) {
        self.0.runner.ask_within(self.0.parts.pace.while_playing);
    }

    /// Whether something still waits to be synced.
    pub fn is_busy(&self) -> bool {
        self.0.runner.is_busy()
    }

    /// Waits until everything is synced, but not for long. What is left goes the next time
    /// that the app is open.
    pub fn finish(&self) {
        self.0.runner.finish(LAST_SYNC);
    }

    /// The address of the website.
    pub fn website(&self) -> &str {
        &self.0.parts.address
    }

    /// The app can have ended right between the two halves of signing in or out. Then a
    /// sign-in is left that nobody uses.
    fn tidy(&self) {
        let _signing = locked(&self.0.signing);
        let saved = self.0.store().and_then(|store| Ok(store.account()?));
        let is_signed_out = saved.is_ok_and(|saved| !saved.is_some_and(|it| it.is_signed_in));
        if is_signed_out && matches!(self.0.parts.vault.key(), Ok(Some(_))) {
            // The next start tries it again.
            let _ = self.0.parts.vault.forget_key();
        }
    }
}

impl Shared {
    fn store(&self) -> Result<SqliteStore, Problem> {
        Ok(SqliteStore::open(&self.parts.saved_in)?)
    }

    /// Keeps a new sign-in, and syncs with it.
    fn keep(&self, signed_in: &SignedIn) -> Result<(), Problem> {
        let mut store = self.store()?;
        self.parts.vault.save_key(signed_in.sign_in.as_str())?;
        start_sign_in(&mut store, &signed_in.email, signed_in.is_verified)?;
        if let Some(number) = &signed_in.number {
            tell_apart(&mut store, number)?;
        }
        self.account_changed();
        Ok(())
    }

    /// If the sign-in ended, the screens hear that too.
    fn problem_of(&self, error: AccountError, visit: i64) -> Problem {
        if error != AccountError::Ended {
            return error.into();
        }
        let ended = self.end(visit);
        self.tell();
        ended.err().unwrap_or_else(|| error.into())
    }

    /// Someone signed in or out, or answered.
    fn account_changed(&self) {
        *locked(&self.problem) = None;
        self.follow_saved();
        self.tell();
        self.tell_news();
    }

    /// Syncs if there is an account to sync with, and rests if not.
    fn follow_saved(&self) {
        let saved = self.store().and_then(|store| Ok(store.account()?));
        // If nobody knows, each sync looks again, and says what is wrong.
        let is_on = saved.map_or(true, |saved| saved.is_some_and(|saved| is_syncing(&saved)));
        self.runner.turn(is_on);
    }

    fn message(&self) -> Result<AccountMessage, Problem> {
        let saved = self.store()?.account()?;
        let at = saved.as_ref().and_then(|saved| saved.synced_at);
        let problem = locked(&self.problem).clone();
        let sync = match (problem, at) {
            _ if self.runner.is_running() => SyncMessage::Running,
            (Some(problem), at) => SyncMessage::Failed { problem, at },
            (None, Some(at)) => SyncMessage::Done { at },
            // The first one is about to begin.
            (None, None) => SyncMessage::Running,
        };
        Ok(AccountMessage::new(saved, sync))
    }

    /// Tells the screens how the account is now, if they do not know that yet.
    fn tell(&self) {
        let mut listeners = locked(&self.listeners);
        // If it can not be read, the next look at the library says so.
        let Ok(account) = self.message() else { return };
        if listeners.told.as_ref() != Some(&account) {
            listeners.told = Some(account.clone());
            listeners.send(&AccountEventMessage::Account { account });
        }
    }

    fn sync_once(&self) {
        // It stays only if the sync panics.
        *locked(&self.problem) = Some(Problem::TrackitStrange {
            details: "syncing broke off".to_owned(),
        });
        let problem = self.try_sync().err();
        *locked(&self.problem) = problem;
    }

    fn try_sync(&self) -> Result<(), Problem> {
        let mut store = self.store()?;
        let Some(saved) = store.account()?.filter(is_syncing) else {
            return Ok(());
        };
        let visit = saved.visit;
        let Some(sign_in) = self.parts.vault.key()? else {
            // Someone removed it in the settings of Windows.
            return self.end(visit);
        };

        let changes = self.news_changes.load(Ordering::SeqCst);
        let SyncEnd {
            has_changed_here,
            switches,
            result,
        } = sync(
            &self.trackit,
            &mut store,
            SignIn::new(sign_in),
            visit,
            &mut |renewed| self.renew(visit, renewed),
            &now,
        );
        if has_changed_here {
            locked(&self.listeners).send(&AccountEventMessage::LibraryChanged);
        }
        let result = result.and_then(|()| self.follow_news(visit, switches, changes));
        self.tell_news();
        match result {
            Ok(()) | Err(SyncError::SignedOut) => Ok(()),
            Err(SyncError::Account(AccountError::Ended)) => self.end(visit),
            Err(SyncError::Account(error)) => Err(error.into()),
            Err(SyncError::Store(error)) => Err(error.into()),
        }
    }

    /// TrackIt ended the sign-in. What was watched stays here.
    fn end(&self, visit: i64) -> Result<(), Problem> {
        let _signing = locked(&self.signing);
        let saved = end_sign_in(&mut self.store()?, visit, true)?;
        if !saved.is_signed_in {
            self.parts.vault.forget_key()?;
        }
        self.follow_saved();
        Ok(())
    }

    /// Keeps the new sign-in, unless the viewer signed out meanwhile.
    fn renew(&self, visit: i64, sign_in: &SignIn) {
        let _signing = locked(&self.signing);
        let saved = self.store().and_then(|store| Ok(store.account()?));
        if saved.is_ok_and(|saved| saved.is_some_and(|saved| saved.visit == visit)) {
            // If it fails, the old one still works for a while.
            let _ = self.parts.vault.save_key(sign_in.as_str());
        }
    }
}

impl Listeners {
    fn send(&mut self, event: &AccountEventMessage) {
        self.all.retain(|listener| listener(event));
    }
}

fn is_syncing(saved: &SavedAccount) -> bool {
    saved.is_signed_in && saved.joining.is_none()
}

/// Seconds since 1970.
fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
