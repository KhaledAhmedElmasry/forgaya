use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use super::files::{folders, of_kind, parent};
use super::subtitles::{PlacedVideo, assign};
use super::years::Years;
use super::{FileKind, FoundFile, Movie, Unclear, UnclearReason, VideoFile};
use crate::names::{Title, collection_name, key, read_title, stem};

/// Sorts the files of the movies folder.
pub(super) fn sort(files: &[FoundFile]) -> (Vec<Movie>, Vec<Unclear>) {
    let mut unclear: Vec<Unclear> = of_kind(files, FileKind::Archive)
        .map(|zip| Unclear {
            path: zip.path.clone(),
            reason: UnclearReason::Zipped,
        })
        .collect();

    let mut by_folder: BTreeMap<&str, Vec<&FoundFile>> = BTreeMap::new();
    let mut discs = HashSet::new();
    for video in of_kind(files, FileKind::Video) {
        match disc_folder(&video.path) {
            Some(disc) => {
                discs.insert(disc);
            }
            None => by_folder
                .entry(parent(&video.path))
                .or_default()
                .push(video),
        }
    }
    unclear.extend(discs.into_iter().map(|disc| Unclear {
        path: disc.to_owned(),
        reason: UnclearReason::Disc,
    }));

    let mut named = Vec::new();
    for (folder, videos) in by_folder {
        for (video, title) in name_videos(folder, &videos) {
            match title {
                Ok(title) => named.push((video, title)),
                Err(reason) => unclear.push(Unclear {
                    path: video.path.clone(),
                    reason,
                }),
            }
        }
    }

    let mut movies = join_versions(&named, files);
    movies.sort_by_cached_key(|movie| (movie.title.to_lowercase(), movie.year));
    unclear.sort_by(|a, b| a.path.cmp(&b.path));

    (movies, unclear)
}

type Named<'a> = (&'a FoundFile, Result<Title, UnclearReason>);

/// Names the videos that sit in one folder.
fn name_videos<'a>(folder: &str, videos: &[&'a FoundFile]) -> Vec<Named<'a>> {
    let folder = title_of_folder(folder);
    let titles: Vec<_> = videos
        .iter()
        .map(|video| read_title(stem(&video.path)))
        .collect();

    let Some(folder) = folder else {
        return videos
            .iter()
            .copied()
            .zip(titles.into_iter().map(or_unclear))
            .collect();
    };

    let is_one_movie = titles
        .iter()
        .all(|title| title.year == titles[0].year && key(&title.name) == key(&titles[0].name));
    if is_one_movie {
        let title = with_folder(&titles[0], &folder);
        return videos
            .iter()
            .map(|video| (*video, or_unclear(title.clone())))
            .collect();
    }

    let has_main = titles
        .iter()
        .any(|title| title.year.is_some() || is_same_movie(title, &folder));
    let largest = videos.iter().map(|video| video.size).max();

    videos
        .iter()
        .copied()
        .zip(titles)
        .map(|(video, title)| {
            let title = if title.year.is_some() {
                Ok(title)
            } else if is_same_movie(&title, &folder) {
                Ok(folder.clone())
            } else if folder.year.is_none() {
                or_unclear(title)
            } else if !has_main && Some(video.size) == largest {
                Ok(folder.clone())
            } else {
                // The folder is named after one movie, and this is not it.
                Err(UnclearReason::BesideMovie)
            };
            (video, title)
        })
        .collect()
}

/// The file is trusted when it has a year, because download names are exact.
/// Without one, the folder is, because a person usually named it.
fn with_folder(file: &Title, folder: &Title) -> Title {
    if file.year.is_some() && !file.name.is_empty() {
        file.clone()
    } else {
        folder.clone()
    }
}

fn is_same_movie(file: &Title, folder: &Title) -> bool {
    let (file, folder) = (key(&file.name), key(&folder.name));

    !file.is_empty() && (file.starts_with(&folder) || folder.starts_with(&file))
}

fn or_unclear(title: Title) -> Result<Title, UnclearReason> {
    if title.name.is_empty() {
        Err(UnclearReason::NoTitle)
    } else {
        Ok(title)
    }
}

/// The title from the nearest folder that has one. `CD1` and `1080p` have none.
fn title_of_folder(folder: &str) -> Option<Title> {
    static NO_TITLE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:(?:cd|dis[ck]|part) ?\d+|new folder.*|movie|video|film|other)$")
            .expect("the pattern is valid")
    });

    folder
        .rsplit('/')
        .filter(|name| !NO_TITLE.is_match(name))
        .map(read_title)
        .find(|title| !title.name.is_empty())
}

/// The folder that holds a copy of a DVD or Blu-ray, if the path is inside one.
fn disc_folder(path: &str) -> Option<&str> {
    let mut end = 0;
    for folder in folders(path) {
        if folder.eq_ignore_ascii_case("VIDEO_TS") || folder.eq_ignore_ascii_case("BDMV") {
            let disc = &path[..end];
            return Some(if disc.is_empty() { folder } else { disc });
        }
        end += folder.len() + usize::from(end > 0);
    }
    None
}

fn join_versions(named: &[(&FoundFile, Title)], files: &[FoundFile]) -> Vec<Movie> {
    let years = Years::of(named.iter().map(|(_, title)| title));
    let mut indexes = HashMap::new();
    let mut movies: Vec<Movie> = Vec::new();
    let mut placed = Vec::new();

    for (video, title) in named {
        let identity = years.identity(title);
        let year = identity.1;
        let index = *indexes.entry(identity).or_insert_with(|| {
            movies.push(Movie {
                title: title.name.clone(),
                year,
                collection: None,
                versions: Vec::new(),
            });
            movies.len() - 1
        });
        placed.push(PlacedVideo {
            path: &video.path,
            place: index,
        });
    }

    let subtitles = assign(of_kind(files, FileKind::Subtitle), &placed, |_| None);
    let sets = sets(&placed);
    for (((video, _), place), subtitles) in named.iter().zip(&placed).zip(subtitles) {
        let movie = &mut movies[place.place];
        movie.versions.push(VideoFile {
            path: video.path.clone(),
            size: video.size,
            modified: video.modified,
            subtitles,
        });
        if movie.collection.is_none() {
            movie.collection = folders(&video.path)
                .next()
                .filter(|top| sets.contains(top))
                .map(collection_name);
        }
    }

    movies
}

/// The top folders that hold more than one movie.
fn sets<'a>(videos: &[PlacedVideo<'a, usize>]) -> HashSet<&'a str> {
    let mut movies_in: HashMap<&str, HashSet<usize>> = HashMap::new();
    for video in videos {
        if let Some(top) = folders(video.path).next() {
            movies_in.entry(top).or_default().insert(video.place);
        }
    }

    movies_in
        .into_iter()
        .filter(|(_, movies)| movies.len() > 1)
        .map(|(top, _)| top)
        .collect()
}
