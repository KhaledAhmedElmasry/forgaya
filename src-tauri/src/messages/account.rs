use forgaya_actions::SavedAccount;
use serde::{Deserialize, Serialize};

use super::Problem;

/// How far syncing is. Times are in seconds since 1970, of the last one that worked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SyncMessage {
    Running,
    Done { at: i64 },
    Failed { problem: Problem, at: Option<i64> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AccountMessage {
    /// `has_ended` says that TrackIt ended the sign-in, and not the viewer.
    SignedOut { has_ended: bool },
    /// Another account was used on this computer. Nothing is synced until the viewer has
    /// said what happens with what was watched here.
    Joining { email: String, before: String },
    SignedIn {
        email: String,
        is_verified: bool,
        sync: SyncMessage,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AccountEventMessage {
    Account {
        account: AccountMessage,
    },
    /// Something was watched elsewhere, so the library is to be asked for again.
    LibraryChanged,
    /// The viewer closes the window while recovery codes are not saved yet.
    AskBeforeClosing,
}

/// A page of TrackIt to open in the viewer's own browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrackItPageMessage {
    Home,
    ForgotPassword,
}

impl AccountMessage {
    pub fn new(saved: Option<SavedAccount>, sync: SyncMessage) -> Self {
        let saved = saved.unwrap_or_default();
        if !saved.is_signed_in {
            return Self::SignedOut {
                has_ended: saved.has_ended,
            };
        }
        match saved.joining {
            Some(email) => Self::Joining {
                email,
                before: saved.email,
            },
            None => Self::SignedIn {
                email: saved.email,
                is_verified: saved.is_verified,
                sync,
            },
        }
    }
}
