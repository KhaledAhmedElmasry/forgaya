use std::thread;
use std::time::Duration;

use forgaya_core::PlaybackPosition;

use crate::{PlaybackStatus, PlayerError, PlayerSession};

/// Follows an open player until it is closed.
///
/// Every new position goes to `on_progress`. The answer is the last position
/// the player gave, or `None` if it was closed before it gave one.
pub fn follow_playback(
    session: &mut dyn PlayerSession,
    check_every: Duration,
    on_progress: &mut dyn FnMut(PlaybackPosition),
) -> Result<Option<PlaybackPosition>, PlayerError> {
    let mut last = None;

    loop {
        match session.status()? {
            PlaybackStatus::Closed => return Ok(last),
            PlaybackStatus::At(position) if last != Some(position) => {
                last = Some(position);
                on_progress(position);
            }
            PlaybackStatus::At(_) | PlaybackStatus::Loading => {}
        }

        thread::sleep(check_every);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;
    use crate::PlaybackStatus::{At, Closed, Loading};

    /// A player that gives a fixed list of answers, then fails if asked again.
    struct ScriptedSession(VecDeque<Result<PlaybackStatus, PlayerError>>);

    impl PlayerSession for ScriptedSession {
        fn status(&mut self) -> Result<PlaybackStatus, PlayerError> {
            self.0
                .pop_front()
                .expect("the player was asked again after it closed or failed")
        }

        fn close(&mut self) -> Result<(), PlayerError> {
            unreachable!("following a player must never close it")
        }
    }

    fn position(secs: u64) -> PlaybackPosition {
        PlaybackPosition::new(Duration::from_secs(secs), Duration::from_secs(100)).unwrap()
    }

    fn follow(
        answers: Vec<Result<PlaybackStatus, PlayerError>>,
    ) -> (Result<Option<PlaybackPosition>, PlayerError>, Vec<u64>) {
        let mut session = ScriptedSession(answers.into());
        let mut seen = Vec::new();
        let last = follow_playback(&mut session, Duration::ZERO, &mut |p| {
            seen.push(p.elapsed().as_secs());
        });
        (last, seen)
    }

    #[test]
    fn it_returns_the_last_position_when_the_player_closes() {
        let (last, _) = follow(vec![
            Ok(Loading),
            Ok(At(position(5))),
            Ok(At(position(42))),
            Ok(Closed),
        ]);

        assert_eq!(last.unwrap(), Some(position(42)));
    }

    #[test]
    fn it_reports_a_position_only_when_it_changes() {
        let (_, seen) = follow(vec![
            Ok(At(position(5))),
            Ok(At(position(5))),
            Ok(At(position(6))),
            Ok(At(position(3))),
            Ok(Closed),
        ]);

        assert_eq!(seen, [5, 6, 3]);
    }

    #[test]
    fn a_player_closed_before_it_loads_has_no_position() {
        let (last, seen) = follow(vec![Ok(Loading), Ok(Closed)]);

        assert_eq!(last.unwrap(), None);
        assert_eq!(seen, []);
    }

    #[test]
    fn a_player_error_is_passed_on() {
        let (last, _) = follow(vec![
            Ok(At(position(5))),
            Err(PlayerError::UnexpectedAnswer("nonsense".into())),
        ]);

        assert!(matches!(last, Err(PlayerError::UnexpectedAnswer(_))));
    }
}
