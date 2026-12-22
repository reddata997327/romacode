// Ported from `db/activity_outbox.go` (the Go activity log; live subset).
// STATUS: real implementation.
//! Activity: every session execution step (thinking / tool_use / tool_result /
//! text / result) persisted for the UI stream and the LLM records mirror.

use crate::db::db::Store;
use crate::db::store::Activity;
use crate::db::util::now_iso;
use rusqlite::Row;

fn activity_from_row(r: &Row) -> rusqlite::Result<Activity> {
    Ok(Activity {
        id: r.get("id")?,
        exploration_id: r.get("exploration_id")?,
        node_id: r.get("node_id")?,
        worker: r.get::<_, Option<String>>("worker")?.unwrap_or_default(),
        kind: r.get::<_, Option<String>>("kind")?.unwrap_or_default(),
        tool: r.get::<_, Option<String>>("tool")?.unwrap_or_default(),
        is_error: r.get::<_, Option<i64>>("is_error")?.unwrap_or(0) != 0,
        summary: r.get::<_, Option<String>>("summary")?.unwrap_or_default(),
        detail: r.get::<_, Option<String>>("detail")?.unwrap_or_default(),
        input_tokens: r.get::<_, Option<i64>>("input_tokens")?.unwrap_or(0),
        output_tokens: r.get::<_, Option<i64>>("output_tokens")?.unwrap_or(0),
        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
    })
}

const ACT_COLS: &str = "id, exploration_id, node_id, worker, kind, tool, is_error, summary, detail, input_tokens, output_tokens, created_at";

impl Store {
    /// RecordActivity appends one execution step (Go: RecordActivity).
    #[allow(clippy::too_many_arguments)]
    pub fn record_activity(
        &self,
        exploration_id: i64,
        node_id: Option<i64>,
        worker: &str,
        kind: &str,
        tool: &str,
        is_error: bool,
        summary: &str,
        detail: &str,
        input_tokens: i64,
        output_tokens: i64,
    ) -> crate::Result<i64> {
        self.exec(
            "INSERT INTO activity (exploration_id, node_id, worker, kind, tool, is_error, summary, detail, input_tokens, output_tokens, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            &[
                &exploration_id, &node_id, &worker, &kind, &tool, &(is_error as i64),
                &summary, &detail, &input_tokens, &output_tokens, &now_iso(),
            ],
        )?;
        self.last_id()
    }

    /// ListActivity returns the newest-first page for the UI stream.
    pub fn list_activity(&self, exploration_id: i64, limit: i64) -> crate::Result<Vec<Activity>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {ACT_COLS} FROM activity WHERE exploration_id = ?1 ORDER BY id DESC LIMIT ?2"
            ))?;
            let rows = stmt.query_map(rusqlite::params![exploration_id, limit], activity_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// ActivitySince returns steps newer than `after_id` ascending (SSE feed).
    pub fn activity_since(&self, exploration_id: i64, after_id: i64) -> crate::Result<Vec<Activity>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT {ACT_COLS} FROM activity WHERE exploration_id = ?1 AND id > ?2 ORDER BY id ASC"
            ))?;
            let rows = stmt.query_map(rusqlite::params![exploration_id, after_id], activity_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_roundtrip() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        let t = s.create_task("t", "d", "g").unwrap();
        let a = s.record_activity(t.exploration_id, None, "worker-1", "tool_use", "http_get", false, "GET /", "", 10, 20).unwrap();
        assert!(a > 0);
        assert_eq!(s.list_activity(t.exploration_id, 10).unwrap().len(), 1);
        assert_eq!(s.activity_since(t.exploration_id, 0).unwrap().len(), 1);
        assert_eq!(s.activity_since(t.exploration_id, a).unwrap().len(), 0);
    }
}
