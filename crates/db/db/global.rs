// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Process-wide store registry. The Go tree used a package-level `*sql.DB`
//! handle opened by db.Open; the Rust port hands an explicit `Store` to the
//! live engine, and this module exposes the same package-level handle to the
//! ported package-level functions so their Go signatures stay intact.

use crate::db::db::Store;
use std::sync::{Arc, Mutex, OnceLock};

static STORE: OnceLock<Mutex<Option<Arc<Store>>>> = OnceLock::new();
static TEST_LOCK: Mutex<()> = Mutex::new(());

fn slot() -> &'static Mutex<Option<Arc<Store>>> {
    STORE.get_or_init(|| Mutex::new(None))
}

/// SetGlobalStore installs the process-wide handle (Go: db.Open at boot).
pub fn set_global_store(store: Arc<Store>) {
    *slot().lock().unwrap_or_else(|p| p.into_inner()) = Some(store);
}

/// OpenAndSetGlobalStore opens the SQLite file and installs it globally.
pub fn open_and_set_global_store(path: &std::path::Path) -> crate::Result<Arc<Store>> {
    let store = Arc::new(Store::open(path)?);
    set_global_store(store.clone());
    Ok(store)
}

/// TryGlobalStore returns the handle if one was installed.
pub fn try_global_store() -> Option<Arc<Store>> {
    slot().lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// GlobalStore returns the handle or fails with the Go-equivalent
/// "db is not open" error.
pub fn global_store() -> crate::Result<Arc<Store>> {
    try_global_store().ok_or_else(|| crate::RomaError("db: store not initialised (call db.Open first)".into()))
}

/// SwapInMemoryForTests installs an in-memory store for unit tests and
/// returns a guard that restores the previous handle on drop.
pub struct TestStoreGuard {
    prev: Option<Arc<Store>>,
}

impl Drop for TestStoreGuard {
    fn drop(&mut self) {
        *slot().lock().unwrap_or_else(|p| p.into_inner()) = self.prev.take();
    }
}

pub fn in_memory_store_for_tests() -> (Arc<Store>, TestStoreGuard) {
    let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let prev = try_global_store();
    let store = Arc::new(Store::open_in_memory().expect("in-memory store"));
    *slot().lock().unwrap_or_else(|p| p.into_inner()) = Some(store.clone());
    (store, TestStoreGuard { prev })
}

/// JSON helpers shared by the ported (value, error) signatures: the Go port
/// renders rows as JSON objects; failures carry an "error" key so callers
/// can branch without panicking.
pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value {
    serde_json::json!({ "error": msg.to_string() })
}

pub fn ok_obj() -> serde_json::Value {
    serde_json::json!({ "ok": true })
}

/// with_store runs `f` with the global store, mapping failures into the
/// {"error": ...} JSON shape the ported signatures return.
pub fn with_store<T, F>(f: F) -> serde_json::Value
where
    F: FnOnce(&Store) -> crate::Result<T>,
    T: Into<serde_json::Value>,
{
    match global_store() {
        Ok(s) => match f(&s) {
            Ok(v) => v.into(),
            Err(e) => err_obj(e),
        },
        Err(e) => err_obj(e),
    }
}

// ---- generic row helpers (shared by the ported store modules) ------------

/// value_ref_to_json converts one SQLite cell to JSON (TEXT stays string,
/// INTEGER/REAL numeric, BLOB base64, NULL null).
pub fn value_ref_to_json(vr: rusqlite::types::ValueRef<'_>) -> serde_json::Value {
    use rusqlite::types::ValueRef as V;
    match vr {
        V::Null => serde_json::Value::Null,
        V::Integer(i) => serde_json::json!(i),
        V::Real(f) => serde_json::json!(f),
        V::Text(t) => serde_json::Value::String(String::from_utf8_lossy(t).into_owned()),
        V::Blob(b) => {
            // BLOBs render as latin-1 text when printable, else base64-ish hex.
            if let Ok(s) = std::str::from_utf8(b) {
                serde_json::Value::String(s.to_string())
            } else {
                serde_json::Value::String(b.iter().map(|x| format!("{x:02x}")).collect())
            }
        }
    }
}

/// json_to_sql converts a JSON arg into a rusqlite value for binding.
pub fn json_to_sql(v: &serde_json::Value) -> rusqlite::types::Value {
    match v {
        serde_json::Value::Null => rusqlite::types::Value::Null,
        serde_json::Value::Bool(b) => rusqlite::types::Value::Integer(if *b { 1 } else { 0 }),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                rusqlite::types::Value::Integer(i)
            } else {
                rusqlite::types::Value::Real(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(s) => rusqlite::types::Value::Text(s.clone()),
        other => rusqlite::types::Value::Text(other.to_string()),
    }
}

/// row_to_json maps one row to a JSON object keyed by column name.
pub fn row_to_json(row: &rusqlite::Row<'_>) -> rusqlite::Result<serde_json::Value> {
    let mut out = serde_json::Map::new();
    for (i, name) in row.as_ref().column_names().into_iter().enumerate() {
        let vr = row.get_ref(i)?;
        out.insert(name.to_string(), value_ref_to_json(vr));
    }
    Ok(serde_json::Value::Object(out))
}

/// query_rows_json runs a SELECT and returns every row as a JSON object.
pub fn query_rows_json(
    store: &Store,
    sql: &str,
    params: &[serde_json::Value],
) -> crate::Result<Vec<serde_json::Value>> {
    let binds: Vec<rusqlite::types::Value> = params.iter().map(json_to_sql).collect();
    store.with_conn(|conn| {
        let mut stmt = conn.prepare(sql)?;
        let n = stmt.column_count();
        let mut rows = stmt.query(rusqlite::params_from_iter(binds.iter()))?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let mut obj = serde_json::Map::new();
            let names: Vec<String> = row.as_ref().column_names().iter().map(|s| s.to_string()).collect();
            for (i, name) in names.iter().enumerate().take(n) {
                let vr = row.get_ref(i)?;
                obj.insert(name.clone(), value_ref_to_json(vr));
            }
            out.push(serde_json::Value::Object(obj));
        }
        Ok(out)
    })
}

/// query_one_json runs a SELECT that expects at most one row.
pub fn query_one_json(
    store: &Store,
    sql: &str,
    params: &[serde_json::Value],
) -> crate::Result<Option<serde_json::Value>> {
    Ok(query_rows_json(store, sql, params)?.into_iter().next())
}

/// exec_json binds JSON args and runs an INSERT/UPDATE/DELETE.
pub fn exec_json(store: &Store, sql: &str, params: &[serde_json::Value]) -> crate::Result<usize> {
    let binds: Vec<rusqlite::types::Value> = params.iter().map(json_to_sql).collect();
    store.with_conn(|conn| {
        let mut stmt = conn.prepare(sql)?;
        Ok(stmt.execute(rusqlite::params_from_iter(binds.iter()))?)
    })
}

/// scalar_i64 runs a scalar aggregate query (COUNT/SUM/MAX...).
pub fn scalar_i64(store: &Store, sql: &str, params: &[serde_json::Value]) -> crate::Result<i64> {
    let binds: Vec<rusqlite::types::Value> = params.iter().map(json_to_sql).collect();
    store.with_conn(|conn| {
        conn.query_row(sql, rusqlite::params_from_iter(binds.iter()), |r| r.get::<_, Option<i64>>(0))
            .map(|v| v.unwrap_or(0))
    })
}

// small JSON accessors used by the generated bodies -----------------------

pub fn jstr(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

pub fn jopt_str(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

pub fn ji64(v: &serde_json::Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(0)
}

pub fn jopt_i64(v: &serde_json::Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|x| x.as_i64())
}

pub fn jbool(v: &serde_json::Value, key: &str, def: bool) -> bool {
    v.get(key).and_then(|x| x.as_bool()).unwrap_or(def)
}

pub fn jarr(v: &serde_json::Value, key: &str) -> Vec<serde_json::Value> {
    v.get(key).and_then(|x| x.as_array()).cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_roundtrip() {
        let (s, _g) = in_memory_store_for_tests();
        assert!(s.table_count().unwrap() > 60);
        // The slot assertions need the test lock: missing_store_is_reported_
        // not_panicked holds it while it swaps the shared slot to None and
        // back, and this reader would otherwise observe the transient None.
        let _l = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        assert!(try_global_store().is_some());
        let v = with_store(|st| st.table_count());
        assert!(v.as_i64().unwrap() > 60);
    }

    #[test]
    fn missing_store_is_reported_not_panicked() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let prev = try_global_store();
        *slot().lock().unwrap_or_else(|p| p.into_inner()) = None;
        let v = with_store(|st| st.table_count());
        assert!(v.get("error").is_some());
        *slot().lock().unwrap_or_else(|p| p.into_inner()) = prev;
    }
}
