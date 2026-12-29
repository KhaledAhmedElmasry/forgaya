//! What TMDB could have said about the made-up library, and what a viewer could have
//! watched of it. The texts are as long as those of TMDB.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;

use forgaya_actions::{Dated, MatchStore, ProgressStore, SavedMatch};
use forgaya_core::{
    CatalogEpisode, CatalogTitle, Collection, CollectionPart, EpisodePlace, GuideEpisode, Library,
    MatchState, PlaybackPosition, Series, TitleKey, TitleKind, VideoKey, Watch,
};
use forgaya_store::SqliteStore;

const SENTENCE: &str = "A quiet keeper of an old lighthouse finds a letter that was never sent, \
    and follows it across the bay to people who would rather forget. ";

type Done = Result<(), Box<dyn Error>>;

/// Saves the details of every title and an empty file for each picture. A third of the
/// videos are watched or started.
pub fn save(library: &Library, store: &mut SqliteStore, posters: &Path, now: i64) -> Done {
    fs::create_dir_all(posters)?;
    let mut catalog = Catalog {
        store,
        posters,
        now,
        id: 0,
    };
    let mut videos = Vec::new();

    let mut sets: BTreeMap<&str, Vec<CollectionPart>> = BTreeMap::new();
    for movie in &library.movies {
        let set = movie.collection.as_deref();
        let number = set.map(|name| set_number(library, name));
        let about = catalog.title(&movie.into(), &movie.title, movie.year, number)?;
        if let Some(name) = set {
            sets.entry(name).or_default().push(CollectionPart {
                id: about.id,
                title: about.title,
                released: movie.year.map(|year| format!("{year}-05-01")),
                poster: about.poster,
            });
        }
        videos.push(VideoKey {
            title: movie.into(),
            episode: None,
        });
    }
    for (name, parts) in sets {
        catalog.set(set_number(library, name), name, parts)?;
    }
    for series in &library.series {
        let about = catalog.title(&series.into(), &series.title, series.year, None)?;
        catalog.episodes(about.id, series)?;
        videos.extend(places(series).map(|place| VideoKey {
            title: series.into(),
            episode: Some(place),
        }));
    }
    watch(store, &videos, now)
}

fn watch(store: &mut SqliteStore, videos: &[VideoKey], now: i64) -> Done {
    let started: Vec<_> = videos.iter().step_by(30).cloned().collect();
    let watched: Vec<_> = videos
        .iter()
        .enumerate()
        .filter(|(number, _)| number % 30 != 0 && number % 3 == 0)
        .map(|(_, video)| video.clone())
        .collect();
    let position = PlaybackPosition::new(Duration::from_mins(17), Duration::from_mins(45))
        .ok_or("the position is not in the video")?;

    store.change_watches(&watched, now - 60, &|watch: Watch, at| {
        watch.marked(true, at)
    })?;
    store.change_watches(&started, now, &|watch: Watch, at| {
        watch.reached(position, "Made Up/A copy that was played.mkv", at)
    })?;
    Ok(())
}

/// The number of a set is the place of its first movie.
fn set_number(library: &Library, name: &str) -> u32 {
    let place = library
        .movies
        .iter()
        .position(|movie| movie.collection.as_deref() == Some(name));
    1_000_000 + u32::try_from(place.unwrap_or(0)).unwrap_or(0)
}

fn places(series: &Series) -> impl Iterator<Item = EpisodePlace> {
    series.seasons.iter().flat_map(|season| {
        season.episodes.iter().map(|episode| EpisodePlace {
            season: season.number,
            episode: episode.first,
        })
    })
}

struct Catalog<'a> {
    store: &'a mut SqliteStore,
    posters: &'a Path,
    now: i64,
    id: u32,
}

impl Catalog<'_> {
    fn title(
        &mut self,
        key: &TitleKey,
        title: &str,
        year: Option<u16>,
        collection: Option<u32>,
    ) -> Result<CatalogTitle, Box<dyn Error>> {
        self.id += 1;
        let about = CatalogTitle {
            id: self.id,
            title: title.to_owned(),
            year: year.or(Some(2011)),
            poster: Some(self.picture("poster", self.id)?),
            collection,
            overview: Some(SENTENCE.repeat(2)),
            backdrop: Some(self.picture("backdrop", self.id)?),
            minutes: (key.kind == TitleKind::Movie).then_some(124),
            last_year: None,
        };
        self.store
            .save_title(key.kind, &self.dated(about.clone()))?;
        self.store.save_match(
            key,
            SavedMatch {
                state: MatchState::Sure,
                id: Some(self.id),
                decided_at: self.now,
            },
        )?;
        Ok(about)
    }

    /// Each set has one part that is not there.
    fn set(&mut self, id: u32, name: &str, mut parts: Vec<CollectionPart>) -> Done {
        parts.push(CollectionPart {
            id: id + 1_000_000,
            title: format!("{name} the last one"),
            released: Some("2019-05-01".to_owned()),
            poster: Some(self.picture("poster", id + 1_000_000)?),
        });
        let set = Collection {
            id,
            name: format!("{name} Collection"),
            poster: Some(self.picture("poster", id)?),
            parts,
        };
        Ok(self.store.save_collection(&self.dated(set))?)
    }

    fn episodes(&mut self, id: u32, series: &Series) -> Done {
        let episodes = places(series)
            .map(|place| {
                let number = u32::from(place.season) * 1000 + u32::from(place.episode);
                Ok(CatalogEpisode {
                    season: place.season,
                    number: place.episode,
                    title: Some(format!("The letter of the keeper, {number}")),
                    overview: Some(SENTENCE.repeat(2)),
                    still: Some(self.picture("still", id * 100_000 + number)?),
                    minutes: Some(45),
                })
            })
            .collect::<Result<_, Box<dyn Error>>>()?;
        self.store.save_episodes(id, &self.dated(episodes))?;
        self.guide(id, series)
    }

    /// Each season has one more episode than the viewer does.
    fn guide(&mut self, id: u32, series: &Series) -> Done {
        let episode = |season, number| GuideEpisode {
            season,
            number,
            title: Some(format!("The letter of the keeper, {number}")),
            released: Some("2011-05-01".to_owned()),
        };
        let there = places(series).map(|place| episode(place.season, place.episode));
        let others = series
            .seasons
            .iter()
            .filter_map(|season| Some(episode(season.number, season.episodes.last()?.last + 1)));
        let guide = there.chain(others).collect();
        Ok(self.store.save_guide(id, &self.dated(guide))?)
    }

    fn dated<T>(&self, value: T) -> Dated<T> {
        Dated {
            value,
            read_at: self.now,
        }
    }

    /// Its name is as long as one of TMDB.
    fn picture(&self, kind: &str, number: u32) -> Result<String, Box<dyn Error>> {
        let name = format!("{kind}{number:0>width$}.jpg", width = 27 - kind.len());
        File::create(self.posters.join(&name))?;
        Ok(format!("/{name}"))
    }
}
