//! Which title of the catalog each title is, and what the catalog said.

use std::collections::{HashMap, HashSet};

use forgaya_actions::{Dated, MatchStore, SavedCatalog, SavedMatch, SavedUniverse, StoreError};
use forgaya_core::{
    CatalogEpisode, CatalogTitle, Collection, CollectionPart, EpisodePlace, GuideEpisode,
    MatchState, TitleKey, TitleKind,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::account::write_corrected;
use crate::episodes::{read_episodes, read_overviews, write_episodes};
use crate::guides::{read_guides, write_guide};
use crate::universes::{read_universes, write_universe};
use crate::{Failure, SqliteStore};

impl MatchStore for SqliteStore {
    fn catalog(&self) -> Result<SavedCatalog, StoreError> {
        Ok(SavedCatalog {
            matches: read_matches(&self.connection)?,
            titles: read_titles(&self.connection)?,
            collections: read_collections(&self.connection)?,
            incomplete: read_incomplete(&self.connection)?,
            episodes: read_episodes(&self.connection)?,
            guides: read_guides(&self.connection)?,
            universes: read_universes(&self.connection)?,
        })
    }

    fn episode_overviews(
        &self,
        series: &TitleKey,
    ) -> Result<Vec<(EpisodePlace, String)>, StoreError> {
        Ok(read_overviews(&self.connection, series)?)
    }

    fn save_match(&mut self, key: &TitleKey, saved: SavedMatch) -> Result<(), StoreError> {
        Ok(write_match(&mut self.connection, key, saved)?)
    }

    fn save_title(
        &mut self,
        kind: TitleKind,
        title: &Dated<CatalogTitle>,
    ) -> Result<(), StoreError> {
        Ok(write_title(&self.connection, kind, title)?)
    }

    fn save_collection(&mut self, collection: &Dated<Collection>) -> Result<(), StoreError> {
        Ok(write_collection(&mut self.connection, collection)?)
    }

    fn save_episodes(
        &mut self,
        series: u32,
        episodes: &Dated<Vec<CatalogEpisode>>,
    ) -> Result<(), StoreError> {
        Ok(write_episodes(&mut self.connection, series, episodes)?)
    }

    fn save_guide(
        &mut self,
        series: u32,
        guide: &Dated<Vec<GuideEpisode>>,
    ) -> Result<(), StoreError> {
        Ok(write_guide(&mut self.connection, series, guide)?)
    }

    fn save_universe(
        &mut self,
        name: &str,
        universe: &Dated<SavedUniverse>,
    ) -> Result<(), StoreError> {
        Ok(write_universe(&mut self.connection, name, universe)?)
    }

    fn forget_catalog_before(&mut self, time: i64) -> Result<(), StoreError> {
        Ok(forget_before(&mut self.connection, time)?)
    }

    fn forget_all_but_choices(&mut self) -> Result<(), StoreError> {
        Ok(forget_all_but_choices(&mut self.connection)?)
    }
}

fn read_matches(connection: &Connection) -> Result<HashMap<TitleKey, SavedMatch>, Failure> {
    let matches = connection
        .prepare("SELECT kind, name, year, state, catalog_id, decided_at FROM matches")?
        .query_map([], |row| {
            let year = row.get(2)?;
            let key = TitleKey {
                kind: kind_from(&row.get::<_, String>(0)?),
                name: row.get(1)?,
                year: (year != 0).then_some(year),
            };
            let saved = SavedMatch {
                state: state_from(&row.get::<_, String>(3)?),
                id: row.get(4)?,
                decided_at: row.get(5)?,
            };
            Ok((key, saved))
        })?
        .collect::<Result<_, _>>()?;
    Ok(matches)
}

type Titles = HashMap<(TitleKind, u32), Dated<CatalogTitle>>;

fn read_titles(connection: &Connection) -> Result<Titles, Failure> {
    let titles = connection
        .prepare(
            "SELECT kind, id, title, year, poster, collection, read_at,
                overview, backdrop, minutes, last_year
             FROM catalog_titles",
        )?
        .query_map([], |row| {
            let title = Dated {
                value: CatalogTitle {
                    id: row.get(1)?,
                    title: row.get(2)?,
                    year: row.get(3)?,
                    poster: row.get(4)?,
                    collection: row.get(5)?,
                    overview: row.get(7)?,
                    backdrop: row.get(8)?,
                    minutes: row.get(9)?,
                    last_year: row.get(10)?,
                },
                read_at: row.get(6)?,
            };
            let kind = kind_from(&row.get::<_, String>(0)?);
            Ok(((kind, title.value.id), title))
        })?
        .collect::<Result<_, _>>()?;
    Ok(titles)
}

fn read_incomplete(connection: &Connection) -> Result<HashSet<(TitleKind, u32)>, Failure> {
    let titles = connection
        .prepare("SELECT kind, id FROM catalog_titles WHERE NOT is_complete")?
        .query_map([], |row| {
            Ok((kind_from(&row.get::<_, String>(0)?), row.get(1)?))
        })?
        .collect::<Result<_, _>>()?;
    Ok(titles)
}

fn read_collections(connection: &Connection) -> Result<HashMap<u32, Dated<Collection>>, Failure> {
    let mut collections: HashMap<u32, _> = connection
        .prepare("SELECT id, name, poster, read_at FROM catalog_collections")?
        .query_map([], |row| {
            let collection = Dated {
                value: Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    poster: row.get(2)?,
                    parts: Vec::new(),
                },
                read_at: row.get(3)?,
            };
            Ok((collection.value.id, collection))
        })?
        .collect::<Result<_, _>>()?;

    let mut parts = connection.prepare(
        "SELECT collection, id, title, released, poster FROM catalog_parts
         ORDER BY collection, position",
    )?;
    let mut rows = parts.query([])?;
    while let Some(row) = rows.next()? {
        if let Some(collection) = collections.get_mut(&row.get(0)?) {
            collection.value.parts.push(CollectionPart {
                id: row.get(1)?,
                title: row.get(2)?,
                released: row.get(3)?,
                poster: row.get(4)?,
            });
        }
    }
    Ok(collections)
}

fn write_match(
    connection: &mut Connection,
    key: &TitleKey,
    saved: SavedMatch,
) -> Result<(), Failure> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let is_choice = matches!(saved.state, MatchState::Picked | MatchState::Kept);
    if is_choice
        && let Some(before) = id_of(&transaction, key)?
        && Some(before) != saved.id
    {
        write_corrected(&transaction, key, before)?;
    }
    transaction
        .prepare_cached(
            "INSERT INTO matches VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT DO UPDATE SET
                state = excluded.state,
                catalog_id = excluded.catalog_id,
                decided_at = excluded.decided_at
             WHERE excluded.state IN ('picked', 'kept') OR state NOT IN ('picked', 'kept')",
        )?
        .execute(params![
            name_of_kind(key.kind),
            key.name,
            key.year.unwrap_or(0),
            name_of_state(saved.state),
            saved.id,
            saved.decided_at
        ])?;
    transaction.commit()?;
    Ok(())
}

/// The number that a name has in the catalog until now.
fn id_of(connection: &Connection, key: &TitleKey) -> Result<Option<u32>, Failure> {
    let id = connection
        .prepare_cached(
            "SELECT catalog_id FROM matches WHERE kind = ?1 AND name = ?2 AND year = ?3",
        )?
        .query_row(
            params![name_of_kind(key.kind), key.name, key.year.unwrap_or(0)],
            |row| row.get(0),
        )
        .optional()?;
    Ok(id.flatten())
}

fn write_title(
    connection: &Connection,
    kind: TitleKind,
    Dated { value, read_at }: &Dated<CatalogTitle>,
) -> Result<(), Failure> {
    connection
        .prepare_cached(
            "INSERT OR REPLACE INTO catalog_titles (kind, id, title, year, poster, collection,
                read_at, overview, backdrop, minutes, last_year, is_complete)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1)",
        )?
        .execute(params![
            name_of_kind(kind),
            value.id,
            value.title,
            value.year,
            value.poster,
            value.collection,
            read_at,
            value.overview,
            value.backdrop,
            value.minutes,
            value.last_year
        ])?;
    Ok(())
}

fn write_collection(
    connection: &mut Connection,
    Dated { value, read_at }: &Dated<Collection>,
) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT OR REPLACE INTO catalog_collections VALUES (?1, ?2, ?3, ?4)",
        params![value.id, value.name, value.poster, read_at],
    )?;
    transaction.execute(
        "DELETE FROM catalog_parts WHERE collection = ?1",
        [value.id],
    )?;
    {
        let mut save = transaction
            .prepare_cached("INSERT INTO catalog_parts VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
        for (position, part) in value.parts.iter().enumerate() {
            save.execute(params![
                value.id,
                position,
                part.id,
                part.title,
                part.released,
                part.poster
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

fn forget_before(connection: &mut Connection, time: i64) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    transaction.execute("DELETE FROM catalog_titles WHERE read_at < ?1", [time])?;
    transaction.execute("DELETE FROM catalog_collections WHERE read_at < ?1", [time])?;
    transaction.execute("DELETE FROM catalog_episodes WHERE read_at < ?1", [time])?;
    transaction.execute("DELETE FROM catalog_guides WHERE read_at < ?1", [time])?;
    transaction.execute(
        "DELETE FROM catalog_guide_episodes
         WHERE series NOT IN (SELECT series FROM catalog_guides)",
        [],
    )?;
    transaction.execute("DELETE FROM catalog_universes WHERE read_at < ?1", [time])?;
    transaction.execute(
        "DELETE FROM catalog_universe_series
         WHERE universe NOT IN (SELECT name FROM catalog_universes)",
        [],
    )?;
    transaction.execute(
        "DELETE FROM catalog_parts
         WHERE collection NOT IN (SELECT id FROM catalog_collections)",
        [],
    )?;
    transaction.commit()?;
    Ok(())
}

fn forget_all_but_choices(connection: &mut Connection) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "DELETE FROM matches WHERE state NOT IN (?1, ?2)",
        [
            name_of_state(MatchState::Picked),
            name_of_state(MatchState::Kept),
        ],
    )?;
    transaction.execute_batch(
        "DELETE FROM catalog_titles;
         DELETE FROM catalog_collections;
         DELETE FROM catalog_parts;
         DELETE FROM catalog_episodes;
         DELETE FROM catalog_guides;
         DELETE FROM catalog_guide_episodes;
         DELETE FROM catalog_universes;
         DELETE FROM catalog_universe_series;",
    )?;
    transaction.commit()?;
    Ok(())
}

pub(crate) fn name_of_kind(kind: TitleKind) -> &'static str {
    match kind {
        TitleKind::Movie => "movie",
        TitleKind::Series => "series",
    }
}

pub(crate) fn kind_from(name: &str) -> TitleKind {
    if name == "series" {
        TitleKind::Series
    } else {
        TitleKind::Movie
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

/// A state that this app does not know is asked about again.
fn state_from(name: &str) -> MatchState {
    [
        MatchState::Sure,
        MatchState::Picked,
        MatchState::Unsure,
        MatchState::NotFound,
        MatchState::Kept,
    ]
    .into_iter()
    .find(|state| name_of_state(*state) == name)
    .unwrap_or(MatchState::Waiting)
}
