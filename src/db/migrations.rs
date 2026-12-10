use crate::error::DbError;
use rusqlite::Connection;

pub fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;")?;
    conn.busy_timeout(std::time::Duration::from_millis(150))?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > 1 {
        return Err(DbError::Validation(format!(
            "Database schema {version} is newer than this player supports"
        )));
    }
    if version == 0 {
        let tx = conn.transaction()?;
        tx.execute_batch(include_str!("../../migrations/001_initial.sql"))?;
        tx.pragma_update(None, "user_version", 1)?;
        tx.commit()?;
    }
    Ok(())
}
