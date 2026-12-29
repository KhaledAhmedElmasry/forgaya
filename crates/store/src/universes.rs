//! What the catalog has of each story world, for telling which series are missing.

use std::collections::HashMap;

use forgaya_actions::{Dated, SavedUniverse};
use forgaya_core::CollectionPart;
use rusqlite::{Connection, params};

use crate::Failure;

pub(crate) type SavedUniverses = HashMap<String, Dated<SavedUniverse>>;

pub(crate) fn read_universes(connection: &Connection) -> Result<SavedUniverses, Failure> {
    let mut universes: SavedUniverses = connection
        .prepare("SELECT name, asked, read_at FROM catalog_universes")?
        .query_map([], |row| {
            let universe = Dated {
                value: SavedUniverse {
                    asked: row.get(1)?,
                    series: Vec::new(),
                },
                read_at: row.get(2)?,
            };
            Ok((row.get(0)?, universe))
        })?
        .collect::<Result<_, _>>()?;

    let mut read = connection.prepare(
        "SELECT universe, id, title, released, poster
         FROM catalog_universe_series ORDER BY universe, position",
    )?;
    let mut rows = read.query([])?;
    while let Some(row) = rows.next()? {
        if let Some(universe) = universes.get_mut(&row.get::<_, String>(0)?) {
            universe.value.series.push(CollectionPart {
                id: row.get(1)?,
                title: row.get(2)?,
                released: row.get(3)?,
                poster: row.get(4)?,
            });
        }
    }
    Ok(universes)
}

pub(crate) fn write_universe(
    connection: &mut Connection,
    name: &str,
    Dated { value, read_at }: &Dated<SavedUniverse>,
) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT OR REPLACE INTO catalog_universes VALUES (?1, ?2, ?3)",
        params![name, value.asked, read_at],
    )?;
    transaction.execute(
        "DELETE FROM catalog_universe_series WHERE universe = ?1",
        [name],
    )?;
    {
        let mut save = transaction.prepare_cached(
            "INSERT INTO catalog_universe_series VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for (position, part) in value.series.iter().enumerate() {
            save.execute(params![
                name,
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
