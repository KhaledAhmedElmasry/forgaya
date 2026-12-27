use std::time::Duration;

use forgaya_actions::{PlaybackStatus, PlayerError};
use forgaya_core::PlaybackPosition;
use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    state: State,
    time: i64,
    length: i64,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum State {
    Playing,
    Paused,
    Stopped,
}

/// Reads the answer of VLC's `/requests/status.json`.
pub(crate) fn parse(answer: &str) -> Result<PlaybackStatus, PlayerError> {
    let answer: Answer = serde_json::from_str(answer)
        .map_err(|error| PlayerError::UnexpectedAnswer(error.to_string()))?;

    // VLC says zero when a video is stopped, which is not where the viewer was.
    if answer.state == State::Stopped {
        return Ok(PlaybackStatus::Loading);
    }

    Ok(
        PlaybackPosition::new(seconds(answer.time), seconds(answer.length))
            .map_or(PlaybackStatus::Loading, PlaybackStatus::At),
    )
}

/// VLC uses negative numbers for "not known yet".
fn seconds(value: i64) -> Duration {
    Duration::from_secs(u64::try_from(value).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Shortened from a real answer of VLC 3.0.20.
    fn answer(state: &str, time: &str, length: &str) -> String {
        format!(
            r#"{{"state":"{state}","rate":1,"position":0.27,"version":"3.0.20 Vetinari",
            "time":{time},"length":{length},"apiversion":3,"volume":256,
            "information":{{"title":0,"category":{{"meta":{{"filename":"film.mp4"}}}}}}}}"#
        )
    }

    fn at(elapsed: u64, length: u64) -> PlaybackStatus {
        PlaybackStatus::At(
            PlaybackPosition::new(Duration::from_secs(elapsed), Duration::from_secs(length))
                .unwrap(),
        )
    }

    #[test]
    fn it_reads_the_position_while_playing_and_while_paused() {
        assert_eq!(parse(&answer("playing", "32", "120")).unwrap(), at(32, 120));
        assert_eq!(parse(&answer("paused", "33", "120")).unwrap(), at(33, 120));
    }

    #[test]
    fn a_video_that_has_no_length_yet_is_still_loading() {
        for length in ["0", "-1"] {
            assert_eq!(
                parse(&answer("playing", "0", length)).unwrap(),
                PlaybackStatus::Loading
            );
        }
    }

    #[test]
    fn a_stopped_video_does_not_move_the_position_to_zero() {
        assert_eq!(
            parse(&answer("stopped", "0", "120")).unwrap(),
            PlaybackStatus::Loading
        );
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
