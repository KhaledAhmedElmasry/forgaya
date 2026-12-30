use rusqlite::{Connection, TransactionBehavior};

use crate::Failure;

/// Every change to the shape of the data, oldest first. Never edit a step that
/// was released: add a new one at the end.
const STEPS: &[&str] = &[
    include_str!("steps/1_library.sql"),
    include_str!("steps/2_catalog.sql"),
    include_str!("steps/3_details.sql"),
    include_str!("steps/4_progress.sql"),
    include_str!("steps/5_account.sql"),
    include_str!("steps/6_played.sql"),
    include_str!("steps/7_guide.sql"),
    include_str!("steps/8_universes.sql"),
    include_str!("steps/9_account_number.sql"),
    include_str!("steps/10_news.sql"),
];

/// Brings the data to the newest shape, or leaves it as it is if a step fails.
pub fn upgrade(connection: &mut Connection) -> Result<(), Failure> {
    if missing_steps(connection)?.is_empty() {
        return Ok(());
    }

    // Another Forgaya may just have done it, so it is looked at again when no other one
    // can write any more.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for step in missing_steps(&transaction)? {
        transaction.execute_batch(step)?;
    }
    transaction.pragma_update(None, "user_version", STEPS.len())?;
    transaction.commit()?;
    Ok(())
}

fn missing_steps(connection: &Connection) -> Result<&'static [&'static str], Failure> {
    let done: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    STEPS.get(done as usize..).ok_or(Failure::NewerApp)
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::thread;

    use super::*;

    // Two Forgayas can start at the same moment after an update.
    #[test]
    fn two_apps_can_bring_the_same_data_up_to_date() {
        for _ in 0..20 {
            let disk = tempfile::tempdir().unwrap();
            let path = disk.path().join("forgaya.db");
            let open = || {
                let connection = Connection::open(&path).unwrap();
                connection
                    .pragma_update(None, "journal_mode", "WAL")
                    .unwrap();
                connection
            };
            open().execute_batch(STEPS[0]).unwrap();
            open().pragma_update(None, "user_version", 1).unwrap();
            let both_are_open = Barrier::new(2);

            thread::scope(|scope| {
                for _ in 0..2 {
                    scope.spawn(|| {
                        let mut connection = open();
                        both_are_open.wait();
                        upgrade(&mut connection).unwrap();
                    });
                }
            });
        }
    }

    #[test]
    fn a_step_that_fails_leaves_the_data_as_it_was() {
        let mut connection = Connection::open_in_memory().unwrap();
        // The second step makes this table too, but not first.
        connection
            .execute_batch(STEPS[0])
            .and_then(|()| connection.execute_batch("CREATE TABLE catalog_parts (a)"))
            .and_then(|()| connection.pragma_update(None, "user_version", 1))
            .unwrap();

        assert!(upgrade(&mut connection).is_err());

        assert!(!connection.table_exists(None, "matches").unwrap());
        connection
            .execute_batch("DROP TABLE catalog_parts")
            .unwrap();
        upgrade(&mut connection).unwrap();
        assert!(connection.table_exists(None, "progress").unwrap());
    }
}
