use std::collections::HashSet;
use std::path::PathBuf;
use std::{fs, io};

use forgaya_actions::{PosterError, PosterFolder};
use forgaya_core::is_poster_name;

/// Posters as files in the data folder of the app.
#[derive(Debug, Clone)]
pub struct PosterFiles {
    folder: PathBuf,
}

impl PosterFiles {
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Removes every poster that is not in the list.
    pub fn keep_only(&self, names: &HashSet<String>) -> Result<(), PosterError> {
        self.remove_others(names).map_err(PosterError)
    }

    fn remove_others(&self, names: &HashSet<String>) -> io::Result<()> {
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };

        for entry in entries {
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

    /// Where the poster is, or `None` for a name that is not one.
    fn path(&self, name: &str) -> Option<PathBuf> {
        is_poster_name(name).then(|| self.folder.join(name.trim_start_matches('/')))
    }

    fn write(&self, name: &str, picture: &[u8]) -> io::Result<()> {
        let path = self
            .path(name)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a poster"))?;
        fs::create_dir_all(&self.folder)?;

        // First beside it, so a half written picture never takes its place.
        let unfinished = path.with_extension("unfinished");
        fs::write(&unfinished, picture)?;
        fs::rename(unfinished, path)
    }
}

impl PosterFolder for PosterFiles {
    fn has(&self, name: &str) -> bool {
        self.path(name).is_some_and(|path| path.is_file())
    }

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError> {
        self.write(name, picture).map_err(PosterError)
    }
}
