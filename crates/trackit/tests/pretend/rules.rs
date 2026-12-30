//! What TrackIt refuses. It is as in `lib/validations` of its own code.

use serde_json::Value;

const MOST_TITLES: usize = 100;
const MOST_VIDEOS: usize = 2_000;
/// JavaScript knows no larger whole number for sure.
const LARGEST: i64 = (1 << 53) - 1;

pub(super) fn is_email(email: &str) -> bool {
    let parts = email.split_once('@');
    parts.is_some_and(|(name, host)| {
        !name.is_empty() && host.contains('.') && !email.contains(char::is_whitespace)
    })
}

/// What is wrong with the password of a new account.
pub(super) fn problem_with_password(password: &str) -> Option<&'static str> {
    if letters(password) < 8 {
        Some("Password must be at least 8 characters long")
    } else if letters(password) > 128 {
        Some("Password must not exceed 128 characters")
    } else if !password.contains(|c: char| c.is_ascii_alphabetic()) {
        Some("Password must contain at least one letter")
    } else if !password.contains(|c: char| c.is_ascii_digit()) {
        Some("Password must contain at least one number")
    } else {
        None
    }
}

/// The changes, if all of them are right. One that is not refuses all.
pub(super) fn changes_in(body: &Value) -> Option<&Vec<Value>> {
    let changes = body["changes"].as_array()?;
    let videos = |change: &Value| change["videos"].as_array().map_or(0, Vec::len);
    let is_right = changes.len() <= MOST_TITLES
        && changes.iter().all(is_title)
        && changes.iter().map(videos).sum::<usize>() <= MOST_VIDEOS;
    is_right.then_some(changes)
}

fn is_title(title: &Value) -> bool {
    let is_text = |name: &str, most: usize| {
        let text = title.get(name).map(|text| text.as_str());
        text.is_none_or(|text| text.is_some_and(|text| letters(text) <= most))
    };
    let kind = title["mediaType"].as_str();
    let videos = title["videos"].as_array();

    is_whole(&title["tmdbId"], 1)
        && title["title"]
            .as_str()
            .is_some_and(|name| (1..=500).contains(&letters(name.trim())))
        && (title["posterPath"].is_null() || is_text("posterPath", 200))
        && is_text("yearRange", 50)
        && title.get("remove").is_none_or(Value::is_boolean)
        && title
            .get("notify")
            .is_none_or(|it| it.is_boolean() && kind == Some("tv"))
        && videos.is_some_and(|videos| {
            videos.iter().all(is_video)
                && match kind {
                    Some("movie") => videos.len() == 1 && !has_number(&videos[0]),
                    Some("tv") => {
                        (!videos.is_empty() || title.get("notify").is_some())
                            && videos.iter().all(has_numbers)
                    }
                    _ => false,
                }
        })
}

fn is_video(video: &Value) -> bool {
    let is_right = |name: &str, rule: &dyn Fn(&Value) -> bool| video.get(name).is_none_or(rule);
    is_whole(&video["at"], 0)
        && is_right("season", &|season| is_whole(season, 0))
        && is_right("episode", &|episode| is_whole(episode, 0))
        && is_right("watched", &Value::is_boolean)
        && is_right("position", &|place| {
            place.is_null() || (is_whole(&place["seconds"], 0) && is_whole(&place["length"], 1))
        })
}

fn has_number(video: &Value) -> bool {
    video.get("season").is_some() || video.get("episode").is_some()
}

fn has_numbers(video: &Value) -> bool {
    video.get("season").is_some() && video.get("episode").is_some()
}

fn is_whole(number: &Value, least: i64) -> bool {
    number
        .as_i64()
        .is_some_and(|number| (least..=LARGEST).contains(&number))
}

/// As JavaScript counts them.
fn letters(text: &str) -> usize {
    text.encode_utf16().count()
}
