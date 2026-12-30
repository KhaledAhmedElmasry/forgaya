use std::path::PathBuf;

use forgaya_core::{
    CatalogEpisode, CollectionPart, Episode, EpisodePlace, Knowledge, KnownMovie, KnownTitle,
    KnownUniverse, MatchState, MissingEpisodes, MissingSeason, MovieCard, MovieSet, Progress,
    Season, Series, TitleKey, VideoFile, VideoKey, next_episode,
};
use forgaya_store::SavedPosters;
use serde::Serialize;

use super::playing::{PlaceMessage, WatchMessage};
use super::{FoldersMessage, KeyMessage, UnclearMessage};

#[derive(Debug, Serialize)]
pub struct LibraryMessage {
    pub folders: FoldersMessage,
    pub movies: Vec<MovieCardMessage>,
    pub series: Vec<SeriesMessage>,
    pub universes: Vec<UniverseMessage>,
    pub unclear: Vec<UnclearMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MovieCardMessage {
    Movie(MovieMessage),
    Set(SetMessage),
}

#[derive(Debug, Serialize)]
pub struct MovieMessage {
    #[serde(flatten)]
    title: TitleMessage,
    /// Its first file, which no other movie has.
    path: String,
    minutes: Option<u16>,
    watch: WatchMessage,
    versions: Vec<VersionMessage>,
}

/// One copy of a movie or an episode.
#[derive(Debug, Serialize)]
struct VersionMessage {
    path: String,
    size: u64,
}

#[derive(Debug, Serialize)]
pub struct SetMessage {
    /// Tells the sets apart.
    id: String,
    name: String,
    poster: Option<PathBuf>,
    movies: Vec<MovieMessage>,
    /// The parts that the viewer does not have.
    missing: Vec<PartMessage>,
}

/// Series that tell one story world.
#[derive(Debug, Serialize)]
pub struct UniverseMessage {
    name: String,
    /// Those of the viewer.
    series: Vec<KeyMessage>,
    /// Those that the viewer does not have.
    missing: Vec<PartMessage>,
}

/// A movie of a set, or a series of a story world.
#[derive(Debug, Serialize)]
struct PartMessage {
    title: String,
    year: Option<u16>,
    poster: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesMessage {
    #[serde(flatten)]
    title: TitleMessage,
    /// The year it ended.
    last_year: Option<u16>,
    seasons: Vec<SeasonMessage>,
    /// The episode that Continue plays.
    next: Option<PlaceMessage>,
    /// The seasons with episodes that the viewer does not have.
    missing: Vec<MissingSeasonMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MissingSeasonMessage {
    number: u16,
    /// The viewer has nothing of this season.
    is_whole: bool,
    episodes: Vec<MissingEpisodeMessage>,
}

#[derive(Debug, Serialize)]
struct MissingEpisodeMessage {
    number: u16,
    title: Option<String>,
}

/// A movie or a series of the viewer, by its real name if that is known.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleMessage {
    key: KeyMessage,
    title: String,
    year: Option<u16>,
    /// The file of its poster on this computer.
    poster: Option<PathBuf>,
    /// The file of its wide picture.
    backdrop: Option<PathBuf>,
    overview: Option<String>,
    state: &'static str,
    /// The name as it is in the files.
    file_title: String,
    /// The time of its newest file, in milliseconds since 1970.
    added_at: i64,
    /// The viewer took it out of Continue watching.
    is_put_away: bool,
    /// Its number in TMDB, if it is known there.
    tmdb_id: Option<u32>,
}

#[derive(Debug, Serialize)]
struct SeasonMessage {
    number: u16,
    episodes: Vec<EpisodeMessage>,
    /// How many zips it is in, when it is there only as zips.
    zips: usize,
}

#[derive(Debug, Serialize)]
struct EpisodeMessage {
    first: u16,
    last: u16,
    title: Option<String>,
    /// The file of its picture on this computer.
    still: Option<PathBuf>,
    minutes: Option<u16>,
    watch: WatchMessage,
    versions: Vec<VersionMessage>,
}

/// All that is known about the titles, for the messages to take from.
pub struct Shown<'a> {
    pub knowledge: &'a Knowledge,
    pub progress: &'a Progress,
    pub posters: &'a SavedPosters,
    pub missing: &'a MissingEpisodes<'a>,
}

impl Shown<'_> {
    pub fn card(&self, card: MovieCard) -> MovieCardMessage {
        match card {
            MovieCard::Movie(movie) => MovieCardMessage::Movie(self.movie(movie)),
            MovieCard::Set(set) => MovieCardMessage::Set(self.set(set)),
        }
    }

    pub fn series(&self, series: &Series) -> SeriesMessage {
        let key = TitleKey::from(series);
        let known = self.knowledge.about(&key);
        let about = known.about.as_ref();
        let episodes = about
            .and_then(|about| self.knowledge.episodes.get(&about.id))
            .map_or(&[][..], Vec::as_slice);
        let files = series
            .seasons
            .iter()
            .flat_map(|season| &season.episodes)
            .flat_map(|episode| &episode.versions);

        SeriesMessage {
            last_year: about.and_then(|about| about.last_year),
            next: next_episode(series, self.progress).map(PlaceMessage::from),
            seasons: series
                .seasons
                .iter()
                .map(|season| self.season(&key, season, episodes))
                .collect(),
            missing: self
                .missing
                .in_series(series)
                .into_iter()
                .map(MissingSeasonMessage::from)
                .collect(),
            title: self.title(&key, &series.title, series.year, &known, files),
        }
    }

    fn movie(&self, KnownMovie { movie, known }: KnownMovie) -> MovieMessage {
        let key = TitleKey::from(&movie);
        MovieMessage {
            title: self.title(&key, &movie.title, movie.year, &known, &movie.versions),
            minutes: known.about.and_then(|about| about.minutes),
            watch: self.watch(key, None),
            path: movie
                .versions
                .first()
                .map_or_default(|version| version.path.clone()),
            versions: movie
                .versions
                .into_iter()
                .map(VersionMessage::from)
                .collect(),
        }
    }

    fn set(&self, set: MovieSet) -> SetMessage {
        SetMessage {
            id: match set.collection {
                Some(id) => format!("tmdb {id}"),
                None => format!("folder {}", set.name),
            },
            poster: self.posters.file(set.poster.as_ref()),
            name: set.name,
            movies: set
                .movies
                .into_iter()
                .map(|movie| self.movie(movie))
                .collect(),
            missing: set
                .missing
                .into_iter()
                .map(|part| self.part(part))
                .collect(),
        }
    }

    pub fn universe(&self, universe: KnownUniverse) -> UniverseMessage {
        UniverseMessage {
            name: universe.name,
            series: universe.series.into_iter().map(KeyMessage::from).collect(),
            missing: universe
                .missing
                .into_iter()
                .map(|part| self.part(part))
                .collect(),
        }
    }

    fn part(&self, part: CollectionPart) -> PartMessage {
        PartMessage {
            year: part.year(),
            poster: self.posters.file(part.poster.as_ref()),
            title: part.title,
        }
    }

    fn season(&self, key: &TitleKey, season: &Season, about: &[CatalogEpisode]) -> SeasonMessage {
        SeasonMessage {
            number: season.number,
            episodes: season
                .episodes
                .iter()
                .map(|episode| self.episode(key, season.number, episode, about))
                .collect(),
            zips: season.zips.len(),
        }
    }

    fn episode(
        &self,
        key: &TitleKey,
        season: u16,
        episode: &Episode,
        about: &[CatalogEpisode],
    ) -> EpisodeMessage {
        let place = EpisodePlace {
            season,
            episode: episode.first,
        };
        let about = about
            .iter()
            .find(|about| (about.season, about.number) == (season, episode.first));

        EpisodeMessage {
            first: episode.first,
            last: episode.last,
            title: about.and_then(|about| about.title.clone()),
            still: self
                .posters
                .file(about.and_then(|about| about.still.as_ref())),
            minutes: about.and_then(|about| about.minutes),
            watch: self.watch(key.clone(), Some(place)),
            versions: episode
                .versions
                .iter()
                .cloned()
                .map(VersionMessage::from)
                .collect(),
        }
    }

    fn title<'f>(
        &self,
        key: &TitleKey,
        file_title: &str,
        file_year: Option<u16>,
        known: &KnownTitle,
        files: impl IntoIterator<Item = &'f VideoFile>,
    ) -> TitleMessage {
        let about = known.about.as_ref();
        TitleMessage {
            key: key.clone().into(),
            title: about.map_or(file_title, |about| &about.title).to_owned(),
            year: about.and_then(|about| about.year).or(file_year),
            poster: self
                .posters
                .file(about.and_then(|about| about.poster.as_ref())),
            backdrop: self
                .posters
                .file(about.and_then(|about| about.backdrop.as_ref())),
            overview: about.and_then(|about| about.overview.clone()),
            state: name_of_state(known.state),
            file_title: file_title.to_owned(),
            added_at: files
                .into_iter()
                .map(|file| file.modified)
                .max()
                .unwrap_or(0),
            is_put_away: self.progress.is_put_away(key),
            tmdb_id: about.map(|about| about.id),
        }
    }

    fn watch(&self, title: TitleKey, episode: Option<EpisodePlace>) -> WatchMessage {
        self.progress.about(&VideoKey { title, episode }).into()
    }
}

impl SeriesMessage {
    pub fn title(&self) -> &str {
        &self.title.title
    }
}

impl From<MissingSeason> for MissingSeasonMessage {
    fn from(season: MissingSeason) -> Self {
        Self {
            number: season.number,
            is_whole: season.is_whole,
            episodes: season
                .episodes
                .into_iter()
                .map(|episode| MissingEpisodeMessage {
                    number: episode.number,
                    title: episode.title,
                })
                .collect(),
        }
    }
}

impl From<VideoFile> for VersionMessage {
    fn from(file: VideoFile) -> Self {
        Self {
            path: file.path,
            size: file.size,
        }
    }
}

fn name_of_state(state: MatchState) -> &'static str {
    match state {
        MatchState::Waiting => "waiting",
        MatchState::Sure => "sure",
        MatchState::Picked => "picked",
        MatchState::Unsure => "unsure",
        MatchState::NotFound => "notFound",
        MatchState::Kept => "kept",
    }
}
