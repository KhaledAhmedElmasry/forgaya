use std::collections::{BTreeMap, HashMap, HashSet};

use forgaya_core::{AccountTitle, Moment};
use thiserror::Error;

use super::here::{Before, Here, Joined};
use super::sending::Sending;
use super::{
    Account, AccountError, AccountStore, Answer, Saving, SignIn, Switch, TitleNumber, TitleToSend,
};
use crate::{LibraryStore, MatchStore, ProgressStore, StoreError, saved_library};

/// How often joining begins again because the viewer watched something meanwhile. It takes
/// far less time than there is between two saved minutes.
const TRIES: usize = 20;

/// All that syncing reads and saves here.
pub trait SyncStore: AccountStore + LibraryStore + MatchStore + ProgressStore {}

impl<T: AccountStore + LibraryStore + MatchStore + ProgressStore> SyncStore for T {}

#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Account(#[from] AccountError),
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The viewer signed out while it was going on.
    #[error("the viewer signed out")]
    SignedOut,
}

/// How a sync ended.
#[derive(Debug)]
pub struct SyncEnd {
    /// Whether what was watched here is different now, also if something failed later.
    pub has_changed_here: bool,
    /// The switches of all series in the account. It is `None` if the website has none, or
    /// did not say it.
    pub switches: Option<Vec<Switch>>,
    pub result: Result<(), SyncError>,
}

/// Makes what was watched the same here and in the account.
///
/// It can be stopped at any moment, and the next one goes on from there. `visit` is the one
/// that `sign_in` belongs to. `renewed` gets a new sign-in when the website gives one, and
/// `now` says the seconds since 1970.
pub fn sync(
    account: &dyn Account,
    store: &mut dyn SyncStore,
    sign_in: SignIn,
    visit: i64,
    renewed: &mut dyn FnMut(&SignIn),
    now: &dyn Fn() -> i64,
) -> SyncEnd {
    let mut syncing = Syncing {
        account,
        store,
        sign_in,
        visit,
        renewed,
        now,
        has_changed_here: false,
        switches: None,
    };
    let result = syncing.run();
    SyncEnd {
        has_changed_here: syncing.has_changed_here,
        switches: syncing
            .switches
            .map(|switches| switches.into_values().collect()),
        result,
    }
}

fn by_series(switches: &[Switch]) -> BTreeMap<u32, Switch> {
    let pairs = switches
        .iter()
        .map(|switch| (switch.series, switch.clone()));
    pairs.collect()
}

struct Syncing<'a> {
    account: &'a dyn Account,
    store: &'a mut dyn SyncStore,
    sign_in: SignIn,
    visit: i64,
    renewed: &'a mut dyn FnMut(&SignIn),
    now: &'a dyn Fn() -> i64,
    has_changed_here: bool,
    switches: Option<BTreeMap<u32, Switch>>,
}

impl Syncing<'_> {
    fn run(&mut self) -> Result<(), SyncError> {
        let answer = self.account.everything(&self.sign_in)?;
        let switches = by_series(&answer.switches);
        let everything = self.value_of(answer);
        self.switches = everything.can_notify.then_some(switches);

        let mut sending =
            Sending::of(self.join(None, &everything.titles, everything.can_remove)?);
        loop {
            let batch = sending.next();
            if batch.is_empty() {
                break;
            }
            let answer = self.account.send(&self.sign_in, &batch)?;
            // A series that was added just now has a switch too.
            if let Some(switches) = &mut self.switches {
                switches.extend(by_series(&answer.switches));
            }
            let said = self.value_of(answer);
            let sent = batch.iter().map(|title| title.number).collect();
            sending.again(self.join(Some(&sent), &said, everything.can_remove)?);
        }

        let (visit, now) = (self.visit, (self.now)());
        self.store.change_account(&|account| {
            let mut account = account.unwrap_or_default();
            if account.visit == visit {
                account.is_verified = everything.is_verified;
                account.synced_at = Some(now);
            }
            account
        })?;
        Ok(())
    }

    fn value_of<T>(&mut self, answer: Answer<T>) -> T {
        if let Some(sign_in) = answer.renewed {
            (self.renewed)(&sign_in);
            self.sign_in = sign_in;
        }
        answer.value
    }

    /// Joins both sides and saves that here. The answer is what has to be sent. `sent` are
    /// the titles that the account answers for, or `None` when it said everything.
    fn join(
        &mut self,
        sent: Option<&HashSet<TitleNumber>>,
        said: &HashMap<TitleNumber, AccountTitle>,
        can_remove: bool,
    ) -> Result<Vec<TitleToSend>, SyncError> {
        for _ in 0..TRIES {
            let starts_at = self.store.account()?.map_or(0, |account| account.starts_at);
            let here = Here::new(
                saved_library(self.store)?.unwrap_or_default(),
                &self.store.catalog()?.knowledge(),
                self.store.progress()?,
            );
            let newest = here.newest();
            let Joined {
                mut changes,
                to_send,
            } = here.join(
                &|number| sent.is_none_or(|sent| sent.contains(&number)),
                said,
                &Before {
                    remembered: self.store.remembered()?,
                    corrected: self.store.corrected()?,
                    can_remove,
                },
                Moment {
                    now: (self.now)().max(newest),
                    newest,
                    starts_at,
                    is_answer: sent.is_some(),
                },
            );
            changes.visit = self.visit;

            match self.store.save_joined(&changes)? {
                Saving::Done => {
                    self.has_changed_here |= !changes.watches.is_empty();
                    return Ok(to_send);
                }
                Saving::ChangedMeanwhile => {}
                Saving::SignedOut => return Err(SyncError::SignedOut),
            }
        }
        Err(StoreError("what was watched changes all the time".into()).into())
    }
}
