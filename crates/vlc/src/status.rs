use std::time::Duration;

use forgaya_actions::{PlaybackStatus, PlayerError};
use forgaya_core::PlaybackPosition;
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Deserialize)]
struct Answer {
    state: State,
    time: i64,
    length: i64,
    #[serde(rename = "currentplid")]
    number: Option<i64>,
    #[serde(default)]
    information: Value,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum State {
    Playing,
    Paused,
    Stopped,
}

/// What VLC said about the video that it plays.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Heard {
    pub(crate) status: PlaybackStatus,
    /// The number that VLC gave to the video.
    pub(crate) number: Option<i64>,
    pub(crate) file_name: Option<String>,
}

/// Reads the answer of VLC's `/requests/status.json`. It is `None` when VLC plays
/// nothing.
pub(crate) fn parse(answer: &str) -> Result<Option<Heard>, PlayerError> {
    let answer: Answer = serde_json::from_str(answer)
        .map_err(|error| PlayerError::UnexpectedAnswer(error.to_string()))?;

    // VLC says zero when a video is stopped, which is not where the viewer was.
    if answer.state == State::Stopped {
        return Ok(None);
    }

    // It holds one list named `meta`, and one more for each picture and sound track.
    let about = answer.information.pointer("/category");
    let is_open = about
        .and_then(Value::as_object)
        .is_some_and(|about: &Map<_, _>| about.keys().any(|name| name != "meta"));
    let file_name = about.and_then(|about| about.pointer("/meta/filename")?.as_str());

    let status = match PlaybackPosition::new(seconds(answer.time), seconds(answer.length)) {
        Some(position) => PlaybackStatus::At(position),
        None if is_open => PlaybackStatus::NoLength,
        None => PlaybackStatus::Loading,
    };
    Ok(Some(Heard {
        status,
        number: answer.number,
        file_name: file_name.map(str::to_owned),
    }))
}

/// VLC uses negative numbers for "not known yet".
fn seconds(value: i64) -> Duration {
    Duration::from_secs(u64::try_from(value).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shortened from a real answer of VLC 3.0.20.
    fn answer(state: &str, time: &str, length: &str, tracks: &str) -> String {
        format!(
            r#"{{"state":"{state}","rate":1,"position":0.27,"version":"3.0.20 Vetinari",
            "time":{time},"length":{length},"apiversion":3,"volume":256,"currentplid":3,
            "information":{{"title":0,"category":{{{tracks}"meta":{{"filename":"film.mp4"}}}}}}}}"#
        )
    }

    const VIDEO: &str = r#""Stream 0":{"Type":"Video"},"#;

    fn status(answer: &str) -> Option<PlaybackStatus> {
        parse(answer).unwrap().map(|heard| heard.status)
    }

    fn at(elapsed: u64, length: u64) -> PlaybackStatus {
        PlaybackStatus::At(
            PlaybackPosition::new(Duration::from_secs(elapsed), Duration::from_secs(length))
                .unwrap(),
        )
    }

    #[test]
    fn it_reads_the_position_while_playing_and_while_paused() {
        for (state, time) in [("playing", 32), ("paused", 33)] {
            assert_eq!(
                parse(&answer(state, &time.to_string(), "120", VIDEO)).unwrap(),
                Some(Heard {
                    status: at(time, 120),
                    number: Some(3),
                    file_name: Some("film.mp4".to_owned()),
                })
            );
        }
    }

    #[test]
    fn a_video_that_is_open_and_has_no_length_is_told_from_one_that_is_loading() {
        for length in ["0", "-1"] {
            assert_eq!(
                status(&answer("playing", "0", length, "")),
                Some(PlaybackStatus::Loading)
            );
            assert_eq!(
                status(&answer("playing", "0", length, VIDEO)),
                Some(PlaybackStatus::NoLength)
            );
        }
    }

    #[test]
    fn a_stopped_video_does_not_move_the_position_to_zero() {
        assert_eq!(parse(&answer("stopped", "0", "120", VIDEO)).unwrap(), None);
    }

    #[test]
    fn an_answer_that_says_little_about_the_video_is_fine() {
        for information in [r#","information":{"category":[]}"#, ""] {
            let answer = format!(r#"{{"state":"playing","time":5,"length":120{information}}}"#);

            assert_eq!(
                parse(&answer).unwrap(),
                Some(Heard {
                    status: at(5, 120),
                    number: None,
                    file_name: None,
                })
            );
        }
    }

    #[test]
    fn an_answer_that_is_not_a_vlc_status_is_an_error() {
        for nonsense in ["<html>hello</html>", "{}", ""] {
            assert!(matches!(
                parse(nonsense),
                Err(PlayerError::UnexpectedAnswer(_))
            ));
        }
    }
}
