use forgaya_core::PlaybackPosition;

use crate::{PlaybackStatus, PlayerError, PlayerSession};

/// Follows an open player until it is closed, or until `wait` says to stop.
///
/// `wait` is called between two looks. Everything new goes to `on_change`. The answer
/// is the last position the player gave, or `None` if it was closed before it gave one.
///
/// A look that fails is only passed over, because the player is still there: it can be
/// busy, or the computer slept.
pub fn follow_playback(
    session: &mut dyn PlayerSession,
    wait: &mut dyn FnMut() -> bool,
    on_change: &mut dyn FnMut(PlaybackStatus),
) -> Result<Option<PlaybackPosition>, PlayerError> {
    let mut position = None;
    let mut last = PlaybackStatus::Loading;

    loop {
        match session.status() {
            Ok(PlaybackStatus::Closed) => return Ok(position),
            Ok(PlaybackStatus::Loading) => {}
            Ok(status) if status == last => {}
            Ok(status) => {
                if let PlaybackStatus::At(new) = status {
                    position = Some(new);
                }
                last = status;
                on_change(status);
            }
            Err(error @ PlayerError::ClosedEarly(_)) => return Err(error),
            Err(_) => {}
        }

        if !wait() {
            return Ok(position);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::time::Duration;

    use super::*;
    use crate::PlaybackStatus::{At, Closed, Loading, NoLength};

    type Answer = Result<PlaybackStatus, PlayerError>;

    /// A player that gives a fixed list of answers, then fails if asked again.
    struct ScriptedSession(VecDeque<Answer>);

    impl PlayerSession for ScriptedSession {
        fn status(&mut self) -> Answer {
            self.0
                .pop_front()
                .expect("the player was asked again after it closed or failed")
        }

        fn closed_at_once(&self) -> bool {
            false
        }

        fn close(&mut self) -> Result<(), PlayerError> {
            unreachable!("following a player must never close it")
        }
    }

    fn position(secs: u64) -> PlaybackPosition {
        PlaybackPosition::new(Duration::from_secs(secs), Duration::from_secs(100)).unwrap()
    }

    /// Follows for `looks` looks at most.
    fn follow_for(
        looks: usize,
        answers: Vec<Answer>,
    ) -> (
        Result<Option<PlaybackPosition>, PlayerError>,
        Vec<PlaybackStatus>,
    ) {
        let mut session = ScriptedSession(answers.into());
        let mut seen = Vec::new();
        let mut left = looks;
        let last = follow_playback(
            &mut session,
            &mut || {
                left -= 1;
                left > 0
            },
            &mut |status| seen.push(status),
        );
        (last, seen)
    }

    fn follow(
        answers: Vec<Answer>,
    ) -> (
        Result<Option<PlaybackPosition>, PlayerError>,
        Vec<PlaybackStatus>,
    ) {
        follow_for(usize::MAX, answers)
    }

    #[test]
    fn it_returns_the_last_position_when_the_player_closes() {
        let (last, _) = follow(vec![
            Ok(Loading),
            Ok(At(position(5))),
            Ok(At(position(42))),
            Ok(Loading),
            Ok(Closed),
        ]);

        assert_eq!(last.unwrap(), Some(position(42)));
    }

    #[test]
    fn it_reports_only_what_is_new() {
        let (_, seen) = follow(vec![
            Ok(NoLength),
            Ok(NoLength),
            Ok(At(position(5))),
            Ok(At(position(5))),
            Ok(At(position(6))),
            Ok(At(position(3))),
            Ok(Closed),
        ]);

        assert_eq!(
            seen,
            [NoLength, At(position(5)), At(position(6)), At(position(3))]
        );
    }

    #[test]
    fn a_player_closed_before_it_loads_has_no_position() {
        let (last, seen) = follow(vec![Ok(Loading), Ok(Closed)]);

        assert_eq!(last.unwrap(), None);
        assert_eq!(seen, []);
    }

    #[test]
    fn a_look_that_fails_does_not_end_it() {
        let (last, _) = follow(vec![
            Ok(At(position(5))),
            Err(PlayerError::UnexpectedAnswer("nonsense".into())),
            Err(PlayerError::LostContact(std::io::ErrorKind::Other.into())),
            Ok(At(position(9))),
            Ok(Closed),
        ]);

        assert_eq!(last.unwrap(), Some(position(9)));
    }

    #[test]
    fn a_player_that_could_not_open_the_video_is_an_error() {
        let (last, _) = follow(vec![
            Ok(Loading),
            Err(PlayerError::ClosedEarly("code 1".into())),
        ]);

        assert!(matches!(last, Err(PlayerError::ClosedEarly(_))));
    }

    #[test]
    fn it_stops_when_it_is_told_to_and_gives_the_last_position() {
        let (last, _) = follow_for(2, vec![Ok(At(position(5))), Ok(At(position(6)))]);

        assert_eq!(last.unwrap(), Some(position(6)));
    }
}
