use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::{Number, Video};

pub(super) struct PretendAccount {
    pub(super) password: String,
    pub(super) is_verified: bool,
    pub(super) titles: BTreeMap<Number, Title>,
}

/// A title in the list of an account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Title {
    pub name: String,
    pub years: Option<String>,
    /// The movie, or the episodes.
    pub watched: BTreeSet<Video>,
    pub places: BTreeMap<Video, Place>,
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
            password: password.to_owned(),
            is_verified: true,
            titles: BTreeMap::new(),
        }
    }

    pub(super) fn receive(&mut self, change: &Value, now: i64) -> Number {
        let kind = match change["mediaType"].as_str().unwrap() {
            "movie" => "movie",
            "tv" => "tv",
            other => panic!("there is no {other}"),
        };
        let number = (kind, number_in(change, "tmdbId"));
        let videos = change["videos"].as_array().unwrap();

        let is_new = !self.titles.contains_key(&number);
        let is_wanted = |video: &Value| {
            video["watched"] == true || video.get("position").is_some_and(Value::is_object)
        };
        if is_new && !videos.iter().any(is_wanted) {
            return number;
        }

        let title = self.titles.entry(number).or_insert_with(|| Title {
            name: change["title"].as_str().unwrap().to_owned(),
            years: change["yearRange"].as_str().map(str::to_owned),
            ..Title::default()
        });
        let before = title.clone();
        for video in videos {
            title.receive(kind, video);
        }
        if is_new || *title != before {
            title.changed_at = now;
        }
        number
    }
}

impl Title {
    fn receive(&mut self, kind: &str, video: &Value) {
        let place = video
            .get("season")
            .map(|_| (number_in(video, "season"), number_in(video, "episode")));
        assert_eq!(place.is_some(), kind == "tv", "{video}");
        let at = video["at"].as_i64().expect("every video has a time");

        match video
            .get("watched")
            .map(|watched| watched.as_bool().unwrap())
        {
            Some(true) => {
                self.watched.insert(place);
            }
            Some(false) => {
                self.watched.remove(&place);
            }
            None => {}
        }
        let Some(position) = video.get("position") else {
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
            assert!((1..=position.length).contains(&position.seconds), "{video}");
            self.places.insert(place, position);
        }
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
        json!({
            "tmdbId": number.1,
            "mediaType": number.0,
            "changedAt": title.changed_at,
            "watched": title.watched.contains(&None),
            "watchedEpisodes": seasons
                .iter()
                .map(|(season, ranges)| json!({ "season": season, "ranges": ranges }))
                .collect::<Vec<_>>(),
            "positions": positions.collect::<Vec<_>>(),
        })
    }
}

fn number_in<T: TryFrom<u64>>(value: &Value, name: &str) -> T {
    let number = value[name]
        .as_u64()
        .and_then(|number| number.try_into().ok());
    number.unwrap_or_else(|| panic!("{name} is wrong in {value}"))
}
