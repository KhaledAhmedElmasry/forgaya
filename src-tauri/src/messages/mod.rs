//! What Rust and the screens say to each other. The same shapes are written in
//! TypeScript in `src/shared/bridge`.

mod account;
mod folders;
mod library;
mod playing;
mod problem;
mod titles;
mod updates;

pub use account::{AccountEventMessage, AccountMessage, NewsMessage, SyncMessage, WhichMessage};
pub use folders::{CheckMessage, FoldersMessage, PickedFolderMessage, UnclearMessage};
pub use library::{LibraryMessage, Shown};
pub use playing::{PlayEventMessage, PlayRequestMessage, VideoKeyMessage};
pub use problem::Problem;
pub use titles::{HitMessage, KeyMessage, MatchProgressMessage, OverviewMessage, TitleKindMessage};
pub use updates::{UpdateMessage, UpdateProgressMessage};
