//! Reads names that people and download sites give to files and folders.

mod clean;
mod episode;
mod title;

pub(crate) use clean::{key, stem};
pub(crate) use episode::{EpisodeCode, bare_episode, episode_code, season_of_folder};
pub(crate) use title::{Title, collection_name, read_title, series_title};
