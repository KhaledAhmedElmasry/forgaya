use super::{AccountStore, SavedAccount};
use crate::{ProgressStore, StoreError};

/// Remembers that this account is signed in. If another one was used here before, the
/// viewer has to say first what happens with what was watched here.
pub fn start_sign_in(
    store: &mut dyn AccountStore,
    email: &str,
    is_verified: bool,
) -> Result<SavedAccount, StoreError> {
    let email = email.trim();
    store.change_account(&|before| {
        let mut account = before.unwrap_or_else(|| SavedAccount {
            email: email.to_owned(),
            ..SavedAccount::default()
        });
        let is_same = is_same_address(&account.email, email);
        account.joining = (!is_same).then(|| email.to_owned());
        account.is_signed_in = true;
        account.has_ended = false;
        account.is_verified = is_verified;
        account.visit += 1;
        account
    })
}

/// A new account was made with this address. If one with the same address was used here, it
/// was deleted, and what it said is not about the new one. Otherwise its titles would look
/// like they were removed from the new one.
pub fn forget_deleted_account(store: &mut dyn AccountStore, email: &str) -> Result<(), StoreError> {
    match store.account()? {
        Some(before) if is_same_address(&before.email, email.trim()) => store.forget_titles(),
        _ => Ok(()),
    }
}

fn is_same_address(one: &str, other: &str) -> bool {
    one.eq_ignore_ascii_case(other)
}

/// The viewer says whether the other account gets what was watched here so far. What that
/// account knows comes here either way.
pub fn answer_joining<S: AccountStore + ProgressStore>(
    store: &mut S,
    add: bool,
) -> Result<SavedAccount, StoreError> {
    let progress = store.progress()?;
    let times = progress.videos.values().map(|watch| watch.changed_at);
    let newest = times.max().unwrap_or(0);

    store.change_account(&|before| {
        let mut account = before.unwrap_or_default();
        if let Some(email) = account.joining.take() {
            account.email = email;
            account.synced_at = None;
            account.starts_at = if add { 0 } else { newest };
            account.visit += 1;
        }
        account
    })
}

/// Remembers that nobody is signed in any more. What was watched stays, and so does what
/// the account said, for when the same one comes back. `has_ended` says that the website
/// ended it, in this `visit`.
pub fn end_sign_in(
    store: &mut dyn AccountStore,
    visit: i64,
    has_ended: bool,
) -> Result<SavedAccount, StoreError> {
    store.change_account(&|before| {
        let mut account = before.unwrap_or_default();
        if account.visit == visit {
            account.joining = None;
            account.is_signed_in = false;
            account.has_ended = has_ended;
            account.visit += 1;
        }
        account
    })
}
