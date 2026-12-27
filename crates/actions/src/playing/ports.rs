use forgaya_core::{Progress, VideoKey, Watch};

use crate::StoreError;

/// Remembers what the viewer watched. It is about names and not about files, so it
/// stays when files go and when other folders are chosen.
pub trait ProgressStore {
    fn progress(&self) -> Result<Progress, StoreError>;

    /// Changes what is known about these videos, all of them or none. Nothing else can
    /// change them in between, because a video can play while it is marked by hand.
    fn change_watches(
        &mut self,
        videos: &[VideoKey],
        change: &dyn Fn(Watch) -> Watch,
    ) -> Result<(), StoreError>;
}
