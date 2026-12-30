//! What Forgaya can do, and the ports it needs to do it.
//!
//! A port is a trait. The real parts behind the ports (VLC, SQLite, TMDB,
//! TrackIt) live in their own crates, so each can be replaced alone.

mod account;
mod follow_playback;
mod library;
mod matching;
mod player;
mod playing;

pub use account::{
    Account, AccountError, AccountStore, Answer, Everything, JoinedChanges, News, NewsStore,
    Notice, Notices, Permission, SavedAccount, SavedNews, Saving, SignIn, SignedIn, Switch,
    SyncEnd, SyncError, SyncStore, TitleNumber, TitleToSend, WatchChange, Which, answer_joining,
    end_sign_in, look_for_news, start_sign_in, sync, tell_apart,
};
pub use follow_playback::follow_playback;
pub use library::{
    CheckLibraryError, ChooseFoldersError, FileChanges, FolderContents, FolderError, FolderReader,
    LibraryCheck, LibraryFolders, LibraryStore, MediaKind, StoreError, check_library,
    choose_folders, saved_library,
};
pub use matching::{
    CatalogError, Dated, KEEP_FOR, KeyVault, MatchError, MatchProgress, MatchStore, Matching,
    PictureKind, PosterError, PosterFolder, SavedCatalog, SavedMatch, SavedUniverse, SearchHit,
    SeriesDetails, TitleCatalog, TitleDetails, VaultError, keep_name, search_titles,
};
pub use player::{PlayRequest, PlaybackStatus, Player, PlayerError, PlayerSession};
pub use playing::{
    NowPlaying, PlayError, PlayNews, ProgressStore, Rhythm, SAVE_EVERY, Stopping, VideoMissing,
    VideoToPlay, WantedVideo, find_video, play_video, put_away, set_watched,
};
