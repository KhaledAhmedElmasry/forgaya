use rusqlite::Connection;

use crate::Failure;

/// Every change to the shape of the data, oldest first. Never edit a step that
/// was released: add a new one at the end.
const STEPS: &[&str] = &[
    include_str!("steps/1_library.sql"),
    include_str!("steps/2_catalog.sql"),
    include_str!("steps/3_details.sql"),
    include_str!("steps/4_progress.sql"),
];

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
