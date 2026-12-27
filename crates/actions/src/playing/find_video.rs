use std::path::{Path, PathBuf};

use forgaya_core::{Library, SameTitles, TitleKind, VideoFile, VideoKey, Watch, english_first};
use thiserror::Error;

use super::titles::Titles;
use crate::{LibraryFolders, MediaKind};

/// What the viewer asked to play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedVideo {
    pub video: VideoKey,
    /// The copy they picked, as its path in the library.
    pub version: Option<String>,
}

/// The file to play, and the name that its progress is saved under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoToPlay {
    pub name: VideoKey,
    /// Its path in the library.
    pub version: String,
    pub file: PathBuf,
    /// The first one is to be shown.
    pub subtitles: Vec<PathBuf>,
}

/// It holds the path of the file, or the name of the title when it has no file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the video {0} is not there")]
pub struct VideoMissing(pub String);

/// Finds the file of a video. It gives only files that are in the library.
///
/// Without a picked copy it takes the one that was played last. If that one is gone,
/// any other will do.
pub fn find_video(
    library: &Library,
    same: &SameTitles,
    folders: &LibraryFolders,
    wanted: &WantedVideo,
    watch: &Watch,
    is_there: &dyn Fn(&Path) -> bool,
) -> Result<VideoToPlay, VideoMissing> {
    let kind = match wanted.video.title.kind {
        TitleKind::Movie => MediaKind::Movies,
        TitleKind::Series => MediaKind::Series,
    };
    let mut copies = Titles::of(library, same).copies(&wanted.video);
    let is = |path: Option<&String>, file: &VideoFile| path == Some(&file.path);

    let picked = wanted.version.as_ref();
    if copies.iter().any(|(_, file)| is(picked, file)) {
        copies.retain(|(_, file)| is(picked, file));
    } else if let Some(picked) = &wanted.version
        && watch.version.as_ref() != Some(picked)
    {
        return Err(VideoMissing(picked.clone()));
    }
    copies.sort_by_key(|(_, file)| !is(watch.version.as_ref(), file));

    let missing = VideoMissing(copies.first().map_or_else(
        || wanted.video.title.name.clone(),
        |(_, file)| folders.file(kind, &file.path).display().to_string(),
    ));
    copies
        .into_iter()
        .map(|(name, version)| (name, version, folders.file(kind, &version.path)))
        .find(|(_, _, file)| is_there(file))
        .map(|(name, version, file)| VideoToPlay {
            name,
            version: version.path.clone(),
            file,
            subtitles: english_first(&version.path, version.subtitles.clone())
                .iter()
                .map(|subtitle| folders.file(kind, subtitle))
                .collect(),
        })
        .ok_or(missing)
}
