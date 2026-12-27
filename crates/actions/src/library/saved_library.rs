use std::sync::{Mutex, PoisonError};

use forgaya_core::{FoundFile, Library, sort_library};

use super::{LibraryStore, MediaKind, StoreError};

/// Sorting reads every name, which is most of what the viewer would wait for. The same
/// files always give the same library, so the last one is kept.
static LAST: LastSorted = LastSorted(Mutex::new(None));

/// The library as it was at the last check, without looking in the folders.
/// It is `None` until folders are chosen.
pub fn saved_library(store: &dyn LibraryStore) -> Result<Option<Library>, StoreError> {
    if store.folders()?.is_none() {
        return Ok(None);
    }

    let files = Files {
        movies: store.files(MediaKind::Movies)?,
        series: store.files(MediaKind::Series)?,
    };
    Ok(Some(LAST.library(files, |files| {
        sort_library(&files.movies, &files.series)
    })))
}

#[derive(PartialEq, Eq)]
struct Files {
    movies: Vec<FoundFile>,
    series: Vec<FoundFile>,
}

/// The files that were sorted last, and the library that they gave.
struct LastSorted(Mutex<Option<(Files, Library)>>);

impl LastSorted {
    /// Who asks while another one sorts waits for that, and does not sort too.
    fn library(&self, files: Files, sort: impl FnOnce(&Files) -> Library) -> Library {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((known, library)) = &*last
            && *known == files
        {
            return library.clone();
        }

        let library = sort(&files);
        *last = Some((files, library.clone()));
        library
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn files(movie: &str) -> Files {
        Files {
            movies: vec![FoundFile {
                path: movie.to_owned(),
                size: 900_000_000,
                modified: 1,
            }],
            series: Vec::new(),
        }
    }

    #[test]
    fn files_are_sorted_again_only_when_they_changed() {
        let last = LastSorted(Mutex::default());
        let times = Cell::new(0);
        let title = |movie| {
            let library = last.library(files(movie), |files| {
                times.set(times.get() + 1);
                sort_library(&files.movies, &files.series)
            });
            library.movies[0].title.clone()
        };

        assert_eq!(title("Paper Boats (2011).mkv"), "Paper Boats");
        assert_eq!(title("Paper Boats (2011).mkv"), "Paper Boats");
        assert_eq!(times.get(), 1);

        assert_eq!(title("Low Tide (2007).mkv"), "Low Tide");
        assert_eq!(times.get(), 2);
    }
}
