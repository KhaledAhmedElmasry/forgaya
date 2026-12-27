use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::match_library::{READ_AGAIN_AFTER, locked};
use super::{CatalogError, MatchError, PictureKind, PosterFolder, TitleCatalog};

/// So many pictures fail one after the other only when there is no internet, and
/// then nobody should wait for the thousands after them.
const GIVE_UP_AFTER: usize = 10;

/// Brings the pictures of one run, and none of them twice.
pub(super) struct Pictures<'r> {
    catalog: &'r dyn TitleCatalog,
    folder: &'r dyn PosterFolder,
    now: i64,
    asked: Mutex<HashSet<String>>,
    failed_in_a_row: AtomicUsize,
}

impl<'r> Pictures<'r> {
    pub(super) fn new(
        catalog: &'r dyn TitleCatalog,
        folder: &'r dyn PosterFolder,
        now: i64,
    ) -> Self {
        Self {
            catalog,
            folder,
            now,
            asked: Mutex::default(),
            failed_in_a_row: AtomicUsize::default(),
        }
    }

    /// Whether it is not there, or too old to keep. No name is no picture, so
    /// nothing is lacking then.
    pub(super) fn lacks(&self, name: Option<&String>) -> bool {
        name.is_some_and(|name| {
            self.folder
                .saved_at(name)
                .is_none_or(|saved_at| self.now - saved_at >= READ_AGAIN_AFTER)
        })
    }

    /// Brings a picture that is lacking. One that can not be had does not stop the
    /// rest, because the next run asks for it again.
    pub(super) fn save(&self, kind: PictureKind, name: Option<&String>) -> Result<(), MatchError> {
        let Some(name) = name.filter(|name| self.lacks(Some(name))) else {
            return Ok(());
        };
        if !locked(&self.asked).insert(name.clone()) {
            return Ok(());
        }

        match self.catalog.picture(kind, name) {
            Ok(picture) => {
                self.failed_in_a_row.store(0, Ordering::SeqCst);
                Ok(self.folder.save(name, &picture)?)
            }
            Err(CatalogError::Gone | CatalogError::Strange(_)) => Ok(()),
            Err(CatalogError::Unreachable) if self.can_go_on() => Ok(()),
            Err(problem) => Err(problem.into()),
        }
    }

    fn can_go_on(&self) -> bool {
        self.failed_in_a_row.fetch_add(1, Ordering::SeqCst) + 1 < GIVE_UP_AFTER
    }
}
