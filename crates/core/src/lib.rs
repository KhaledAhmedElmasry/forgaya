//! The rules of Forgaya.
//!
//! Nothing in this crate knows about VLC, TMDB, TrackIt, SQLite or Tauri. It
//! also never touches a disk: it is given the names of files and sorts them.

mod account;
mod library;
mod matching;
mod missing;
mod names;
mod playback;
mod same_titles;
mod shelf;
mod subtitles;
mod universes;
mod watching;

pub use account::{
    AccountPlace, AccountTitle, AccountVideo, JoinedTitle, Moment, PlaceToSend, RememberedTitle,
    RememberedVideo, SentMark, Standing, TakenBack, TitleHere, VideoHere, VideoToSend, join_title,
    take_back,
};
pub use library::{
    Episode, FileKind, FoundFile, Library, Movie, Season, Series, Unclear, UnclearReason,
    VideoFile, sort_library,
};
pub use matching::{
    Candidate, CatalogEpisode, CatalogTitle, Collection, CollectionPart, GuideEpisode, Knowledge,
    KnownTitle, MatchState, TitleKey, TitleKind, Verdict, WantedTitle, decide, is_poster_name,
};
pub use missing::{MissingEpisodes, MissingSeason};
pub use playback::PlaybackPosition;
pub use same_titles::{Names, SameTitles, join_same_titles};
pub use shelf::{KnownMovie, MovieCard, MovieSet, arrange_movies};
pub use subtitles::english_first;
pub use universes::{KnownUniverse, Universe, UniverseSeries, Universes};
pub use watching::{EpisodePlace, Progress, VideoKey, Watch, episode_after, next_episode};
