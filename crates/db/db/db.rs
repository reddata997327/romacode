// Ported from `db/db.go` (882 Go LOC).
// STATUS: real implementation (SQLite runtime store; PostgreSQL DDL preserved
// in db/schema.postgres.sql and resolved via config::postgres_dsn for parity).
//! Opens the store, applies the schema (idempotent), then versioned migrations
//! with checksum tracking (see migrate.rs).

use crate::db::migrate;
use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

/// Store is the process-wide data source. Go uses a *sql.DB pool over
/// PostgreSQL; the Rust runtime uses one SQLite connection behind a mutex
/// (single-writer semantics, WAL enabled), with the same table shapes.
pub struct Store {
    conn: Mutex<Connection>,
    path: String,
}

impl Store {
    /// Open at a file path (default: <data_dir>/roma.sqlite) and bring the
    /// schema + migrations up. Fails closed on a checksum mismatch.
    pub fn open(path: &Path) -> crate::Result<Store> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")?;
        let store = Store { conn: Mutex::new(conn), path: path.to_string_lossy().into_owned() };
        store.apply_schema()?;
        migrate::apply(&store)?;
        store.seed_builtins()?;
        Ok(store)
    }

    /// Open an in-memory store (tests).
    pub fn open_in_memory() -> crate::Result<Store> {
        let conn = Connection::open_in_memory()?;
        let store = Store { conn: Mutex::new(conn), path: ":memory:".into() };
        store.apply_schema()?;
        migrate::apply(&store)?;
        store.seed_builtins()?;
        Ok(store)
    }

    pub fn path(&self) -> &str { &self.path }

    pub fn with_conn<T>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> crate::Result<T> {
        let conn = self.conn.lock().map_err(|_| crate::RomaError("db lock poisoned".into()))?;
        Ok(f(&conn)?)
    }

    pub fn exec(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> crate::Result<usize> {
        let conn = self.conn.lock().map_err(|_| crate::RomaError("db lock poisoned".into()))?;
        Ok(conn.execute(sql, params)?)
    }

    /// apply_schema runs the converted schema statement-by-statement; an
    /// ALTER ADD COLUMN that already exists is a no-op (PG applied
    /// `ADD COLUMN IF NOT EXISTS`; SQLite has no such clause).
    fn apply_schema(&self) -> crate::Result<()> {
        let sql = include_str!("../../../sql/roma-schema.sqlite.sql");
        self.exec_batch_idempotent(sql)
    }

    pub(crate) fn exec_batch_idempotent(&self, sql: &str) -> crate::Result<()> {
        let conn = self.conn.lock().map_err(|_| crate::RomaError("db lock poisoned".into()))?;
        for stmt in sql.split(';') {
            let stmt = stmt.trim();
            if stmt.is_empty() { continue; }
            if let Err(e) = conn.execute_batch(&format!("{stmt};")) {
                let m = e.to_string().to_lowercase();
                if m.contains("duplicate column") || m.contains("already exists") {
                    continue;
                }
                return Err(crate::RomaError(format!("schema: {e} :: {stmt}")));
            }
        }
        Ok(())
    }

    /// seed_builtins ports db.Open's seeding: the built-in agent row and the
    /// default task category, both idempotent.
    fn seed_builtins(&self) -> crate::Result<()> {
        self.exec(
            "INSERT OR IGNORE INTO agents (id, key, name, description, role) VALUES (1, 'roma', 'Roma', 'AI autonomous penetration testing system', 'system')",
            &[],
        )?;
        self.exec(
            "INSERT OR IGNORE INTO task_categories (id, name, nkey) VALUES (1, 'general', 'general')",
            &[],
        )?;
        Ok(())
    }

    /// Table count for the health endpoint (Go: store stats).
    pub fn table_count(&self) -> crate::Result<i64> {
        self.with_conn(|c| {
            c.query_row("SELECT count(*) FROM sqlite_master WHERE type='table'", [], |r| r.get(0))
        })
    }

    /// PRAGMA integrity_check (ops verification).
    pub fn integrity_check(&self) -> crate::Result<String> {
        self.with_conn(|c| c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)))
    }

    /// LastInsertRowid of the most recent write.
    pub fn last_id(&self) -> crate::Result<i64> {
        self.with_conn(|c| c.query_row("SELECT last_insert_rowid()", [], |r| r.get(0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_seeds_and_checks() {
        let s = Store::open_in_memory().unwrap();
        assert!(s.table_count().unwrap() > 60, "expected many tables");
        assert_eq!(s.integrity_check().unwrap(), "ok");
    }
}
