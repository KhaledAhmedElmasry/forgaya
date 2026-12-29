use forgaya_core::{Progress, TitleKey, VideoKey, Watch};

use crate::StoreError;

/// Remembers what the viewer watched. It is about names and not about files, so it
/// stays when files go and when other folders are chosen.
pub trait ProgressStore {
    fn progress(&self) -> Result<Progress, StoreError>;

    /// Changes what is known about these videos, all of them or none. Nothing else can
    /// change them in between, because a video can play while it is marked by hand.
    ///
    /// `change` gets `now`, in seconds since 1970. When the clock was set back, it gets a
    /// time after the last change that is saved. So what was done last is always newest.
    fn change_watches(
        &mut self,
        videos: &[VideoKey],
        now: i64,
        change: &dyn Fn(Watch, i64) -> Watch,
    ) -> Result<(), StoreError>;

    /// Remembers that these titles are not in Continue watching until they are played
    /// again. `now` counts as in [`Self::change_watches`].
    fn put_away(&mut self, titles: &[TitleKey], now: i64) -> Result<(), StoreError>;
}
