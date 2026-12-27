//! Sorts the names of files into movies, series, seasons and episodes.

mod files;
mod movies;
mod series;
mod subtitles;
mod types;
mod years;

pub use files::{FileKind, FoundFile};
pub use types::{Episode, Library, Movie, Season, Series, Unclear, UnclearReason, VideoFile};

/// Sorts everything found in the movies folder and in the series folder.
///
/// The answer depends only on the names and sizes given, so the same files
/// always give the same library.
#[must_use]
pub fn sort_library(movies: &[FoundFile], series: &[FoundFile]) -> Library {
    let (movies, mut unclear) = movies::sort(movies);
    let (series, unclear_episodes) = series::sort(series);
    unclear.extend(unclear_episodes);

    Library {
        movies,
        series,
        unclear,
    }
}
