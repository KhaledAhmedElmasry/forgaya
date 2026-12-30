//! New episodes that the website tells of. There is one list and one switch for each series,
//! both in the account, so Forgaya only shows and changes them.

use forgaya_core::EpisodePlace;

use super::{AccountError, SignIn, SyncError};
use crate::StoreError;

/// Whether the viewer hears of new episodes of a series that is in the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Switch {
    /// The number of the series in the catalog.
    pub series: u32,
    pub is_on: bool,
    /// An older TrackIt does not say it.
    pub name: Option<String>,
}

/// Something that the website tells the viewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    /// The series that it is about, if it is about one.
    pub series: Option<u32>,
    /// In the words of the website.
    pub title: String,
    pub words: String,
    pub episode: Option<EpisodePlace>,
    pub episode_name: Option<String>,
    pub is_read: bool,
    /// Milliseconds since 1970.
    pub made_at: i64,
}

/// The newest notices, and how many are not read in all.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notices {
    pub unread: u32,
    pub newest: Vec<Notice>,
}

/// What this computer knows of the news in the account.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedNews {
    /// It is `None` when the website can not do this yet.
    pub switches: Option<Vec<Switch>>,
    pub notices: Notices,
    /// What was made until then was shown on the desktop, or is too old for that. It is
    /// `None` before the website was asked for the first time.
    pub told_until: Option<i64>,
}

/// Which notices are meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Which {
    All,
    These(Vec<String>),
}

/// The part of the website that tells of new episodes.
pub trait News: Send + Sync {
    fn notices(&self, sign_in: &SignIn) -> Result<Notices, AccountError>;

    /// One that is gone already is no problem.
    fn mark_read(&self, sign_in: &SignIn, which: &Which) -> Result<(), AccountError>;

    fn delete(&self, sign_in: &SignIn, which: &Which) -> Result<(), AccountError>;

    /// Gives how the switch is then, or `None` if the series is not in the account.
    fn switch(&self, sign_in: &SignIn, switch: &Switch) -> Result<Option<Switch>, AccountError>;
}

/// Remembers the news, so they show at once, and without the internet too.
pub trait NewsStore {
    fn news(&self) -> Result<SavedNews, StoreError>;

    /// It is forgotten when the account becomes another one.
    fn save_news(&mut self, news: &SavedNews) -> Result<(), StoreError>;

    /// Whether the viewer wants new notices on the desktop. They do, until they say no.
    fn shows_on_desktop(&self) -> Result<bool, StoreError>;

    fn show_on_desktop(&mut self, shows: bool) -> Result<(), StoreError>;
}

/// Asks for the newest notices, and gives those that the viewer has not seen anywhere yet,
/// oldest first. Each is given once, and none from before the first time.
pub fn look_for_news(
    news: &dyn News,
    store: &mut dyn NewsStore,
    sign_in: &SignIn,
) -> Result<Vec<Notice>, SyncError> {
    let notices = news.notices(sign_in)?;
    let mut saved = store.news()?;

    let newest = notices.newest.iter().map(|notice| notice.made_at).max();
    let until = saved.told_until;
    let is_new = |notice: &&Notice| !notice.is_read && until.is_some_and(|it| notice.made_at > it);
    let mut fresh: Vec<_> = notices.newest.iter().filter(is_new).cloned().collect();
    fresh.sort_by_key(|notice| notice.made_at);

    saved.told_until = Some(newest.unwrap_or(0).max(until.unwrap_or(0)));
    saved.notices = notices;
    store.save_news(&saved)?;
    Ok(fresh)
}

impl SavedNews {
    /// The viewer has seen these.
    pub fn mark_read(&mut self, which: &Which) {
        let notices = &mut self.notices;
        let mut seen = 0;
        for notice in &mut notices.newest {
            if !notice.is_read && which.has(&notice.id) {
                notice.is_read = true;
                seen += 1;
            }
        }
        notices.unread = match which {
            Which::All => 0,
            Which::These(_) => notices.unread.saturating_sub(seen),
        };
    }

    /// The viewer does not want these any more.
    pub fn delete(&mut self, which: &Which) {
        self.mark_read(which);
        self.notices.newest.retain(|notice| !which.has(&notice.id));
    }

    /// The website says how a switch is now.
    pub fn switched(&mut self, series: u32, now: Option<Switch>) {
        let switches = self.switches.get_or_insert_default();
        let place = switches.iter().position(|switch| switch.series == series);
        match (place, now) {
            (Some(place), Some(now)) => switches[place] = now,
            (Some(place), None) => drop(switches.remove(place)),
            (None, Some(now)) => switches.push(now),
            (None, None) => {}
        }
    }
}

impl Which {
    fn has(&self, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::These(ids) => ids.iter().any(|one| one == id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A website that says this, and nothing else.
    struct Says(Notices);

    impl News for Says {
        fn notices(&self, _: &SignIn) -> Result<Notices, AccountError> {
            Ok(self.0.clone())
        }
        fn mark_read(&self, _: &SignIn, _: &Which) -> Result<(), AccountError> {
            unreachable!()
        }
        fn delete(&self, _: &SignIn, _: &Which) -> Result<(), AccountError> {
            unreachable!()
        }
        fn switch(&self, _: &SignIn, _: &Switch) -> Result<Option<Switch>, AccountError> {
            unreachable!()
        }
    }

    #[derive(Default)]
    struct InMemory(SavedNews);

    impl NewsStore for InMemory {
        fn news(&self) -> Result<SavedNews, StoreError> {
            Ok(self.0.clone())
        }
        fn save_news(&mut self, news: &SavedNews) -> Result<(), StoreError> {
            self.0 = news.clone();
            Ok(())
        }
        fn shows_on_desktop(&self) -> Result<bool, StoreError> {
            Ok(true)
        }
        fn show_on_desktop(&mut self, _: bool) -> Result<(), StoreError> {
            Ok(())
        }
    }

    fn notice(made_at: i64, is_read: bool) -> Notice {
        Notice {
            id: made_at.to_string(),
            series: Some(202),
            title: "New Episode: Northern Lights".to_owned(),
            words: "It is out.".to_owned(),
            episode: None,
            episode_name: None,
            is_read,
            made_at,
        }
    }

    /// The newest first, as the website says it.
    fn list(newest: &[(i64, bool)]) -> Notices {
        let unread = newest.iter().filter(|(_, is_read)| !is_read).count();
        Notices {
            unread: unread.try_into().unwrap(),
            newest: newest.iter().map(|it| notice(it.0, it.1)).collect(),
        }
    }

    fn look(store: &mut InMemory, newest: &[(i64, bool)]) -> Vec<String> {
        let sign_in = SignIn::new("made-up".to_owned());
        let fresh = look_for_news(&Says(list(newest)), store, &sign_in).unwrap();
        assert_eq!(store.0.notices, list(newest));
        fresh.into_iter().map(|notice| notice.id).collect()
    }

    #[test]
    fn each_new_notice_is_told_once_and_the_oldest_first() {
        let mut store = InMemory::default();
        // They were there before this computer asked for the first time.
        assert!(look(&mut store, &[(2, false), (1, false)]).is_empty());

        let all = [(5, false), (4, true), (3, false), (2, false), (1, false)];
        assert_eq!(look(&mut store, &all), ["3", "5"]);
        assert!(look(&mut store, &all).is_empty());
        // After a delete, an older one comes back into the list.
        assert!(look(&mut store, &[(4, true), (0, false)]).is_empty());
        assert_eq!(look(&mut store, &[(6, false)]), ["6"]);
    }

    #[test]
    fn the_first_notice_of_a_new_account_is_told() {
        let mut store = InMemory::default();
        assert!(look(&mut store, &[]).is_empty());

        assert_eq!(look(&mut store, &[(7, false)]), ["7"]);
    }

    #[test]
    fn what_was_read_or_deleted_here_shows_at_once() {
        let mut news = SavedNews {
            notices: list(&[(3, false), (2, true), (1, false)]),
            ..SavedNews::default()
        };
        // More are unread than the list has.
        news.notices.unread = 60;

        news.mark_read(&Which::These(vec!["2".to_owned(), "3".to_owned()]));
        assert_eq!(news.notices.unread, 59);
        news.delete(&Which::These(vec!["1".to_owned()]));
        assert_eq!(news.notices.unread, 58);
        assert_eq!(news.notices.newest, [notice(3, true), notice(2, true)]);
        news.delete(&Which::All);
        assert_eq!(news.notices, Notices::default());
    }

    #[test]
    fn a_switch_changes_comes_and_goes() {
        let switch = |series, is_on| Switch {
            series,
            is_on,
            name: None,
        };
        let mut news = SavedNews {
            switches: Some(vec![switch(1, true), switch(2, true)]),
            ..SavedNews::default()
        };

        news.switched(1, Some(switch(1, false)));
        news.switched(2, None);
        news.switched(3, Some(switch(3, true)));

        assert_eq!(news.switches, Some(vec![switch(1, false), switch(3, true)]));
    }
}
