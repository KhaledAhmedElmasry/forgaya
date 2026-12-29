//! Playing videos, and remembering how far the viewer is.

mod find_video;
mod now_playing;
mod play_video;
mod ports;
mod put_away;
mod set_watched;
mod titles;

pub(crate) use titles::Titles;

pub use find_video::{VideoMissing, VideoToPlay, WantedVideo, find_video};
pub use now_playing::{NowPlaying, Stopping};
pub use play_video::{PlayError, PlayNews, Rhythm, SAVE_EVERY, play_video};
pub use ports::ProgressStore;
pub use put_away::put_away;
pub use set_watched::set_watched;
