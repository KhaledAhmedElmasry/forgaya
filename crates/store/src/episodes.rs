//! What the catalog said about the episodes of the viewer's series.

use std::collections::HashMap;

use forgaya_actions::Dated;
use forgaya_core::CatalogEpisode;
use rusqlite::{Connection, params};

use crate::Failure;

pub(crate) type Episodes = HashMap<u32, Vec<Dated<CatalogEpisode>>>;

pub(crate) fn read_episodes(connection: &Connection) -> Result<Episodes, Failure> {
    let mut read = connection.prepare(
        "SELECT series, season, number, title, overview, still, minutes, read_at
         FROM catalog_episodes ORDER BY series, season, number",
    )?;
    let mut rows = read.query([])?;
    let mut episodes = Episodes::new();
    while let Some(row) = rows.next()? {
        episodes.entry(row.get(0)?).or_default().push(Dated {
            value: CatalogEpisode {
                season: row.get(1)?,
                number: row.get(2)?,
                title: row.get(3)?,
                overview: row.get(4)?,
                still: row.get(5)?,
                minutes: row.get(6)?,
            },
            read_at: row.get(7)?,
        });
    }
    Ok(episodes)
}

pub(crate) fn write_episodes(
    connection: &mut Connection,
    series: u32,
    Dated { value, read_at }: &Dated<Vec<CatalogEpisode>>,
) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    {
        let mut save = transaction.prepare_cached(
            "INSERT OR REPLACE INTO catalog_episodes VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?;
        for episode in value {
            save.execute(params![
                series,
                episode.season,
                episode.number,
                episode.title,
                episode.overview,
                episode.still,
                episode.minutes,
                read_at
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}
