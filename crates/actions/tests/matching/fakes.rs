use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use forgaya_actions::{
    CatalogError, Dated, MatchStore, PictureKind, PosterError, PosterFolder, SavedCatalog,
    SavedMatch, SavedUniverse, SearchHit, SeriesDetails, StoreError, TitleCatalog, TitleDetails,
};
use forgaya_core::{
    Candidate, CatalogEpisode, CatalogTitle, Collection, EpisodePlace, GuideEpisode, TitleKey,
    TitleKind,
};

/// A catalog kept in memory. It writes down everything it is asked.
#[derive(Default)]
pub struct FakeCatalog {
    pub movies: Vec<TitleDetails>,
    pub series: Vec<TitleDetails>,
    pub collections: HashMap<u32, Collection>,
    /// The episodes of each series.
    pub episodes: HashMap<u32, Vec<CatalogEpisode>>,
    /// These pictures can not be reached.
    pub broken_pictures: Vec<String>,
    /// A search still finds these, but they were removed.
    pub removed: Vec<u32>,
    pub asked: Mutex<Vec<String>>,
    /// After this many questions every answer is this problem.
    pub breaks: Option<(usize, CatalogError)>,
}

impl FakeCatalog {
    pub fn with_movies(movies: Vec<TitleDetails>) -> Self {
        Self {
            movies,
            ..Self::default()
        }
    }

    pub fn questions(&self) -> Vec<String> {
        let mut asked = self.asked.lock().unwrap().clone();
        asked.sort();
        asked
    }

    /// Forgets what it was asked, and tells it in the order of the questions.
    pub fn take_questions(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.lock().unwrap())
    }

    /// How many questions got the problem as their answer.
    pub fn failed(&self) -> usize {
        let asked = self.asked.lock().unwrap().len();
        let answers = self.breaks.as_ref().map_or(asked, |(answers, _)| *answers);
        asked - answers
    }

    fn ask(&self, question: String) -> Result<(), CatalogError> {
        let mut asked = self.asked.lock().unwrap();
        asked.push(question);
        match &self.breaks {
            Some((after, problem)) if asked.len() > *after => Err(problem.clone()),
            _ => Ok(()),
        }
    }

    fn all(&self, kind: TitleKind) -> &[TitleDetails] {
        match kind {
            TitleKind::Movie => &self.movies,
            TitleKind::Series => &self.series,
        }
    }
}

impl TitleCatalog for FakeCatalog {
    /// Like TMDB: any title or other name that shares a word with the search.
    fn search(
        &self,
        kind: TitleKind,
        title: &str,
        year: Option<u16>,
    ) -> Result<Vec<SearchHit>, CatalogError> {
        self.ask(match year {
            Some(year) => format!("search {title} {year}"),
            None => format!("search {title}"),
        })?;
        let has_the_words = |name: &String| {
            let name = name.to_lowercase().replace(':', " ");
            title
                .to_lowercase()
                .split_whitespace()
                .all(|word| name.split_whitespace().any(|other| other == word))
        };

        Ok(self
            .all(kind)
            .iter()
            .filter(|entry| year.is_none() || entry.candidate.year == year)
            .filter(|entry| {
                has_the_words(&entry.candidate.title)
                    || entry.candidate.other_titles.iter().any(has_the_words)
            })
            .map(|entry| SearchHit {
                candidate: Candidate {
                    other_titles: Vec::new(),
                    last_season: None,
                    ..entry.candidate.clone()
                },
                released: entry.about.year.map(|year| format!("{year}-01-01")),
                poster: entry.about.poster.clone(),
            })
            .collect())
    }

    fn title(&self, kind: TitleKind, id: u32) -> Result<TitleDetails, CatalogError> {
        self.ask(format!("title {id}"))?;
        self.all(kind)
            .iter()
            .find(|entry| entry.about.id == id && !self.removed.contains(&id))
            .cloned()
            .ok_or(CatalogError::Gone)
    }

    fn collection(&self, id: u32) -> Result<Collection, CatalogError> {
        self.ask(format!("collection {id}"))?;
        self.collections.get(&id).cloned().ok_or(CatalogError::Gone)
    }

    fn series(&self, id: u32, seasons: &[u16]) -> Result<SeriesDetails, CatalogError> {
        self.ask(format!("series {id} {seasons:?}"))?;
        let entry = self
            .series
            .iter()
            .find(|entry| entry.about.id == id && !self.removed.contains(&id))
            .ok_or(CatalogError::Gone)?;
        Ok(SeriesDetails {
            about: entry.about.clone(),
            episodes: self
                .episodes
                .get(&id)
                .into_iter()
                .flatten()
                .filter(|episode| seasons.contains(&episode.season))
                .cloned()
                .collect(),
        })
    }

    fn guide(&self, id: u32) -> Result<Vec<GuideEpisode>, CatalogError> {
        self.ask(format!("guide {id}"))?;
        if self.removed.contains(&id) {
            return Err(CatalogError::Gone);
        }
        let episodes = self.episodes.get(&id).into_iter().flatten();
        Ok(episodes
            .map(|episode| GuideEpisode {
                season: episode.season,
                number: episode.number,
                title: episode.title.clone(),
                released: Some("2020-01-01".to_owned()),
            })
            .collect())
    }

    fn picture(&self, kind: PictureKind, name: &str) -> Result<Vec<u8>, CatalogError> {
        let kind = format!("{kind:?}").to_lowercase();
        self.ask(format!("{kind} {name}"))?;
        if self.broken_pictures.iter().any(|broken| broken == name) {
            return Err(CatalogError::Unreachable);
        }
        Ok(name.as_bytes().to_vec())
    }
}

/// Pictures by their names, with the time when each was saved.
#[derive(Default)]
pub struct FakePosters {
    pub now: i64,
    pictures: Mutex<BTreeMap<String, i64>>,
}

impl FakePosters {
    pub fn names(&self) -> Vec<String> {
        self.pictures.lock().unwrap().keys().cloned().collect()
    }

    pub fn lose(&self, name: &str) {
        self.pictures.lock().unwrap().remove(name).unwrap();
    }
}

impl PosterFolder for FakePosters {
    fn saved_at(&self, name: &str) -> Option<i64> {
        self.pictures.lock().unwrap().get(name).copied()
    }

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError> {
        assert_eq!(picture, name.as_bytes());
        self.pictures
            .lock()
            .unwrap()
            .insert(name.to_owned(), self.now);
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeMatches(pub SavedCatalog);

impl MatchStore for FakeMatches {
    fn catalog(&self) -> Result<SavedCatalog, StoreError> {
        Ok(self.0.clone())
    }

    fn episode_overviews(&self, _: &TitleKey) -> Result<Vec<(EpisodePlace, String)>, StoreError> {
        unreachable!("matching never shows them")
    }

    fn save_match(&mut self, key: &TitleKey, saved: SavedMatch) -> Result<(), StoreError> {
        self.0.matches.insert(key.clone(), saved);
        Ok(())
    }

    fn save_title(
        &mut self,
        kind: TitleKind,
        title: &Dated<CatalogTitle>,
    ) -> Result<(), StoreError> {
        self.0.titles.insert((kind, title.value.id), title.clone());
        self.0.incomplete.remove(&(kind, title.value.id));
        Ok(())
    }

    fn save_episodes(
        &mut self,
        series: u32,
        episodes: &Dated<Vec<CatalogEpisode>>,
    ) -> Result<(), StoreError> {
        let saved = self.0.episodes.entry(series).or_default();
        for episode in &episodes.value {
            saved.retain(|known| {
                (known.value.season, known.value.number) != (episode.season, episode.number)
            });
            saved.push(Dated {
                value: episode.clone(),
                read_at: episodes.read_at,
            });
        }
        Ok(())
    }

    fn save_guide(
        &mut self,
        series: u32,
        guide: &Dated<Vec<GuideEpisode>>,
    ) -> Result<(), StoreError> {
        self.0.guides.insert(series, guide.clone());
        Ok(())
    }

    fn save_universe(
        &mut self,
        name: &str,
        universe: &Dated<SavedUniverse>,
    ) -> Result<(), StoreError> {
        self.0.universes.insert(name.to_owned(), universe.clone());
        Ok(())
    }

    fn save_collection(&mut self, collection: &Dated<Collection>) -> Result<(), StoreError> {
        self.0
            .collections
            .insert(collection.value.id, collection.clone());
        Ok(())
    }

    fn forget_all_but_choices(&mut self) -> Result<(), StoreError> {
        unreachable!("matching never forgets by itself")
    }

    fn forget_catalog_before(&mut self, _time: i64) -> Result<(), StoreError> {
        unreachable!("matching never forgets by itself")
    }
}

/// A title in the catalog, with a poster named after its number.
pub fn entry(id: u32, title: &str, year: u16) -> TitleDetails {
    TitleDetails {
        about: CatalogTitle {
            id,
            title: title.to_owned(),
            year: Some(year),
            poster: Some(format!("/{id}.jpg")),
            collection: None,
            ..CatalogTitle::default()
        },
        candidate: Candidate {
            id,
            title: title.to_owned(),
            original_title: title.to_owned(),
            year: Some(year),
            votes: 100,
            ..Candidate::default()
        },
    }
}

/// An episode in the catalog, with a picture named after its place.
pub fn episode(season: u16, number: u16) -> CatalogEpisode {
    CatalogEpisode {
        season,
        number,
        title: Some(format!("Part {number} of season {season}")),
        overview: Some("Something happens.".to_owned()),
        still: Some(format!("/s{season}e{number}.jpg")),
        minutes: Some(42),
    }
}
