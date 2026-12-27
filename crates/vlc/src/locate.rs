use std::path::PathBuf;

const PROGRAM: &str = if cfg!(windows) { "vlc.exe" } else { "vlc" };

/// Finds VLC on this computer, or `None` if it is not installed.
#[must_use]
pub fn find_vlc() -> Option<PathBuf> {
    first_with_vlc(install_folders())
}

#[cfg(windows)]
fn install_folders() -> Vec<PathBuf> {
    let from_registry = [
        r"SOFTWARE\VideoLAN\VLC",
        r"SOFTWARE\WOW6432Node\VideoLAN\VLC",
    ]
    .into_iter()
    .filter_map(|key| {
        let key = windows_registry::LOCAL_MACHINE.open(key).ok()?;
        key.get_string("InstallDir").ok().map(PathBuf::from)
    });

    let from_program_files = ["ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|folder| PathBuf::from(folder).join("VideoLAN").join("VLC"));

    from_registry.chain(from_program_files).collect()
}

#[cfg(not(windows))]
fn install_folders() -> Vec<PathBuf> {
    std::env::var_os("PATH").map_or_default(|path| std::env::split_paths(&path).collect())
}

fn first_with_vlc(folders: Vec<PathBuf>) -> Option<PathBuf> {
    folders
        .into_iter()
        .map(|folder| folder.join(PROGRAM))
        .find(|program| program.is_file())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn it_takes_the_first_folder_that_really_holds_vlc() {
        let computer = tempfile::tempdir().unwrap();
        let removed = computer.path().join("removed");
        let empty = computer.path().join("empty");
        let real = computer.path().join("real");
        let older = computer.path().join("older");
        for folder in [&empty, &real, &older] {
            fs::create_dir(folder).unwrap();
        }
        for folder in [&real, &older] {
            fs::write(folder.join(PROGRAM), "").unwrap();
        }

        let found = first_with_vlc(vec![removed, empty, real.clone(), older]);

        assert_eq!(found, Some(real.join(PROGRAM)));
    }

    #[test]
    fn it_finds_nothing_when_vlc_is_not_installed() {
        let computer = tempfile::tempdir().unwrap();

        assert_eq!(first_with_vlc(vec![computer.path().to_path_buf()]), None);
    }
}
