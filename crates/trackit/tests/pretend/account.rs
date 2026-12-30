use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::{Number, Video};

pub(super) struct PretendAccount {
    /// A new one with the same address has another.
    pub(super) number: String,
    pub(super) password: String,
    pub(super) is_verified: bool,
    /// They open the account when the password is forgotten.
    pub(super) codes: Vec<String>,
    pub(super) wrong_passwords: usize,
    pub(super) titles: BTreeMap<Number, Title>,
    /// The oldest first.
    pub(super) notices: Vec<PretendNotice>,
}

pub(super) struct PretendNotice {
    pub(super) id: String,
    pub(super) series: u32,
    pub(super) episode: (u16, u16),
    pub(super) is_read: bool,
    /// Such as `2026-12-30T08:00:12.000Z`.
    pub(super) made_at: String,
}

/// A title in the list of an account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Title {
    pub name: String,
    pub years: String,
    /// The movie, or the episodes.
    pub watched: BTreeSet<Video>,
    pub places: BTreeMap<Video, Place>,
    /// The website tells of new episodes of this series.
    pub notify: bool,
    /// Only the website can set it.
    pub rating: Option<u8>,
    pub added_at: i64,
    pub changed_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub seconds: u64,
    pub length: u64,
    pub at: i64,
}

impl PretendAccount {
    pub(super) fn new(password: &str) -> Self {
        Self {
            number: "account".to_owned(),
            password: password.to_owned(),
            is_verified: true,
            codes: Vec::new(),
            wrong_passwords: 0,
            titles: BTreeMap::new(),
            notices: Vec::new(),
        }
    }

    /// Saves a change that was found right. The title is `None` when it is not in the
    /// account after that.
    pub(super) fn receive(&mut self, change: &Value, now: i64, can_remove: bool) -> Option<Number> {
        let kind = if change["mediaType"] == "movie" {
            "movie"
        } else {
            "tv"
        };
        let text = |name: &str| change[name].as_str().unwrap_or_default().trim().to_owned();
        let number = (kind, number_in(change, "tmdbId"));
        let before = self.titles.get(&number);

        let mut title = before.cloned().unwrap_or_else(|| Title {
            name: text("title"),
            years: text("yearRange"),
            added_at: now,
            notify: kind == "tv",
            ..Title::default()
        });
        if let Some(notify) = change["notify"].as_bool() {
            title.notify = notify;
        }
        for video in change["videos"].as_array().unwrap() {
            title.receive(video);
        }
        let is_empty = title.watched.is_empty() && title.places.is_empty();
        if before.is_none() && is_empty {
            return None;
        }
        if can_remove && change["remove"] == true && is_empty && title.rating.is_none() {
            self.titles.remove(&number);
            return None;
        }
        if before != Some(&title) {
            title.changed_at = now;
        }
        self.titles.insert(number, title);
        Some(number)
    }
}

impl Title {
    fn receive(&mut self, video: &Value) {
        let place = video
            .get("season")
            .map(|_| (number_in(video, "season"), number_in(video, "episode")));
        let at = video["at"].as_i64().unwrap();
        let is_new_mark = match video.get("watched") {
            Some(Value::Bool(true)) => self.watched.insert(place),
            Some(_) => {
                self.watched.remove(&place);
                false
            }
            None => false,
        };

        let Some(position) = video.get("position") else {
            if is_new_mark {
                self.places.remove(&place);
            }
            return;
        };
        if self.places.get(&place).is_some_and(|known| known.at > at) {
            return;
        }
        if position.is_null() {
            self.places.remove(&place);
        } else {
            let position = Place {
                seconds: number_in(position, "seconds"),
                length: number_in(position, "length"),
                at,
            };
            self.places.insert(place, position);
        }
    }

    /// A tick on the website takes the place away too.
    pub(super) fn after_ticking(mut self, before: &Self) -> Self {
        let watched = &self.watched;
        self.places
            .retain(|video, _| before.watched.contains(video) || !watched.contains(video));
        self
    }

    pub(super) fn item((number, title): (&Number, &Self)) -> Value {
        let mut seasons: BTreeMap<u16, Vec<(u16, u16)>> = BTreeMap::new();
        for (season, episode) in title.watched.iter().flatten() {
            let ranges = seasons.entry(*season).or_default();
            match ranges.last_mut() {
                Some((_, last)) if *last + 1 == *episode => *last = *episode,
                _ => ranges.push((*episode, *episode)),
            }
        }
        let positions = title.places.iter().map(|(video, place)| {
            let mut position =
                json!({ "seconds": place.seconds, "length": place.length, "at": place.at });
            if let Some((season, episode)) = video {
                position["season"] = json!(season);
                position["episode"] = json!(episode);
            }
            position
        });
        let mut item = json!({
            "tmdbId": number.1,
            "mediaType": number.0,
            "addedAt": title.added_at,
            "changedAt": title.changed_at,
            "watched": title.watched.contains(&None),
            "watchedEpisodes": seasons
                .iter()
                .map(|(season, ranges)| json!({ "season": season, "ranges": ranges }))
                .collect::<Vec<_>>(),
            "positions": positions.collect::<Vec<_>>(),
        });
        if number.0 == "tv" {
            item["notify"] = title.notify.into();
            item["title"] = title.name.clone().into();
        }
        item
    }
}

fn number_in<T: TryFrom<u64>>(value: &Value, name: &str) -> T {
    let number = value[name]
        .as_u64()
        .and_then(|number| number.try_into().ok());
    number.unwrap_or_else(|| panic!("{name} is wrong in {value}"))
}
