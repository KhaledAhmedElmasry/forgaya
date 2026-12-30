use std::collections::HashMap;
use std::fmt;

use forgaya_core::{AccountTitle, RememberedTitle, TitleKind, VideoKey, VideoToSend, Watch};
use thiserror::Error;

use super::news::Switch;
use crate::StoreError;

/// The number of a title in the catalog.
pub type TitleNumber = (TitleKind, u32);

/// What an account gives after the password, so that Forgaya never keeps that.
#[derive(Clone, PartialEq, Eq)]
pub struct SignIn(String);

impl SignIn {
    #[must_use]
    pub fn new(words: String) -> Self {
        Self(words)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// It opens the account, so it must never end up in a log.
impl fmt::Debug for SignIn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SignIn(hidden)")
    }
}

/// What the browser of the viewer brought back from the website. It works once, and soon
/// not any more.
#[derive(Clone, PartialEq, Eq)]
pub struct Permission {
    pub code: String,
    /// Shows that the one who asks is the one who sent the viewer there.
    pub verifier: String,
    /// The address that the website sent the browser back to.
    pub sent_to: String,
}

/// It opens the account for a moment, so it stays out of every log too.
impl fmt::Debug for Permission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Permission(hidden)")
    }
}

/// An account that the viewer signed in to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub sign_in: SignIn,
    pub email: String,
    /// What the website calls the account.
    pub number: Option<String>,
    /// Whether the viewer confirmed their email.
    pub is_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AccountError {
    #[error("the email or the password is wrong")]
    WrongPassword,
    /// The code of the browser is too old, or was used already.
    #[error("the way through the browser took too long")]
    TooLate,
    /// It holds the words of the website, such as about a password that is too short.
    #[error("the account was refused: {0}")]
    Refused(String),
    #[error("it was tried too often")]
    TooManyTries,
    /// The website ended the sign-in.
    #[error("the sign-in has ended")]
    Ended,
    /// There is no internet, or the website or its database is down.
    #[error("the account can not be reached")]
    Unreachable,
    /// The website does not have the calls that Forgaya needs.
    #[error("the website is not ready for syncing")]
    NotReady,
    /// Something went wrong after it was asked, and it may have done it all the same.
    #[error("nobody knows whether the website did it")]
    MaybeDone,
    #[error("the website gave a strange answer: {0}")]
    Strange(String),
}

/// An answer of the website, which may bring a new sign-in in place of an old one.
#[derive(Debug)]
pub struct Answer<T> {
    pub value: T,
    /// The switches of the series that the answer is about. An older TrackIt has none.
    pub switches: Vec<Switch>,
    pub renewed: Option<SignIn>,
}

/// All that Forgaya has to know about an account.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Everything {
    /// Whether the viewer confirmed their email.
    pub is_verified: bool,
    pub titles: HashMap<TitleNumber, AccountTitle>,
    /// Whether the website can remove a title that Forgaya added by mistake. An older
    /// TrackIt can not.
    pub can_remove: bool,
    /// Whether the website tells of new episodes, with a switch for each series. An older
    /// TrackIt does not say it.
    pub can_notify: bool,
}

/// What was watched of a title, and what the website shows about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleToSend {
    pub number: TitleNumber,
    pub title: String,
    pub poster: Option<String>,
    /// Such as `2015 - 2019`.
    pub years: Option<String>,
    pub videos: Vec<VideoToSend>,
    /// Takes the title out of the account after that, unless something is left in it.
    pub remove: bool,
}

/// A website that keeps what the viewer watched, such as TrackIt.
pub trait Account: Send + Sync {
    /// Signs in with what the browser brought.
    fn sign_in(&self, permission: &Permission) -> Result<SignedIn, AccountError>;

    /// Makes new recovery codes, and the old ones stop working. The password is for that,
    /// because the codes open the account.
    fn new_codes(&self, sign_in: &SignIn, password: &str) -> Result<Vec<String>, AccountError>;

    fn sign_out(&self, sign_in: &SignIn) -> Result<(), AccountError>;

    fn everything(&self, sign_in: &SignIn) -> Result<Answer<Everything>, AccountError>;

    /// Sends at most 100 titles with 2,000 videos in all. The answer has those that are in
    /// the account now. Doing it twice is the same as once.
    fn send(
        &self,
        sign_in: &SignIn,
        titles: &[TitleToSend],
    ) -> Result<Answer<HashMap<TitleNumber, AccountTitle>>, AccountError>;
}

/// The account that this computer syncs with, or did last.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedAccount {
    /// What is remembered about titles is what this account said.
    pub email: String,
    /// What the website calls it. An address can get a new account after the old one was
    /// deleted. Older versions of Forgaya did not save it.
    pub number: Option<String>,
    /// Another account is signed in, and the viewer has not said yet whether it gets what
    /// was watched here.
    pub joining: Option<String>,
    pub is_signed_in: bool,
    /// The website ended the sign-in, and not the viewer.
    pub has_ended: bool,
    pub is_verified: bool,
    /// The last sync that worked, in seconds since 1970.
    pub synced_at: Option<i64>,
    /// What was watched here until then is not for this account.
    pub starts_at: i64,
    /// Goes up with every sign-in and sign-out, so a sync that is late can not mix them.
    pub visit: i64,
}

/// A change of one video under one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchChange {
    pub video: VideoKey,
    pub before: Watch,
    pub after: Watch,
}

/// What joining both sides gave, to be saved as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JoinedChanges {
    /// The visit that it is for.
    pub visit: i64,
    pub watches: Vec<WatchChange>,
    pub remembered: Vec<(TitleNumber, RememberedTitle)>,
    /// The corrections that the account knows of now, so they are forgotten.
    pub corrected: Vec<TitleNumber>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saving {
    Done,
    /// The viewer watched or marked one of the videos meanwhile, so nothing was saved.
    ChangedMeanwhile,
    /// The viewer signed out meanwhile, so nothing was saved.
    SignedOut,
}

/// Remembers who is signed in, and what the account said last.
pub trait AccountStore {
    /// It is `None` until someone signs in for the first time.
    fn account(&self) -> Result<Option<SavedAccount>, StoreError>;

    /// Changes it, with nothing else in between, and gives it as it is then. When the
    /// `email` becomes another one, all that is remembered about titles is forgotten.
    fn change_account(
        &mut self,
        change: &dyn Fn(Option<SavedAccount>) -> SavedAccount,
    ) -> Result<SavedAccount, StoreError>;

    /// What the account said last, title by title.
    fn remembered(&self) -> Result<HashMap<TitleNumber, RememberedTitle>, StoreError>;

    /// The titles that something here is not, as the viewer said, with the name that it has
    /// here. They are in it until the account knows. A title that the account never heard of
    /// is not.
    fn corrected(&self) -> Result<HashMap<TitleNumber, String>, StoreError>;

    /// Forgets what the account said about all titles.
    fn forget_titles(&mut self) -> Result<(), StoreError>;

    /// Saves all of it or nothing.
    fn save_joined(&mut self, changes: &JoinedChanges) -> Result<Saving, StoreError>;
}
