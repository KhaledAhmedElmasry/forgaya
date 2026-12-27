use forgaya_core::{Library, sort_library};

use super::{LibraryStore, MediaKind, StoreError};

/// The library as it was at the last check, without looking in the folders.
/// It is `None` until folders are chosen.
pub fn saved_library(store: &dyn LibraryStore) -> Result<Option<Library>, StoreError> {
    if store.folders()?.is_none() {
        return Ok(None);
    }

    Ok(Some(sort_library(
        &store.files(MediaKind::Movies)?,
        &store.files(MediaKind::Series)?,
    )))
}
