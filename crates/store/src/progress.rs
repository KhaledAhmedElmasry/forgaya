//! What the viewer watched, and where they stopped.

use std::time::Duration;

use forgaya_actions::{ProgressStore, StoreError};
use forgaya_core::{
    EpisodePlace, PlaybackPosition, Progress, TitleKey, TitleKind, VideoKey, Watch,
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use crate::{Failure, SqliteStore};

impl ProgressStore for SqliteStore {
    fn progress(&self) -> Result<Progress, StoreError> {
        Ok(read_progress(&self.connection)?)
    }

    fn change_watches(
        &mut self,
        videos: &[VideoKey],
        now: i64,
        change: &dyn Fn(Watch, i64) -> Watch,
    ) -> Result<(), StoreError> {
        Ok(change_watches(&mut self.connection, videos, now, change)?)
    }
}

fn read_progress(connection: &Connection) -> Result<Progress, Failure> {
    let videos = connection
        .prepare(
            "SELECT watched, elapsed, length, version, changed_at,
                    kind, name, year, season, episode
             FROM progress",
        )?
        .query_map([], |row| Ok((video_from(row)?, watch_from(row)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Progress { videos })
}

fn change_watches(
    connection: &mut Connection,
    videos: &[VideoKey],
    now: i64,
    change: &dyn Fn(Watch, i64) -> Watch,
) -> Result<(), Failure> {
    // Nothing can bring this back, so it has to be on the disk also after a power cut.
    connection.pragma_update(None, "synchronous", "FULL")?;
    // It takes the right to write before it reads, so nobody writes in between.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let newest: Option<i64> =
        transaction.query_row("SELECT max(changed_at) FROM progress", [], |row| row.get(0))?;
    let now = newest.map_or(now, |newest| now.max(newest.saturating_add(1)));
    {
        let mut read = transaction.prepare_cached(
            "SELECT watched, elapsed, length, version, changed_at FROM progress
             WHERE kind = ?1 AND name = ?2 AND year = ?3 AND season = ?4 AND episode = ?5",
        )?;
        let mut write = transaction.prepare_cached(
            "INSERT OR REPLACE INTO progress
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )?;

        for VideoKey { title, episode } in videos {
            let kind = name_of(title.kind);
            let year = title.year.unwrap_or(0);
            let (season, episode) = episode.map_or((-1, -1), |place| {
                (i32::from(place.season), i32::from(place.episode))
            });

            let before = read
                .query_row(params![kind, title.name, year, season, episode], watch_from)
                .optional()?
                .unwrap_or_default();
            let after = change(before.clone(), now);
            if after == before {
                continue;
            }
            write.execute(params![
                kind,
                title.name,
                year,
                season,
                episode,
                after.watched,
                after
                    .position
                    .map(|position| milliseconds(position.elapsed())),
                after
                    .position
                    .map(|position| milliseconds(position.length())),
                after.version,
                after.changed_at
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

fn watch_from(row: &Row) -> rusqlite::Result<Watch> {
    let elapsed = row.get::<_, Option<u64>>(1)?.map(Duration::from_millis);
    let length = row.get::<_, Option<u64>>(2)?.map(Duration::from_millis);

    Ok(Watch {
        watched: row.get(0)?,
        position: elapsed
            .zip(length)
            .and_then(|(elapsed, length)| PlaybackPosition::new(elapsed, length)),
        version: row.get(3)?,
        changed_at: row.get(4)?,
    })
}

fn video_from(row: &Row) -> rusqlite::Result<VideoKey> {
    let kind = if row.get_ref(5)?.as_str()? == name_of(TitleKind::Series) {
        TitleKind::Series
    } else {
        TitleKind::Movie
    };
    let year = row.get(7)?;
    let season: i32 = row.get(8)?;

    Ok(VideoKey {
        title: TitleKey {
            kind,
            name: row.get(6)?,
            year: (year != 0).then_some(year),
        },
        episode: if season < 0 {
            None
        } else {
            Some(EpisodePlace {
                season: row.get(8)?,
                episode: row.get(9)?,
            })
        },
    })
}

fn name_of(kind: TitleKind) -> &'static str {
    match kind {
        TitleKind::Movie => "movie",
        TitleKind::Series => "series",
    }
}

fn milliseconds(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}
