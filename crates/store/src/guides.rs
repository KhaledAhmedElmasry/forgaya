//! All episodes that the catalog has of a series, for telling which are missing.

use std::collections::HashMap;

use forgaya_actions::Dated;
use forgaya_core::GuideEpisode;
use rusqlite::{Connection, params};

use crate::Failure;

pub(crate) type Guides = HashMap<u32, Dated<Vec<GuideEpisode>>>;

pub(crate) fn read_guides(connection: &Connection) -> Result<Guides, Failure> {
    let mut guides: Guides = connection
        .prepare("SELECT series, read_at FROM catalog_guides")?
        .query_map([], |row| {
            let guide = Dated {
                value: Vec::new(),
                read_at: row.get(1)?,
            };
            Ok((row.get(0)?, guide))
        })?
        .collect::<Result<_, _>>()?;

    let mut read = connection.prepare(
        "SELECT series, season, number, title, released
         FROM catalog_guide_episodes ORDER BY series, season, number",
    )?;
    let mut rows = read.query([])?;
    while let Some(row) = rows.next()? {
        if let Some(guide) = guides.get_mut(&row.get(0)?) {
            guide.value.push(GuideEpisode {
                season: row.get(1)?,
                number: row.get(2)?,
                title: row.get(3)?,
                released: row.get(4)?,
            });
        }
    }
    Ok(guides)
}

pub(crate) fn write_guide(
    connection: &mut Connection,
    series: u32,
    Dated { value, read_at }: &Dated<Vec<GuideEpisode>>,
) -> Result<(), Failure> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT OR REPLACE INTO catalog_guides VALUES (?1, ?2)",
        params![series, read_at],
    )?;
    transaction.execute(
        "DELETE FROM catalog_guide_episodes WHERE series = ?1",
        [series],
    )?;
    {
        let mut save = transaction.prepare_cached(
            "INSERT OR REPLACE INTO catalog_guide_episodes VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for episode in value {
            save.execute(params![
                series,
                episode.season,
                episode.number,
                episode.title,
                episode.released
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}
