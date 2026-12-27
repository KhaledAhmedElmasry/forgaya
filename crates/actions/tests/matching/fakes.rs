use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

use forgaya_actions::{
    CatalogError, Dated, MatchStore, PosterError, PosterFolder, SavedCatalog, SavedMatch,
    SearchHit, StoreError, TitleCatalog, TitleDetails,
};
use forgaya_core::{Candidate, CatalogTitle, Collection, TitleKey, TitleKind};

/// A catalog kept in memory. It writes down everything it is asked.
#[derive(Default)]
pub struct FakeCatalog {
    pub movies: Vec<TitleDetails>,
    pub series: Vec<TitleDetails>,
    pub collections: HashMap<u32, Collection>,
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

    fn poster(&self, name: &str) -> Result<Vec<u8>, CatalogError> {
        self.ask(format!("poster {name}"))?;
        Ok(name.as_bytes().to_vec())
    }
}

#[derive(Default)]
pub struct FakePosters(pub Mutex<BTreeSet<String>>);

impl FakePosters {
    pub fn names(&self) -> Vec<String> {
        self.0.lock().unwrap().iter().cloned().collect()
    }
}

impl PosterFolder for FakePosters {
    fn has(&self, name: &str) -> bool {
        self.0.lock().unwrap().contains(name)
    }

    fn save(&self, name: &str, picture: &[u8]) -> Result<(), PosterError> {
        assert_eq!(picture, name.as_bytes());
        self.0.lock().unwrap().insert(name.to_owned());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeMatches(pub SavedCatalog);

impl MatchStore for FakeMatches {
    fn catalog(&self) -> Result<SavedCatalog, StoreError> {
        Ok(self.0.clone())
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
