//! An account on a website, and keeping what was watched the same in it and here.

mod correcting;
mod here;
mod ports;
mod sending;
mod signing;
mod sync;

pub use ports::{
    Account, AccountError, AccountStore, Answer, Everything, JoinedChanges, NewAccount,
    SavedAccount, Saving, SignIn, TitleNumber, TitleToSend, WatchChange,
};
pub use signing::{answer_joining, end_sign_in, forget_deleted_account, start_sign_in};
pub use sync::{SyncEnd, SyncError, SyncStore, sync};
