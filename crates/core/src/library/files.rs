use std::sync::LazyLock;

use regex::Regex;

use crate::names::stem;

/// A file as the disk describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    /// Relative to the movies or series folder, with `/` between parts.
    pub path: String,
    pub size: u64,
    /// Milliseconds since 1970.
    pub modified: i64,
}

/// The kinds of files Forgaya cares about. It ignores all others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Video,
    Subtitle,
    Archive,
}

impl FileKind {
    /// Tells the kind from the extension, or `None` for a file to ignore.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let name = name.rsplit('/').next().unwrap_or(name);
        let (stem, extension) = name.rsplit_once('.')?;

        // macOS leaves a `._film.mkv` beside every film on shared drives.
        if stem.is_empty() || stem.starts_with("._") {
            return None;
        }

        match extension.to_ascii_lowercase().as_str() {
            "mkv" | "mp4" | "avi" | "m4v" | "mov" | "wmv" | "webm" | "ts" | "m2ts" | "mts"
            | "mpg" | "mpeg" | "flv" | "ogm" | "divx" | "vob" | "3gp" => Some(Self::Video),
            "srt" | "ass" | "ssa" | "sub" | "vtt" | "smi" => Some(Self::Subtitle),
            "zip" | "rar" | "7z" => Some(Self::Archive),
            _ => None,
        }
    }
}

/// Zips below this size hold subtitles or pictures. Even one short episode is larger.
const SMALLEST_ZIP_OF_VIDEOS: u64 = 50 * 1024 * 1024;

/// The files of one kind. Samples, trailers and other extras are left out.
pub(super) fn of_kind(files: &[FoundFile], kind: FileKind) -> impl Iterator<Item = &FoundFile> {
    files.iter().filter(move |file| {
        FileKind::of(&file.path) == Some(kind)
            && !is_extra(&file.path)
            && (kind != FileKind::Archive || file.size >= SMALLEST_ZIP_OF_VIDEOS)
    })
}

fn is_extra(path: &str) -> bool {
    static EXTRA_NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^sample$|[ ._-](?:sample|trailer)$").expect("the pattern is valid")
    });

    let in_extras_folder = folders(path).any(|folder| {
        matches!(
            folder.to_lowercase().as_str(),
            "sample"
                | "samples"
                | "trailer"
                | "trailers"
                | "extras"
                | "featurettes"
                | "bonus"
                | "behind the scenes"
                | "deleted scenes"
        )
    });

    in_extras_folder || EXTRA_NAME.is_match(stem(path))
}

/// The folder a path sits in, or an empty text for the top one.
pub(super) fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |slash| &path[..slash])
}

/// The names of the folders above a file, from the top one down.
pub(super) fn folders(path: &str) -> impl DoubleEndedIterator<Item = &str> {
    parent(path).split('/').filter(|folder| !folder.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_videos_subtitles_and_archives_matter() {
        for (name, kind) in [
            ("film.mkv", Some(FileKind::Video)),
            ("FILM.MP4", Some(FileKind::Video)),
            ("a/b/film.avi", Some(FileKind::Video)),
            ("film.srt", Some(FileKind::Subtitle)),
            ("season.zip", Some(FileKind::Archive)),
            ("poster.jpg", None),
            ("read me.txt", None),
            ("mkv", None),
            ("folder.mkv/poster.jpg", None),
            // Files that macOS leaves on shared drives. They are not videos.
            ("._film.mkv", None),
        ] {
            assert_eq!(FileKind::of(name), kind, "{name:?}");
        }
    }
}
