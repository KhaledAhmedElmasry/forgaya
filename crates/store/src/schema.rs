use rusqlite::Connection;

use crate::Failure;

/// Every change to the shape of the data, oldest first. Never edit a step that
/// was released: add a new one at the end.
const STEPS: &[&str] = &["
    -- One row at most: the folders the viewer chose.
    CREATE TABLE folders (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        main TEXT NOT NULL,
        movies TEXT NOT NULL,
        series TEXT NOT NULL
    ) STRICT;

    -- What the last check found. It can always be read again from the folders.
    CREATE TABLE files (
        kind TEXT NOT NULL CHECK (kind IN ('movies', 'series')),
        path TEXT NOT NULL,
        size INTEGER NOT NULL,
        modified INTEGER NOT NULL,
        PRIMARY KEY (kind, path)
    ) STRICT, WITHOUT ROWID;
    "];

/// Brings the data to the newest shape, step by step.
pub fn upgrade(connection: &mut Connection) -> Result<(), Failure> {
    let done: usize =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))? as usize;
    let steps = STEPS.get(done..).ok_or(Failure::NewerApp)?;

    for (step, number) in steps.iter().zip(done + 1..) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(step)?;
        transaction.pragma_update(None, "user_version", number)?;
        transaction.commit()?;
    }
    Ok(())
}
