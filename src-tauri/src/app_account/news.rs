//! New episodes that TrackIt tells of. The list and the switches are those of the website, and
//! what is saved here only shows them at once.

use std::sync::atomic::Ordering;

use forgaya_actions::{
    AccountError, AccountStore, News, NewsStore, Notice, SignIn, Switch, SyncError, Which,
    keep_notices,
};

use super::{AppAccount, Shared, is_syncing, locked};
use crate::messages::{AccountEventMessage, NewsMessage, Problem};

/// Shows notices on the desktop, oldest first.
pub type Desktop = Box<dyn Fn(&[Notice]) + Send + Sync>;

/// How often the list is asked for again, because the viewer changes it meanwhile.
const TRIES: usize = 3;

impl AppAccount {
    pub fn news(&self) -> Result<NewsMessage, Problem> {
        self.0.news_message()
    }

    pub fn mark_read(&self, which: &Which) -> Result<(), Problem> {
        self.change_news(
            |sign_in| self.0.trackit.mark_read(sign_in, which),
            |news, ()| news.mark_read(which),
        )
    }

    pub fn delete_notices(&self, which: &Which) -> Result<(), Problem> {
        self.change_news(
            |sign_in| self.0.trackit.delete(sign_in, which),
            |news, ()| news.delete(which),
        )
    }

    /// Turns the switch of a series, here and on the website. `name` is what it is called.
    pub fn switch(&self, series: u32, name: String, is_on: bool) -> Result<(), Problem> {
        let name = Some(name).filter(|name| !name.is_empty());
        let switch = Switch {
            series,
            is_on,
            name,
        };
        self.change_news(
            |sign_in| self.0.trackit.switch(sign_in, &switch),
            |news, now| news.switched(series, now),
        )
    }

    /// Whether new notices come on the desktop too. The list has them either way.
    pub fn show_on_desktop(&self, shows: bool) -> Result<(), Problem> {
        self.0.store()?.show_on_desktop(shows)?;
        self.0.tell_news();
        Ok(())
    }

    /// The viewer pressed a notice on the desktop.
    pub fn open_notices(&self) {
        locked(&self.0.listeners).send(&AccountEventMessage::OpenNotices);
    }

    /// Changes it on the website first, and then here.
    fn change_news<T>(
        &self,
        ask: impl FnOnce(&SignIn) -> Result<T, AccountError>,
        change: impl FnOnce(&mut forgaya_actions::SavedNews, T),
    ) -> Result<(), Problem> {
        let shared = &self.0;
        let visit = shared.store()?.account()?.map_or(0, |saved| saved.visit);
        let Some(sign_in) = shared.parts.vault.key()?.map(SignIn::new) else {
            return Err(shared.problem_of(AccountError::Ended, visit));
        };

        shared.news_changes.fetch_add(1, Ordering::SeqCst);
        let answer = ask(&sign_in);
        {
            let _news = locked(&shared.news);
            shared.news_changes.fetch_add(1, Ordering::SeqCst);
            let answer = answer.map_err(|error| shared.problem_of(error, visit))?;
            let mut store = shared.store()?;
            if store.account()?.is_some_and(|saved| saved.visit == visit) {
                let mut news = store.news()?;
                change(&mut news, answer);
                store.save_news(&news)?;
            }
        }
        shared.tell_news();
        Ok(())
    }
}

impl Shared {
    /// Saves the switches that a sync brought, and asks what is new. `changes` is how often
    /// the viewer had changed something when the sync began.
    pub(super) fn follow_news(
        &self,
        visit: i64,
        switches: Option<Vec<Switch>>,
        changes: u64,
    ) -> Result<(), SyncError> {
        let can_notify = switches.is_some();
        self.save_if(visit, changes, |store| {
            let mut news = store.news()?;
            news.switches = switches;
            store.save_news(&news)?;
            Ok(())
        })?;
        // The key can be a new one since the sync began.
        let key = self.parts.vault.key().ok().flatten();
        let Some(sign_in) = key.filter(|_| can_notify).map(SignIn::new) else {
            return Ok(());
        };

        for _ in 0..TRIES {
            let changes = self.news_changes.load(Ordering::SeqCst);
            let notices = self.trackit.notices(&sign_in)?;
            let fresh = self.save_if(visit, changes, |store| {
                let fresh = keep_notices(store, notices)?;
                Ok((fresh, store.shows_on_desktop()?))
            })?;
            if let Some((fresh, shows)) = fresh {
                if shows && !fresh.is_empty() {
                    (self.parts.desktop)(&fresh);
                }
                break;
            }
        }
        Ok(())
    }

    /// Does nothing if the viewer changed something meanwhile, or signed out.
    fn save_if<T>(
        &self,
        visit: i64,
        changes: u64,
        save: impl FnOnce(&mut dyn NewsStore) -> Result<T, forgaya_actions::StoreError>,
    ) -> Result<Option<T>, SyncError> {
        let _news = locked(&self.news);
        let mut store = forgaya_store::SqliteStore::open(&self.parts.saved_in)?;
        let is_same = store.account()?.is_some_and(|saved| saved.visit == visit)
            && self.news_changes.load(Ordering::SeqCst) == changes;
        Ok(is_same.then(|| save(&mut store)).transpose()?)
    }

    fn news_message(&self) -> Result<NewsMessage, Problem> {
        let store = self.store()?;
        let is_on = store.account()?.is_some_and(|saved| is_syncing(&saved));
        let news = if is_on { store.news()? } else { <_>::default() };
        Ok(NewsMessage::new(news, store.shows_on_desktop()?))
    }

    /// Tells the screens the news, if they do not know them yet.
    pub(super) fn tell_news(&self) {
        let mut listeners = locked(&self.listeners);
        let Ok(news) = self.news_message() else {
            return;
        };
        if listeners.told_news.as_ref() != Some(&news) {
            listeners.told_news = Some(news.clone());
            listeners.send(&AccountEventMessage::News { news });
        }
    }
}
