use std::collections::{BTreeMap, HashMap};

use super::files::{folders, of_kind};
use super::subtitles::{PlacedVideo, assign};
use super::years::Years;
use super::{Episode, FileKind, FoundFile, Season, Series, Unclear, UnclearReason, VideoFile};
use crate::names::{
    EpisodeCode, Title, bare_episode, episode_code, season_of_folder, series_title, stem,
};

/// Sorts the files of the series folder.
pub(super) fn sort(files: &[FoundFile]) -> (Vec<Series>, Vec<Unclear>) {
    let videos: Vec<_> = of_kind(files, FileKind::Video).collect();
    let zips: Vec<_> = of_kind(files, FileKind::Archive).collect();
    let mut shelf = Shelf::new(videos.iter().chain(&zips).map(|file| file.path.as_str()));
    let mut unclear = Vec::new();

    let mut placed = Vec::new();
    let mut about = Vec::new();
    for video in videos {
        let series = shelf.series_of(&video.path);
        match place(&video.path, &shelf.all[series].title) {
            Ok(place) => {
                placed.push(PlacedVideo {
                    path: video.path.as_str(),
                    place: (series, place),
                });
                about.push((video.size, video.modified));
            }
            Err(reason) => unclear.push(Unclear {
                path: video.path.clone(),
                reason,
            }),
        }
    }
    split_joined_numbers(&mut placed);

    let subtitles = assign(of_kind(files, FileKind::Subtitle), &placed, |path| {
        let series = shelf.known_series_of(path)?;
        let place = place(path, &shelf.all[series].title).ok()?;
        Some((
            series,
            Place {
                is_bare: false,
                ..place
            },
        ))
    });
    for ((video, (size, modified)), subtitles) in placed.iter().zip(about).zip(subtitles) {
        let (series, place) = video.place;
        shelf.all[series]
            .seasons
            .entry(place.season)
            .or_default()
            .episodes
            .entry((place.first, place.last))
            .or_default()
            .push(VideoFile {
                path: video.path.to_owned(),
                size,
                modified,
                subtitles,
            });
    }

    for zip in zips {
        let series = shelf.series_of(&zip.path);
        let season = season_of_folder(stem(&zip.path)).or_else(|| season_of_path(&zip.path));
        match season {
            Some(season) => shelf.all[series]
                .seasons
                .entry(season)
                .or_default()
                .zips
                .push(zip.path.clone()),
            None => unclear.push(Unclear {
                path: zip.path.clone(),
                reason: UnclearReason::Zipped,
            }),
        }
    }

    unclear.sort_by(|a, b| a.path.cmp(&b.path));
    (shelf.into_series(), unclear)
}

/// Where an episode sits in its series.
#[derive(Clone, Copy, PartialEq)]
struct Place {
    season: u16,
    first: u16,
    last: u16,
    /// The number stood alone, so `102` may mean season 1, episode 2.
    is_bare: bool,
}

fn place(path: &str, series: &str) -> Result<Place, UnclearReason> {
    let name = stem(path);
    let folder = folders(path).next_back();

    let mut is_bare = false;
    let code = episode_code(name)
        .or_else(|| {
            let episode = bare_episode(name, series)?;
            is_bare = true;
            Some(EpisodeCode {
                season: None,
                first: episode,
                last: episode,
            })
        })
        .or_else(|| episode_code(folder?))
        .ok_or(UnclearReason::NoEpisode)?;

    let sits_in_the_series = folders(path).count() <= 1;
    let season = code
        .season
        .or_else(|| season_of_path(path))
        .or_else(|| {
            let is_own_folder = folder.is_some_and(|folder| episode_code(folder).is_some());
            (sits_in_the_series || is_own_folder).then_some(1)
        })
        .ok_or(UnclearReason::NoSeason)?;

    Ok(Place {
        season,
        first: code.first,
        last: code.last,
        is_bare,
    })
}

/// The season from the nearest folder that names one.
fn season_of_path(path: &str) -> Option<u16> {
    folders(path).rev().find_map(season_of_folder)
}

/// Old names write season 1, episode 2 as `102`. That is taken so only when
/// every number in the season fits it, because a long series reaches 102 too.
fn split_joined_numbers(videos: &mut [PlacedVideo<(usize, Place)>]) {
    let mut fits: HashMap<(usize, u16), bool> = HashMap::new();
    for video in videos.iter() {
        let (series, place) = video.place;
        let fit = place.is_bare
            && place.season > 0
            && place.first / 100 == place.season
            && !place.first.is_multiple_of(100);
        fits.entry((series, place.season))
            .and_modify(|all| *all &= fit)
            .or_insert(fit);
    }

    for video in videos {
        let (series, place) = &mut video.place;
        if fits[&(*series, place.season)] {
            place.first %= 100;
            place.last %= 100;
        }
        // Subtitles are matched by place, and may write the number another way.
        place.is_bare = false;
    }
}

/// The series found so far, and which top folders belong to each.
struct Shelf {
    years: Years,
    indexes: HashMap<(String, Option<u16>), usize>,
    all: Vec<SeriesDraft>,
}

struct SeriesDraft {
    title: String,
    year: Option<u16>,
    seasons: BTreeMap<u16, SeasonDraft>,
}

#[derive(Default)]
struct SeasonDraft {
    episodes: BTreeMap<(u16, u16), Vec<VideoFile>>,
    zips: Vec<String>,
}

impl Shelf {
    fn new<'a>(paths: impl Iterator<Item = &'a str>) -> Self {
        let titles: Vec<_> = paths.map(title_of_path).collect();

        Self {
            years: Years::of(&titles),
            indexes: HashMap::new(),
            all: Vec::new(),
        }
    }

    fn series_of(&mut self, path: &str) -> usize {
        let title = title_of_path(path);
        let identity = self.years.identity(&title);
        let year = identity.1;

        let index = *self.indexes.entry(identity).or_insert_with(|| {
            self.all.push(SeriesDraft {
                title: title.name,
                year,
                seasons: BTreeMap::new(),
            });
            self.all.len() - 1
        });

        // The folder often lacks the year that its episodes have.
        let series = &mut self.all[index];
        series.year = series.year.or_else(|| series_title(stem(path)).year);
        index
    }

    fn known_series_of(&self, path: &str) -> Option<usize> {
        self.indexes
            .get(&self.years.identity(&title_of_path(path)))
            .copied()
    }

    fn into_series(self) -> Vec<Series> {
        let mut series: Vec<_> = self
            .all
            .into_iter()
            .filter(|draft| !draft.seasons.is_empty())
            .map(|draft| Series {
                title: draft.title,
                year: draft.year,
                seasons: draft
                    .seasons
                    .into_iter()
                    .map(|(number, season)| season.finish(number))
                    .collect(),
            })
            .collect();

        series.sort_by_cached_key(|series| (series.title.to_lowercase(), series.year));
        series
    }
}

impl SeasonDraft {
    fn finish(self, number: u16) -> Season {
        // A zip of a season that is already there as videos is only a copy.
        let zips = if self.episodes.is_empty() {
            self.zips
        } else {
            Vec::new()
        };

        Season {
            number,
            episodes: self
                .episodes
                .into_iter()
                .map(|((first, last), versions)| Episode {
                    first,
                    last,
                    versions,
                })
                .collect(),
            zips,
        }
    }
}

/// The title is the name of the top folder, or of a file outside any folder.
fn title_of_path(path: &str) -> Title {
    series_title(folders(path).next().unwrap_or_else(|| stem(path)))
}
