//! New episodes that the account told of, and what the viewer chose about them.

use forgaya_actions::{NewsStore, Notice, Notices, SavedNews, StoreError, Switch};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::progress::{episode_from, numbers_of};
use crate::{Failure, SqliteStore};

impl NewsStore for SqliteStore {
    fn news(&self) -> Result<SavedNews, StoreError> {
        Ok(read_news(&self.connection)?)
    }

    fn save_news(&mut self, news: &SavedNews) -> Result<(), StoreError> {
        let transaction = self.connection.transaction().map_err(Failure::from)?;
        write_news(&transaction, news)?;
        transaction.commit().map_err(Failure::from)?;
        Ok(())
    }

    fn shows_on_desktop(&self) -> Result<bool, StoreError> {
        let shows = self
            .connection
            .query_row("SELECT notices_on_desktop FROM settings", [], |row| {
                row.get(0)
            })
            .optional()
            .map_err(Failure::from)?;
        Ok(shows.unwrap_or(true))
    }

    fn show_on_desktop(&mut self, shows: bool) -> Result<(), StoreError> {
        self.connection
            .execute("INSERT OR REPLACE INTO settings VALUES (1, ?1)", [shows])
            .map_err(Failure::from)?;
        Ok(())
    }
}

fn read_news(connection: &Connection) -> Result<SavedNews, Failure> {
    let news = connection
        .query_row(
            "SELECT can_notify, unread, told_until FROM news",
            [],
            |row| Ok((row.get::<_, bool>(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((can_notify, unread, told_until)) = news else {
        return Ok(SavedNews::default());
    };

    let switches = connection
        .prepare("SELECT series, is_on, name FROM switches ORDER BY series")?
        .query_map([], |row| {
            Ok(Switch {
                series: row.get(0)?,
                is_on: row.get(1)?,
                name: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let newest = connection
        .prepare(
            "SELECT id, series, title, words, season, episode, episode_name, is_read, made_at
             FROM notices ORDER BY place",
        )?
        .query_map([], |row| {
            Ok(Notice {
                id: row.get(0)?,
                series: row.get(1)?,
                title: row.get(2)?,
                words: row.get(3)?,
                episode: episode_from(row, 4)?,
                episode_name: row.get(6)?,
                is_read: row.get(7)?,
                made_at: row.get(8)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(SavedNews {
        switches: can_notify.then_some(switches),
        notices: Notices { unread, newest },
        told_until,
    })
}

fn write_news(transaction: &Transaction, news: &SavedNews) -> Result<(), Failure> {
    transaction.execute_batch("DELETE FROM switches; DELETE FROM notices;")?;
    transaction.execute(
        "INSERT OR REPLACE INTO news VALUES (1, ?1, ?2, ?3)",
        params![
            news.switches.is_some(),
            news.notices.unread,
            news.told_until
        ],
    )?;
    let mut save = transaction.prepare("INSERT OR REPLACE INTO switches VALUES (?1, ?2, ?3)")?;
    for switch in news.switches.iter().flatten() {
        save.execute(params![switch.series, switch.is_on, switch.name])?;
    }
    let mut save = transaction.prepare(
        "INSERT OR REPLACE INTO notices VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for (place, notice) in news.notices.newest.iter().enumerate() {
        let (season, episode) = numbers_of(notice.episode);
        save.execute(params![
            notice.id,
            place,
            notice.series,
            notice.title,
            notice.words,
            season,
            episode,
            notice.episode_name,
            notice.is_read,
            notice.made_at
        ])?;
    }
    Ok(())
}
