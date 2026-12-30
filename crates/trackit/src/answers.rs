//! What TrackIt answers, as it writes it.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use forgaya_actions::{Everything, Notice, Notices, Switch, TitleNumber};
use forgaya_core::{
    AccountPlace, AccountTitle, AccountVideo, EpisodePlace, PlaybackPosition, TitleKind,
};
use serde::Deserialize;
use serde_json::Value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// More than any series has. An answer with more is broken, and could fill the memory.
const MOST_EPISODES: usize = 20_000;

/// Every good answer has its content in `data`.
#[derive(Deserialize)]
pub(crate) struct Good<T> {
    pub(crate) data: T,
}

#[derive(Deserialize)]
pub(crate) struct Bad {
    pub(crate) error: BadError,
}

#[derive(Deserialize)]
pub(crate) struct BadError {
    pub(crate) code: String,
    #[serde(default)]
    pub(crate) message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CodesAnswer {
    pub(crate) recovery_codes: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct SessionAnswer {
    pub(crate) user: SessionUser,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionUser {
    pub(crate) id: Option<String>,
    pub(crate) email: String,
    pub(crate) is_verified: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EverythingAnswer {
    user: UserAnswer,
    /// An older TrackIt does not say it.
    #[serde(default)]
    can_remove: bool,
    #[serde(default)]
    can_notify: bool,
    #[serde(flatten)]
    titles: ItemsAnswer,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserAnswer {
    is_verified: bool,
}

#[derive(Deserialize)]
pub(crate) struct ItemsAnswer {
    items: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItemAnswer {
    tmdb_id: u32,
    media_type: String,
    /// An older TrackIt does not say it.
    added_at: Option<i64>,
    changed_at: i64,
    #[serde(default)]
    watched: bool,
    #[serde(default)]
    watched_episodes: Vec<SeasonAnswer>,
    #[serde(default)]
    positions: Vec<PositionAnswer>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SwitchAnswer {
    tmdb_id: u32,
    media_type: String,
    notify: bool,
    title: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NoticesAnswer {
    #[serde(default)]
    unread_count: u32,
    notifications: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoticeAnswer {
    #[serde(rename = "_id")]
    id: String,
    title: String,
    #[serde(default)]
    message: String,
    tmdb_id: Option<u32>,
    season_number: Option<u16>,
    episode_number: Option<u16>,
    episode_name: Option<String>,
    #[serde(default)]
    read: bool,
    created_at: String,
}

impl From<NoticesAnswer> for Notices {
    /// One that can not be read is left out, so the others still show.
    fn from(answer: NoticesAnswer) -> Self {
        let newest = answer.notifications.into_iter().filter_map(|notice| {
            let notice: NoticeAnswer = serde_json::from_value(notice).ok()?;
            let made_at = OffsetDateTime::parse(&notice.created_at, &Rfc3339).ok()?;
            let place = notice.season_number.zip(notice.episode_number);
            Some(Notice {
                id: notice.id,
                series: notice.tmdb_id,
                title: notice.title,
                words: notice.message,
                episode: place.map(|(season, episode)| EpisodePlace { season, episode }),
                episode_name: notice.episode_name.filter(|name| !name.trim().is_empty()),
                is_read: notice.read,
                made_at: (made_at.unix_timestamp_nanos() / 1_000_000)
                    .try_into()
                    .ok()?,
            })
        });
        Self {
            unread: answer.unread_count,
            newest: newest.collect(),
        }
    }
}

#[derive(Deserialize)]
struct SeasonAnswer {
    season: u16,
    /// The first and the last episode of each row of watched ones.
    ranges: Vec<(u16, u16)>,
}

#[derive(Deserialize)]
struct PositionAnswer {
    season: Option<u16>,
    episode: Option<u16>,
    seconds: u64,
    length: u64,
    at: i64,
}

impl From<EverythingAnswer> for Everything {
    fn from(answer: EverythingAnswer) -> Self {
        Self {
            is_verified: answer.user.is_verified,
            titles: answer.titles.into_titles(),
            can_remove: answer.can_remove,
            can_notify: answer.can_notify,
        }
    }
}

impl EverythingAnswer {
    pub(crate) fn switches(&self) -> Vec<Switch> {
        self.titles.switches()
    }
}

impl ItemsAnswer {
    /// An older TrackIt says nothing about them.
    pub(crate) fn switches(&self) -> Vec<Switch> {
        self.items
            .iter()
            .filter_map(|item| {
                let item = SwitchAnswer::deserialize(item).ok()?;
                (item.media_type == "tv").then_some(Switch {
                    series: item.tmdb_id,
                    is_on: item.notify,
                    name: item.title.filter(|name| !name.trim().is_empty()),
                })
            })
            .collect()
    }

    /// Something that is neither a movie nor a series is not for Forgaya. A title that can
    /// not be read is left out too, so it does not keep the others from syncing.
    pub(crate) fn into_titles(self) -> HashMap<TitleNumber, AccountTitle> {
        self.items
            .into_iter()
            .filter_map(|item| {
                serde_json::from_value::<ItemAnswer>(item)
                    .ok()?
                    .into_title()
            })
            .collect()
    }
}

impl ItemAnswer {
    fn watched_count(&self) -> usize {
        self.watched_episodes
            .iter()
            .flat_map(|season| &season.ranges)
            .map(|(first, last)| usize::from(last.saturating_sub(*first)) + 1)
            .fold(0, usize::saturating_add)
    }

    fn into_title(self) -> Option<(TitleNumber, AccountTitle)> {
        let kind = match self.media_type.as_str() {
            "movie" => TitleKind::Movie,
            "tv" => TitleKind::Series,
            _ => return None,
        };
        let is_movie = kind == TitleKind::Movie;
        if self.watched_count() > MOST_EPISODES {
            return None;
        }

        let mut videos: BTreeMap<Option<EpisodePlace>, AccountVideo> = BTreeMap::new();
        if is_movie && self.watched {
            videos.entry(None).or_default().watched = true;
        }
        for SeasonAnswer { season, ranges } in self.watched_episodes {
            for episode in ranges.into_iter().flat_map(|(first, last)| first..=last) {
                let place = EpisodePlace { season, episode };
                videos.entry(Some(place)).or_default().watched = true;
            }
        }
        for position in self.positions {
            let video = position.video();
            if video.is_none() == is_movie
                && let Some(place) = position.place()
            {
                videos.entry(video).or_default().place = Some(place);
            }
        }
        videos.retain(|video, _| video.is_none() == is_movie);

        let title = AccountTitle {
            videos,
            added_at: self.added_at,
            changed_at: self.changed_at,
        };
        Some(((kind, self.tmdb_id), title))
    }
}

impl PositionAnswer {
    fn video(&self) -> Option<EpisodePlace> {
        let (season, episode) = self.season.zip(self.episode)?;
        Some(EpisodePlace { season, episode })
    }

    fn place(&self) -> Option<AccountPlace> {
        let position = PlaybackPosition::new(
            Duration::from_secs(self.seconds),
            Duration::from_secs(self.length),
        )?;
        Some(AccountPlace {
            position,
            at: self.at,
        })
    }
}
