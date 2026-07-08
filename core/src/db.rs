use std::path::Path;

use rusqlite::Connection;

use crate::Result;

const SCHEMA: &str = include_str!("schema.sql");

/// Open (or create) the Ledger at `path` and apply the schema.
/// The schema is idempotent (`IF NOT EXISTS`), so this doubles as migration v1.
pub fn open<P: AsRef<Path>>(path: P) -> Result<Connection> {
    let conn = Connection::open(path)?;
    init(&conn)?;
    Ok(conn)
}

/// In-memory Ledger, used by tests and the browser-mock bridge.
pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    init(&conn)?;
    Ok(conn)
}

fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA)?;
    Ok(())
}

/// XP → level. Level 1 starts at 0 XP; each level costs 100 more than the last
/// (level 2 at 100, level 3 at 300, level 4 at 600 …  cumulative 100·n·(n−1)/2).
pub fn level_for_xp(xp: i64) -> i64 {
    let mut level = 1;
    while xp >= 100 * level * (level + 1) / 2 {
        level += 1;
    }
    level
}

/// XP still needed to reach the next level.
pub fn xp_to_next_level(xp: i64) -> i64 {
    let level = level_for_xp(xp);
    100 * level * (level + 1) / 2 - xp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_applies_cleanly_twice() {
        let conn = open_in_memory().unwrap();
        init(&conn).unwrap(); // idempotent
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(n >= 20, "expected all ledger tables, got {n}");
    }

    #[test]
    fn level_math() {
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(99), 1);
        assert_eq!(level_for_xp(100), 2);
        assert_eq!(level_for_xp(299), 2);
        assert_eq!(level_for_xp(300), 3);
        assert_eq!(xp_to_next_level(0), 100);
        assert_eq!(xp_to_next_level(250), 50);
    }
}
