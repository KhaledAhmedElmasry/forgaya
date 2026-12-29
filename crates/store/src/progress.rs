//! What the viewer watched, and where they stopped.

use std::time::Duration;

use forgaya_actions::{ProgressStore, StoreError};
use forgaya_core::{EpisodePlace, PlaybackPosition, Progress, TitleKey, VideoKey, Watch};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use crate::catalog::{kind_from, name_of_kind};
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

    fn put_away(&mut self, titles: &[TitleKey], now: i64) -> Result<(), StoreError> {
        Ok(put_away(&mut self.connection, titles, now)?)
    }
}

/// The columns that [`watch_from`] reads.
const WATCH: &str = "watched, elapsed, length, version, changed_at, unmarked_at, played_at";

fn read_progress(connection: &Connection) -> Result<Progress, Failure> {
    let videos = connection
        .prepare(&format!(
            "SELECT {WATCH}, kind, name, year, season, episode FROM progress"
        ))?
        .query_map([], |row| Ok((video_from(row)?, watch_from(row)?)))?
        .collect::<Result<_, _>>()?;
    let put_away = connection
        .prepare("SELECT put_away_at, kind, name, year FROM put_away")?
        .query_map([], |row| Ok((title_from(row, 1)?, row.get(0)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Progress { videos, put_away })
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
    let now = after_all(&transaction, now)?;
    for video in videos {
        let before = read_watch(&transaction, video)?.unwrap_or_default();
        let after = change(before.clone(), now);
        if after != before {
            write_watch(&transaction, video, &after)?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// `now`, or a moment after the last thing that was saved, when the clock was set back.
fn after_all(connection: &Connection, now: i64) -> Result<i64, Failure> {
    let newest: Option<i64> = connection.query_row(
        "SELECT max(time) FROM (SELECT max(changed_at) AS time FROM progress
             UNION ALL SELECT max(put_away_at) FROM put_away)",
        [],
        |row| row.get(0),
    )?;
    Ok(newest.map_or(now, |newest| now.max(newest.saturating_add(1))))
}

fn put_away(connection: &mut Connection, titles: &[TitleKey], now: i64) -> Result<(), Failure> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let now = after_all(&transaction, now)?;
    for TitleKey { kind, name, year } in titles {
        transaction.execute(
            "INSERT OR REPLACE INTO put_away VALUES (?1, ?2, ?3, ?4)",
            params![name_of_kind(*kind), name, year.unwrap_or(0), now],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub(crate) fn read_watch(
    connection: &Connection,
    VideoKey { title, episode }: &VideoKey,
) -> Result<Option<Watch>, Failure> {
    let (season, episode) = numbers_of(*episode);
    let watch = connection
        .prepare_cached(&format!(
            "SELECT {WATCH} FROM progress
             WHERE kind = ?1 AND name = ?2 AND year = ?3 AND season = ?4 AND episode = ?5"
        ))?
        .query_row(
            params![
                name_of_kind(title.kind),
                title.name,
                title.year.unwrap_or(0),
                season,
                episode
            ],
            watch_from,
        )
        .optional()?;
    Ok(watch)
}

pub(crate) fn write_watch(
    connection: &Connection,
    VideoKey { title, episode }: &VideoKey,
    watch: &Watch,
) -> Result<(), Failure> {
    let (season, episode) = numbers_of(*episode);
    let position = watch.position;
    connection
        .prepare_cached(
            "INSERT OR REPLACE INTO progress (kind, name, year, season, episode, watched,
                elapsed, length, version, changed_at, unmarked_at, played_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )?
        .execute(params![
            name_of_kind(title.kind),
            title.name,
            title.year.unwrap_or(0),
            season,
            episode,
            watch.watched,
            position.map(|position| milliseconds(position.elapsed())),
            position.map(|position| milliseconds(position.length())),
            watch.version,
            watch.changed_at,
            watch.unmarked_at,
            watch.played_at
        ])?;
    Ok(())
}

fn watch_from(row: &Row) -> rusqlite::Result<Watch> {
    Ok(Watch {
        watched: row.get(0)?,
        position: position_from(row, 1)?,
        version: row.get(3)?,
        changed_at: row.get(4)?,
        unmarked_at: row.get(5)?,
        played_at: row.get(6)?,
    })
}

/// A place in a video, from the column with this number and the one after it.
pub(crate) fn position_from(
    row: &Row,
    column: usize,
) -> rusqlite::Result<Option<PlaybackPosition>> {
    let elapsed = row.get::<_, Option<u64>>(column)?;
    let length = row.get::<_, Option<u64>>(column + 1)?;

    Ok(elapsed.zip(length).and_then(|(elapsed, length)| {
        PlaybackPosition::new(
            Duration::from_millis(elapsed),
            Duration::from_millis(length),
        )
    }))
}

fn video_from(row: &Row) -> rusqlite::Result<VideoKey> {
    Ok(VideoKey {
        title: title_from(row, 7)?,
        episode: episode_from(row, 10)?,
    })
}

/// A title, from the column with this number and the two after it.
fn title_from(row: &Row, column: usize) -> rusqlite::Result<TitleKey> {
    let year = row.get(column + 2)?;
    Ok(TitleKey {
        kind: kind_from(&row.get::<_, String>(column)?),
        name: row.get(column + 1)?,
        year: (year != 0).then_some(year),
    })
}

/// The season and the episode as they are saved. A movie has -1 for both.
pub(crate) fn numbers_of(episode: Option<EpisodePlace>) -> (i32, i32) {
    episode.map_or((-1, -1), |place| {
        (i32::from(place.season), i32::from(place.episode))
    })
}

/// An episode, from the column with this number and the one after it.
pub(crate) fn episode_from(row: &Row, column: usize) -> rusqlite::Result<Option<EpisodePlace>> {
    if row.get::<_, i32>(column)? < 0 {
        return Ok(None);
    }
    Ok(Some(EpisodePlace {
        season: row.get(column)?,
        episode: row.get(column + 1)?,
    }))
}

/// SQLite has no larger number than this one, and refuses to save it.
const MOST: u64 = i64::MAX.unsigned_abs();

pub(crate) fn milliseconds(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).map_or(MOST, |time| time.min(MOST))
}
