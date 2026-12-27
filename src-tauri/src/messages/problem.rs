use forgaya_actions::{
    CatalogError, CheckLibraryError, ChooseFoldersError, FolderError, MatchError, PosterError,
    StoreError, VaultError,
};
use serde::Serialize;

/// What went wrong, for the screens to put in words.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    FolderMissing { path: String },
    FolderUnreadable { path: String },
    SameFolder,
    NoFolders,
    SavedDataUnusable { details: String },
    NoKey,
    KeyRefused,
    KeyStoreUnusable { details: String },
    TmdbUnreachable,
    TmdbStrange { details: String },
}

impl From<StoreError> for Problem {
    fn from(error: StoreError) -> Self {
        Self::SavedDataUnusable {
            details: error.to_string(),
        }
    }
}

impl From<FolderError> for Problem {
    fn from(error: FolderError) -> Self {
        match error {
            FolderError::Missing(path) => Self::FolderMissing {
                path: path.display().to_string(),
            },
            FolderError::Unreadable(path) => Self::FolderUnreadable {
                path: path.display().to_string(),
            },
        }
    }
}

impl From<ChooseFoldersError> for Problem {
    fn from(error: ChooseFoldersError) -> Self {
        match error {
            ChooseFoldersError::SameFolder => Self::SameFolder,
            ChooseFoldersError::Folder(error) => error.into(),
            ChooseFoldersError::Store(error) => error.into(),
        }
    }
}

impl From<CheckLibraryError> for Problem {
    fn from(error: CheckLibraryError) -> Self {
        match error {
            CheckLibraryError::NoFolders => Self::NoFolders,
            CheckLibraryError::Folder(error) => error.into(),
            CheckLibraryError::Store(error) => error.into(),
        }
    }
}

impl From<CatalogError> for Problem {
    fn from(error: CatalogError) -> Self {
        match error {
            CatalogError::KeyRefused => Self::KeyRefused,
            CatalogError::Unreachable | CatalogError::Stopped => Self::TmdbUnreachable,
            CatalogError::Gone | CatalogError::Strange(_) => Self::TmdbStrange {
                details: error.to_string(),
            },
        }
    }
}

impl From<PosterError> for Problem {
    fn from(error: PosterError) -> Self {
        Self::SavedDataUnusable {
            details: error.to_string(),
        }
    }
}

impl From<MatchError> for Problem {
    fn from(error: MatchError) -> Self {
        match error {
            MatchError::Catalog(error) => error.into(),
            MatchError::Store(error) => error.into(),
            MatchError::Poster(error) => error.into(),
        }
    }
}

impl From<VaultError> for Problem {
    fn from(error: VaultError) -> Self {
        Self::KeyStoreUnusable {
            details: error.to_string(),
        }
    }
}
