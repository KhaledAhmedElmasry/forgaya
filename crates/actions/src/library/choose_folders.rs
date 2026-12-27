use thiserror::Error;

use super::{FolderError, FolderReader, LibraryFolders, LibraryStore, MediaKind, StoreError};

#[derive(Debug, Error)]
pub enum ChooseFoldersError {
    #[error("the movies and the series can not be in the same folder")]
    SameFolder,
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// Saves the folders the viewer chose, if they are really there.
///
/// Choosing the same folders again keeps what is already known about them.
pub fn choose_folders(
    folders: &LibraryFolders,
    reader: &dyn FolderReader,
    store: &mut dyn LibraryStore,
) -> Result<(), ChooseFoldersError> {
    if folders.movies == folders.series {
        return Err(ChooseFoldersError::SameFolder);
    }

    let present = reader.subfolders(&folders.main)?;
    for (kind, name) in [
        (MediaKind::Movies, &folders.movies),
        (MediaKind::Series, &folders.series),
    ] {
        if !present.contains(name) {
            return Err(FolderError::Missing(folders.path(kind)).into());
        }
    }

    if store.folders()?.as_ref() != Some(folders) {
        store.change_folders(folders)?;
    }
    Ok(())
}
