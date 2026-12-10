use rusqlite::Connection;

// Each entry upgrades the database from the version before it; the position
// in the list is the version it produces, stored in SQLite's user_version.
const MIGRATIONS: &[&str] = &["CREATE TABLE snapshot (
    account  TEXT    NOT NULL,
    kind     TEXT    NOT NULL,
    json     TEXT    NOT NULL,
    saved_at INTEGER NOT NULL,
    PRIMARY KEY (account, kind)
) STRICT"];

pub(crate) fn migrate(connection: &mut Connection) -> rusqlite::Result<()> {
    let current: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (version, sql) in (1..).zip(MIGRATIONS).skip_while(|(v, _)| *v <= current) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}
