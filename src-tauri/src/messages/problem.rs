use forgaya_actions::{
    AccountError, CatalogError, CheckLibraryError, ChooseFoldersError, FolderError, MatchError,
    PlayError, PosterError, StoreError, VaultError, VideoMissing,
};
use serde::Serialize;

/// What went wrong, for the screens to put in words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    FolderMissing {
        path: String,
    },
    FolderUnreadable {
        path: String,
    },
    SameFolder,
    NoFolders,
    SavedDataUnusable {
        details: String,
    },
    NoKey,
    KeyRefused,
    KeyStoreUnusable {
        details: String,
    },
    TmdbUnreachable,
    TmdbStrange {
        details: String,
    },
    VlcMissing,
    VlcFailed {
        details: String,
    },
    VideoMissing {
        path: String,
    },
    /// The password that was asked for again is another one.
    NotYourPassword,
    /// The browser of the viewer did not open.
    BrowserUnusable,
    /// What the browser brought was too old, or was used already.
    SignInTooLate,
    /// `details` are the words of TrackIt, such as about a password that is too short. They
    /// can be empty.
    AccountRefused {
        details: String,
    },
    TooManyTries,
    TrackitUnreachable,
    /// TrackIt does not have the calls for syncing yet.
    TrackitNotReady,
    /// TrackIt can not make new recovery codes yet, so the old ones still work.
    NoNewCodesYet,
    /// There may be new recovery codes that nobody has seen, and then the old ones do not
    /// work any more.
    NewCodesUnsure,
    TrackitStrange {
        details: String,
    },
    /// This version was built without the key that updates are checked with.
    UpdatesOff,
    UpdatesUnreachable,
    /// The place for updates answers, but has none to give.
    UpdatesMissing,
    UpdatesStrange {
        details: String,
    },
    /// The update is not signed with the right key, or as another version.
    UpdateNotSigned,
    /// Nothing was found, or not downloaded, so there is nothing to install.
    NoUpdate,
    /// The minutes of a video are still being saved.
    VideoIsPlaying,
    /// Updating closes the window, and recovery codes would be lost.
    CodesNotSaved,
    UpdateFailed {
        details: String,
    },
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

impl From<AccountError> for Problem {
    fn from(error: AccountError) -> Self {
        match error {
            AccountError::WrongPassword => Self::NotYourPassword,
            AccountError::TooLate => Self::SignInTooLate,
            AccountError::Refused(details) => Self::AccountRefused { details },
            AccountError::TooManyTries => Self::TooManyTries,
            AccountError::Unreachable => Self::TrackitUnreachable,
            AccountError::NotReady => Self::TrackitNotReady,
            AccountError::MaybeDone => Self::NewCodesUnsure,
            AccountError::Ended | AccountError::Strange(_) => Self::TrackitStrange {
                details: error.to_string(),
            },
        }
    }
}

impl From<VideoMissing> for Problem {
    fn from(VideoMissing(path): VideoMissing) -> Self {
        Self::VideoMissing { path }
    }
}

impl From<PlayError> for Problem {
    fn from(error: PlayError) -> Self {
        match error {
            PlayError::Player(error) => Self::VlcFailed {
                details: error.to_string(),
            },
            PlayError::Store(error) => error.into(),
        }
    }
}
