use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{fs, io, process};

use forgaya_actions::{PosterError, PosterFolder};
use forgaya_core::is_poster_name;

/// How many pictures were written since the app started.
static SAVED: AtomicU64 = AtomicU64::new(0);

/// Posters as files in the data folder of the app.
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

    /// Removes every poster that is not in the list.
    pub fn keep_only(&self, names: &HashSet<String>) -> Result<(), PosterError> {
        self.remove_others(names).map_err(PosterError)
    }

    fn remove_others(&self, names: &HashSet<String>) -> io::Result<()> {
        for entry in self.entries()? {
            let entry = entry?;
            let is_kept = entry
                .file_name()
                .to_str()
                .is_some_and(|name| names.contains(&format!("/{name}")));
            if !is_kept && entry.file_type()?.is_file() {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(())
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
        fs::rename(unfinished, path)
    }
}

impl PosterFolder for PosterFiles {
    /// An empty file is what a power cut can leave behind.
    fn has(&self, name: &str) -> bool {
        self.file(name)
            .and_then(|path| fs::metadata(path).ok())
            .is_some_and(|file| file.is_file() && file.len() > 0)
    }

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError> {
        self.write(name, picture).map_err(PosterError)
    }
}
