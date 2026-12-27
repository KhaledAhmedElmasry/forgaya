use std::time::Duration;

/// A title counts as watched once this much of it has been played.
const WATCHED_PERCENT: u128 = 90;

/// How far into a video the viewer is.
///
/// The length is never zero and the elapsed time is never past the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackPosition {
    elapsed: Duration,
    length: Duration,
}

impl PlaybackPosition {
    /// Returns `None` while the length of the video is not known yet.
    #[must_use]
    pub fn new(elapsed: Duration, length: Duration) -> Option<Self> {
        if length.is_zero() {
            return None;
        }

        Some(Self {
            elapsed: elapsed.min(length),
            length,
        })
    }

    #[must_use]
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    #[must_use]
    pub fn length(&self) -> Duration {
        self.length
    }

    #[must_use]
    pub fn percent(&self) -> u8 {
        let percent = self.elapsed.as_millis() * 100 / self.length.as_millis().max(1);

        u8::try_from(percent).unwrap_or(100)
    }

    #[must_use]
    pub fn counts_as_watched(&self) -> bool {
        self.elapsed.as_millis() * 100 >= self.length.as_millis() * WATCHED_PERCENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(elapsed_secs: u64, length_secs: u64) -> PlaybackPosition {
        PlaybackPosition::new(
            Duration::from_secs(elapsed_secs),
            Duration::from_secs(length_secs),
        )
        .expect("a video with a length has a position")
    }

    #[test]
    fn a_video_with_no_known_length_has_no_position() {
        let position = PlaybackPosition::new(Duration::from_secs(10), Duration::ZERO);

        assert_eq!(position, None);
    }

    #[test]
    fn a_position_past_the_end_is_held_at_the_end() {
        assert_eq!(at(130, 120).elapsed(), Duration::from_secs(120));
    }

    #[test]
    fn percent_is_rounded_down() {
        assert_eq!(at(0, 3000).percent(), 0);
        assert_eq!(at(1000, 3000).percent(), 33);
        assert_eq!(at(2999, 3000).percent(), 99);
        assert_eq!(at(3000, 3000).percent(), 100);
    }

    #[test]
    fn a_title_counts_as_watched_from_ninety_percent() {
        assert!(!at(0, 6000).counts_as_watched());
        assert!(!at(5399, 6000).counts_as_watched());
        assert!(at(5400, 6000).counts_as_watched());
        assert!(at(6000, 6000).counts_as_watched());
    }
}
