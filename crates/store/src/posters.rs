use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};
use std::{fs, io, process, thread};

use forgaya_actions::{PosterError, PosterFolder};
use forgaya_core::is_poster_name;

/// How many pictures were written since the app started.
static SAVED: AtomicU64 = AtomicU64::new(0);

/// Windows does not replace a file while another program has it open, such as the
/// window that shows it or a virus scanner. Those are done in a moment.
const TRIES: usize = 5;
const MOMENT: Duration = Duration::from_millis(20);

/// Posters, wide pictures and pictures of episodes, as files in the data folder of
/// the app. One folder is enough, because TMDB gives each picture a name of its own.
#[derive(Debug, Clone)]
pub struct PosterFiles {
    folder: PathBuf,
}

/// The posters that were on the disk at one moment. Asking about thousands is fast.
#[derive(Debug, Clone)]
pub struct SavedPosters {
    folder: PathBuf,
    names: HashSet<OsString>,
}

impl SavedPosters {
    /// The file of a poster, if it was there.
    #[must_use]
    pub fn file(&self, name: Option<&String>) -> Option<PathBuf> {
        let name = name?.strip_prefix('/')?;
        self.names
            .contains(OsStr::new(name))
            .then(|| self.folder.join(name))
    }
}

/// Forgaya 0.8 and older saved smaller posters, which are not sharp on the larger cards.
/// They count as very old, so new ones come in their place while they still show.
const SHARP_SINCE: i64 = 1_798_654_800;

impl PosterFiles {
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Lists the posters that are there now.
    pub fn list(&self) -> Result<SavedPosters, PosterError> {
        let names = self
            .entries()
            .and_then(|entries| entries.map(|entry| Ok(entry?.file_name())).collect())
            .map_err(PosterError)?;
        Ok(SavedPosters {
            folder: self.folder.clone(),
            names,
        })
    }

    /// Removes every picture that is not in the list, or was saved before `since`, in
    /// seconds since 1970.
    pub fn keep_only(&self, names: &HashSet<String>, since: i64) -> Result<(), PosterError> {
        self.remove_others(names, since).map_err(PosterError)
    }

    fn remove_others(&self, names: &HashSet<String>, since: i64) -> io::Result<()> {
        let mut result = Ok(());
        for entry in self.entries()? {
            let entry = entry?;
            let file = entry.metadata()?;
            let is_kept = entry
                .file_name()
                .to_str()
                .is_some_and(|name| names.contains(&format!("/{name}")))
                && time_of(&file) >= since;
            if !is_kept && file.is_file() {
                // One that is in use does not keep the others.
                result = result.and(fs::remove_file(entry.path()));
            }
        }
        result
    }

    /// All that is in the folder, which is nothing before the first poster.
    fn entries(&self) -> io::Result<impl Iterator<Item = io::Result<fs::DirEntry>>> {
        match fs::read_dir(&self.folder) {
            Ok(entries) => Ok(Some(entries).into_iter().flatten()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None.into_iter().flatten()),
            Err(error) => Err(error),
        }
    }

    /// The file for a poster, or `None` for a name that is not one.
    #[must_use]
    pub fn file(&self, name: &str) -> Option<PathBuf> {
        is_poster_name(name).then(|| self.folder.join(name.trim_start_matches('/')))
    }

    fn write(&self, name: &str, picture: &[u8]) -> io::Result<()> {
        let path = self
            .file(name)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a poster"))?;
        fs::create_dir_all(&self.folder)?;

        // First beside it, so a half written picture never takes its place. Each has
        // a name of its own, because two parts of the app may save the same poster.
        let number = SAVED.fetch_add(1, Ordering::Relaxed);
        let unfinished = path.with_extension(format!("{}-{number}.unfinished", process::id()));
        fs::write(&unfinished, picture)?;
        put_in_place(&unfinished, &path).or_else(|error| {
            fs::remove_file(&unfinished)?;
            // A name of TMDB always means the same picture, so the old one will do.
            if self.has(name) { Ok(()) } else { Err(error) }
        })
    }
}

impl PosterFolder for PosterFiles {
    fn saved_at(&self, name: &str) -> Option<i64> {
        let file = fs::metadata(self.file(name)?).ok()?;
        let time = time_of(&file);
        is_picture(&file).then_some(if time < SHARP_SINCE { 0 } else { time })
    }

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError> {
        self.write(name, picture).map_err(PosterError)
    }
}

fn put_in_place(unfinished: &Path, path: &Path) -> io::Result<()> {
    for _ in 1..TRIES {
        if fs::rename(unfinished, path).is_ok() {
            return Ok(());
        }
        thread::sleep(MOMENT);
    }
    fs::rename(unfinished, path)
}

/// An empty file is what a power cut can leave behind.
fn is_picture(file: &Metadata) -> bool {
    file.is_file() && file.len() > 0
}

/// When a file was written, in seconds since 1970. One without a time is very old.
fn time_of(file: &Metadata) -> i64 {
    file.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_secs().cast_signed())
}
