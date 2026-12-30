//! Who is signed in, and what the account said last.

use std::collections::HashMap;

use forgaya_actions::{
    AccountStore, JoinedChanges, SavedAccount, Saving, StoreError, TitleNumber, WatchChange,
};
use forgaya_core::{
    AccountPlace, AccountVideo, RememberedTitle, RememberedVideo, SentMark, Standing, TitleKey,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

use crate::catalog::{kind_from, name_of_kind};
use crate::progress::{
    episode_from, milliseconds, numbers_of, position_from, read_watch, write_watch,
};
use crate::{Failure, SqliteStore};

impl AccountStore for SqliteStore {
    fn account(&self) -> Result<Option<SavedAccount>, StoreError> {
        Ok(read_account(&self.connection)?)
    }

    fn change_account(
        &mut self,
        change: &dyn Fn(Option<SavedAccount>) -> SavedAccount,
    ) -> Result<SavedAccount, StoreError> {
        Ok(change_account(&mut self.connection, change)?)
    }

    fn remembered(&self) -> Result<HashMap<TitleNumber, RememberedTitle>, StoreError> {
        Ok(read_remembered(&self.connection)?)
    }

    fn corrected(&self) -> Result<HashMap<TitleNumber, String>, StoreError> {
        Ok(read_corrected(&self.connection)?)
    }

    fn forget_titles(&mut self) -> Result<(), StoreError> {
        let transaction = self.connection.transaction().map_err(Failure::from)?;
        forget_titles(&transaction)?;
        transaction.commit().map_err(Failure::from)?;
        Ok(())
    }

    fn save_joined(&mut self, changes: &JoinedChanges) -> Result<Saving, StoreError> {
        Ok(save_joined(&mut self.connection, changes)?)
    }
}

fn read_account(connection: &Connection) -> Result<Option<SavedAccount>, Failure> {
    let account = connection
        .query_row(
            "SELECT email, joining, is_signed_in, has_ended, is_verified, synced_at, starts_at,
                    visit, number
             FROM account",
            [],
            |row| {
                Ok(SavedAccount {
                    email: row.get(0)?,
                    joining: row.get(1)?,
                    is_signed_in: row.get(2)?,
                    has_ended: row.get(3)?,
                    is_verified: row.get(4)?,
                    synced_at: row.get(5)?,
                    starts_at: row.get(6)?,
                    visit: row.get(7)?,
                    number: row.get(8)?,
                })
            },
        )
        .optional()?;
    Ok(account)
}

fn change_account(
    connection: &mut Connection,
    change: &dyn Fn(Option<SavedAccount>) -> SavedAccount,
) -> Result<SavedAccount, Failure> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let before = read_account(&transaction)?;
    let after = change(before.clone());
    if before
        .as_ref()
        .is_some_and(|before| before.email != after.email)
    {
        forget_titles(&transaction)?;
    }
    if before.as_ref() != Some(&after) {
        transaction.execute(
            "INSERT OR REPLACE INTO account (id, email, joining, is_signed_in, has_ended,
                is_verified, synced_at, starts_at, visit, number)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                after.email,
                after.joining,
                after.is_signed_in,
                after.has_ended,
                after.is_verified,
                after.synced_at,
                after.starts_at,
                after.visit,
                after.number
            ],
        )?;
    }
    transaction.commit()?;
    Ok(after)
}

fn forget_titles(transaction: &Transaction) -> Result<(), Failure> {
    transaction.execute_batch(
        "DELETE FROM account_titles;
         DELETE FROM account_videos;
         DELETE FROM corrected;
         DELETE FROM switches;
         DELETE FROM notices;
         DELETE FROM news;",
    )?;
    Ok(())
}

fn read_remembered(
    connection: &Connection,
) -> Result<HashMap<TitleNumber, RememberedTitle>, Failure> {
    let mut titles: HashMap<TitleNumber, RememberedTitle> = connection
        .prepare(
            "SELECT kind, id, standing, removed_after, added_at, added_here
             FROM account_titles",
        )?
        .query_map([], |row| {
            let title = RememberedTitle {
                standing: standing_from(&row.get::<_, String>(2)?, row.get(3)?),
                added_at: row.get(4)?,
                added_here: row.get(5)?,
                ..RememberedTitle::default()
            };
            Ok((number_from(row)?, title))
        })?
        .collect::<Result<_, _>>()?;

    let mut videos = connection.prepare(
        "SELECT kind, id, season, episode, watched, elapsed, length, placed_at, seen_at,
                sent_watched, sent_at, sent_place_at, marked_here, placed_here
         FROM account_videos",
    )?;
    let mut rows = videos.query([])?;
    while let Some(row) = rows.next()? {
        if let Some(title) = titles.get_mut(&number_from(row)?) {
            title
                .videos
                .insert(episode_from(row, 2)?, remembered_from(row)?);
        }
    }
    Ok(titles)
}

fn read_corrected(connection: &Connection) -> Result<HashMap<TitleNumber, String>, Failure> {
    let corrected = connection
        .prepare("SELECT kind, id, name FROM corrected")?
        .query_map([], |row| Ok((number_from(row)?, row.get(2)?)))?
        .collect::<Result<_, _>>()?;
    Ok(corrected)
}

/// The viewer says that a name here is not this title. That matters only for an account that
/// has heard of it.
pub(crate) fn write_corrected(
    transaction: &Transaction,
    name: &TitleKey,
    id: u32,
) -> Result<(), Failure> {
    transaction.execute(
        "INSERT OR REPLACE INTO corrected
         SELECT kind, id, ?3 FROM account_titles WHERE kind = ?1 AND id = ?2",
        params![name_of_kind(name.kind), id, name.name],
    )?;
    Ok(())
}

/// Saves what was joined, if the videos are still as they were then.
fn save_joined(connection: &mut Connection, changes: &JoinedChanges) -> Result<Saving, Failure> {
    // What was watched can not be made again, so it has to be on the disk also after a
    // power cut, before the account hears that it arrived.
    connection.pragma_update(None, "synchronous", "FULL")?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let is_same_visit = read_account(&transaction)?.is_some_and(|account| {
        account.is_signed_in && account.joining.is_none() && account.visit == changes.visit
    });
    if !is_same_visit {
        return Ok(Saving::SignedOut);
    }

    for WatchChange { video, before, .. } in &changes.watches {
        if read_watch(&transaction, video)?.unwrap_or_default() != *before {
            return Ok(Saving::ChangedMeanwhile);
        }
    }
    for WatchChange { video, after, .. } in &changes.watches {
        write_watch(&transaction, video, after)?;
    }
    for (number, title) in &changes.remembered {
        write_remembered(&transaction, *number, title)?;
    }
    for (kind, id) in &changes.corrected {
        transaction.execute(
            "DELETE FROM corrected WHERE kind = ?1 AND id = ?2",
            params![name_of_kind(*kind), id],
        )?;
    }
    transaction.commit()?;
    Ok(Saving::Done)
}

fn write_remembered(
    transaction: &Transaction,
    (kind, id): TitleNumber,
    title: &RememberedTitle,
) -> Result<(), Failure> {
    let kind = name_of_kind(kind);
    let (standing, removed_after) = match title.standing {
        Standing::Sent => ("sent", None),
        Standing::There => ("there", None),
        Standing::Removed { after } => ("removed", Some(after)),
    };
    transaction
        .prepare_cached("INSERT OR REPLACE INTO account_titles VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?
        .execute(params![
            kind,
            id,
            standing,
            removed_after,
            title.added_at,
            title.added_here
        ])?;
    transaction
        .prepare_cached("DELETE FROM account_videos WHERE kind = ?1 AND id = ?2")?
        .execute(params![kind, id])?;

    let mut save = transaction.prepare_cached(
        "INSERT INTO account_videos
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    )?;
    for (
        video,
        RememberedVideo {
            said,
            seen_at,
            sent,
            sent_place,
            marked_here,
            placed_here,
        },
    ) in &title.videos
    {
        let (season, episode) = numbers_of(*video);
        let place = said.place;
        save.execute(params![
            kind,
            id,
            season,
            episode,
            said.watched,
            place.map(|place| milliseconds(place.position.elapsed())),
            place.map(|place| milliseconds(place.position.length())),
            place.map(|place| place.at),
            seen_at,
            sent.map(|sent| sent.watched),
            sent.map(|sent| sent.at),
            sent_place,
            marked_here,
            placed_here
        ])?;
    }
    Ok(())
}

fn number_from(row: &Row) -> rusqlite::Result<TitleNumber> {
    Ok((kind_from(&row.get::<_, String>(0)?), row.get(1)?))
}

fn standing_from(name: &str, removed_after: Option<i64>) -> Standing {
    match name {
        "there" => Standing::There,
        "removed" => Standing::Removed {
            after: removed_after.unwrap_or(0),
        },
        _ => Standing::Sent,
    }
}

fn remembered_from(row: &Row) -> rusqlite::Result<RememberedVideo> {
    let position = position_from(row, 5)?;
    let sent = row.get::<_, Option<bool>>(9)?.zip(row.get(10)?);

    Ok(RememberedVideo {
        said: AccountVideo {
            watched: row.get(4)?,
            place: position
                .zip(row.get(7)?)
                .map(|(position, at)| AccountPlace { position, at }),
        },
        seen_at: row.get(8)?,
        sent: sent.map(|(watched, at)| SentMark { watched, at }),
        sent_place: row.get(11)?,
        marked_here: row.get(12)?,
        placed_here: row.get(13)?,
    })
}
