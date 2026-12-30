//! An account on a website, and keeping what was watched the same in it and here.

mod correcting;
mod here;
mod news;
mod ports;
mod sending;
mod signing;
mod sync;

pub use news::{News, NewsStore, Notice, Notices, SavedNews, Switch, Which, look_for_news};
pub use ports::{
    Account, AccountError, AccountStore, Answer, Everything, JoinedChanges, Permission,
    SavedAccount, Saving, SignIn, SignedIn, TitleNumber, TitleToSend, WatchChange,
};
pub use signing::{answer_joining, end_sign_in, start_sign_in, tell_apart};
pub use sync::{SyncEnd, SyncError, SyncStore, sync};
