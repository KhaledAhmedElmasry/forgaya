use forgaya_core::{FoundFile, Library, UnclearReason};

/// Zips named `Big` hold videos, and every other zip is small.
pub fn files(paths: &[&str]) -> Vec<FoundFile> {
    paths
        .iter()
        .map(|path| {
            let is_small_zip = path.to_lowercase().ends_with(".zip") && !path.contains("Big");
            FoundFile {
                path: (*path).to_owned(),
                size: if is_small_zip { 30_000 } else { 900_000_000 },
                modified: 0,
            }
        })
        .collect()
}

pub fn unclear(library: &Library) -> Vec<(&str, UnclearReason)> {
    library
        .unclear
        .iter()
        .map(|unclear| (unclear.path.as_str(), unclear.reason))
        .collect()
}
