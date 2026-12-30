use forgaya_actions::{Notice, SavedAccount, SavedNews, Switch, Which};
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
    /// Something changed in the list of new episodes, or in its switches.
    News {
        news: NewsMessage,
    },
    /// The viewer pressed a notice on the desktop.
    OpenNotices,
    /// The window was closed to near the clock, and shows again.
    OpenedAgain,
}

/// New episodes that TrackIt tells of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsMessage {
    /// Whether there is an account, and its website can do this.
    can_notify: bool,
    unread: u32,
    /// The newest first.
    notices: Vec<NoticeMessage>,
    switches: Vec<SwitchMessage>,
    /// Whether new ones come on the desktop too.
    is_on_desktop: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct NoticeMessage {
    id: String,
    /// The number of the series in TMDB, if it is about one.
    series: Option<u32>,
    title: String,
    words: String,
    season: Option<u16>,
    episode: Option<u16>,
    episode_name: Option<String>,
    is_read: bool,
    /// Milliseconds since 1970.
    made_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SwitchMessage {
    series: u32,
    is_on: bool,
    /// An older TrackIt does not say it.
    name: Option<String>,
}

/// The notices that are meant, or `all` of them.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WhichMessage {
    All,
    These(Vec<String>),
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

impl NewsMessage {
    pub fn new(news: SavedNews, is_on_desktop: bool) -> Self {
        Self {
            can_notify: news.switches.is_some(),
            unread: news.notices.unread,
            notices: news.notices.newest.into_iter().map(Into::into).collect(),
            switches: news
                .switches
                .into_iter()
                .flatten()
                .map(Into::into)
                .collect(),
            is_on_desktop,
        }
    }
}

impl From<Notice> for NoticeMessage {
    fn from(notice: Notice) -> Self {
        Self {
            id: notice.id,
            series: notice.series,
            title: notice.title,
            words: notice.words,
            season: notice.episode.map(|place| place.season),
            episode: notice.episode.map(|place| place.episode),
            episode_name: notice.episode_name,
            is_read: notice.is_read,
            made_at: notice.made_at,
        }
    }
}

impl From<Switch> for SwitchMessage {
    fn from(switch: Switch) -> Self {
        Self {
            series: switch.series,
            is_on: switch.is_on,
            name: switch.name,
        }
    }
}

impl From<WhichMessage> for Which {
    fn from(which: WhichMessage) -> Self {
        match which {
            WhichMessage::All => Self::All,
            WhichMessage::These(ids) => Self::These(ids),
        }
    }
}
