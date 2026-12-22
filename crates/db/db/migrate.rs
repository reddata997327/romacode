// Ported from `db/migrate.go` (217 Go LOC).
// STATUS: real implementation. Migration SQL embedded via the generated
// src/db/migrations_list.rs (checksums are SHA-256 of the original PostgreSQL
// files; the SQLite dialect conversions live in db/migrations_sqlite/).
//! Versioned migrations, applied by Store::open after the schema. Rules from
//! the Go package comment: a published migration is never edited; Open refuses
//! to start when an applied migration's checksum no longer matches; fix
//! forward with a new migration instead.

use crate::db::db::Store;
use crate::db::migrations_list::{Migration, MIGRATIONS};

const SCHEMA_MIGRATIONS_TABLE: &str = "
CREATE TABLE IF NOT EXISTS ar_migrations (
    version    INTEGER PRIMARY KEY,
    name       TEXT,
    checksum   TEXT,
    applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
";

/// apply brings the store up to the embedded migrations. Fails closed when the
/// database records a version this binary does not ship, or an applied
/// migration whose name or checksum differs from the file.
pub fn apply(store: &Store) -> crate::Result<()> {
    store.exec_batch_idempotent(SCHEMA_MIGRATIONS_TABLE)?;

    let applied: Vec<(i64, String, String)> = store.with_conn(|c| {
        let mut stmt = c.prepare("SELECT version, COALESCE(name,''), COALESCE(checksum,'') FROM ar_migrations ORDER BY version")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    })?;

    let mut applied_versions: Vec<i64> = Vec::new();
    for (v, name, checksum) in &applied {
        let m = MIGRATIONS.iter().find(|m| m.version == *v);
        let m = match m {
            Some(m) => m,
            None => return Err(crate::RomaError(format!(
                "migration {v:04} ({name}) is applied in the database but missing from this binary"
            ))),
        };
        if *name != m.name {
            return Err(crate::RomaError(format!(
                "migration {v:04}: database records file {name} but this binary has {}",
                m.name
            )));
        }
        if *checksum != m.checksum {
            return Err(crate::RomaError(format!(
                "migration {v:04} ({}): checksum changed since it was applied (database {checksum}, file {}); published migrations must not be edited",
                m.name, m.checksum
            )));
        }
        applied_versions.push(*v);
    }

    if let Some(max) = applied_versions.last() {
        for m in MIGRATIONS {
            if !applied_versions.contains(&m.version) && m.version < *max {
                return Err(crate::RomaError(format!(
                    "migration {} ({:04}) is older than the applied migration {:04}; migrations must be appended, never inserted",
                    m.name, m.version, max
                )));
            }
        }
    }

    for m in MIGRATIONS {
        if applied_versions.contains(&m.version) {
            continue;
        }
        apply_migration(store, m)?;
    }
    Ok(())
}

fn apply_migration(store: &Store, m: &Migration) -> crate::Result<()> {
    store.exec_batch_idempotent(m.sql)?;
    store.exec(
        "INSERT INTO ar_migrations(version, name, checksum) VALUES (?1, ?2, ?3)",
        &[&m.version, &m.name, &m.checksum],
    )?;
    Ok(())
}

/// count reports how many migrations are tracked in the store.
pub fn count(store: &Store) -> crate::Result<i64> {
    store.with_conn(|c| c.query_row("SELECT count(*) FROM ar_migrations", [], |r| r.get(0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrations_track() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        assert_eq!(count(&s).unwrap(), MIGRATIONS.len() as i64);
        // re-open is idempotent (checksums verified)
        assert!(apply(&s).is_ok());
    }
}
