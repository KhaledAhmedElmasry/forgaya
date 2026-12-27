//! The VLC part of Forgaya.
//!
//! VLC has a small web interface that says where it is in a video. Forgaya
//! switches it on for this computer only, with a new random password for every
//! video, and asks it for the position.

mod address;
mod arguments;
mod endpoint;
mod locate;
mod our_video;
mod player;
mod resume;
mod status;

pub use locate::find_vlc;
pub use player::VlcPlayer;
