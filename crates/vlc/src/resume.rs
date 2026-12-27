use std::time::Duration;

use forgaya_actions::PlaybackStatus;

/// Hides the zero that VLC reports before it has jumped to the start position.
///
/// Without this, opening a film at 40 minutes and closing it at once would
/// save zero and lose the viewer's place.
#[derive(Debug)]
pub(crate) struct Resume {
    waiting: bool,
}

impl Resume {
    pub(crate) fn at(start_at: Duration) -> Self {
        Self {
            waiting: !start_at.is_zero(),
        }
    }

    pub(crate) fn settle(&mut self, status: PlaybackStatus) -> PlaybackStatus {
        let PlaybackStatus::At(position) = status else {
            return status;
        };

        if self.waiting && position.elapsed().is_zero() {
            return PlaybackStatus::Loading;
        }

        self.waiting = false;
        status
    }
}

#[cfg(test)]
mod tests {
    use forgaya_core::PlaybackPosition;

    use super::*;

    fn at(secs: u64) -> PlaybackStatus {
        PlaybackStatus::At(
            PlaybackPosition::new(Duration::from_secs(secs), Duration::from_secs(120)).unwrap(),
        )
    }

    #[test]
    fn zero_is_hidden_until_vlc_has_jumped_to_the_start_position() {
        let mut resume = Resume::at(Duration::from_secs(60));

        assert_eq!(resume.settle(at(0)), PlaybackStatus::Loading);
        assert_eq!(resume.settle(at(60)), at(60));
    }

    #[test]
    fn going_back_to_the_beginning_later_is_reported() {
        let mut resume = Resume::at(Duration::from_secs(60));

        resume.settle(at(60));

        assert_eq!(resume.settle(at(0)), at(0));
    }

    #[test]
    fn a_video_opened_from_the_beginning_reports_zero() {
        let mut resume = Resume::at(Duration::ZERO);

        assert_eq!(resume.settle(at(0)), at(0));
    }

    #[test]
    fn closing_is_never_hidden() {
        let mut resume = Resume::at(Duration::from_secs(60));

        assert_eq!(
            resume.settle(PlaybackStatus::Closed),
            PlaybackStatus::Closed
        );
    }
}
