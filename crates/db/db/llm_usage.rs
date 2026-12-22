// Ported from `db/llm_usage.go` (Go: LLM usage/records persistence; the
// llm_records table ships in migration 0001).
// STATUS: real implementation.
//! LLM call records + usage aggregation (llmrec telemetry mirror).

use crate::db::db::Store;
use crate::db::store::LlmRecord;
use crate::db::util::now_iso;
use rusqlite::Row;

fn record_from_row(r: &Row) -> rusqlite::Result<LlmRecord> {
    Ok(LlmRecord {
        id: r.get("id")?,
        ts: r.get::<_, Option<String>>("ts")?.unwrap_or_default(),
        model: r.get::<_, Option<String>>("model")?.unwrap_or_default(),
        profile_name: r.get::<_, Option<String>>("profile_name")?.unwrap_or_default(),
        session_id: r.get::<_, Option<String>>("session_id")?.unwrap_or_default(),
        task_id: r.get::<_, Option<String>>("task_id")?.unwrap_or_default(),
        worker: r.get::<_, Option<String>>("worker")?.unwrap_or_default(),
        latency_ms: r.get::<_, Option<i64>>("latency_ms")?.unwrap_or(0),
        input_tokens: r.get::<_, Option<i64>>("input_tokens")?.unwrap_or(0),
        output_tokens: r.get::<_, Option<i64>>("output_tokens")?.unwrap_or(0),
        status: r.get::<_, Option<String>>("status")?.unwrap_or_default(),
        error: r.get::<_, Option<String>>("error")?.unwrap_or_default(),
    })
}

impl Store {
    /// RecordLlmCall appends one provider call (success or failure).
    #[allow(clippy::too_many_arguments)]
    pub fn record_llm_call(
        &self,
        model: &str,
        profile_name: &str,
        session_id: &str,
        task_id: &str,
        worker: &str,
        latency_ms: i64,
        input_tokens: i64,
        output_tokens: i64,
        status: &str,
        error: &str,
    ) -> crate::Result<i64> {
        self.exec(
            "INSERT INTO llm_records (ts, model, profile_name, session_id, task_id, worker, latency_ms, input_tokens, output_tokens, status, error)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            &[
                &now_iso(), &model, &profile_name, &session_id, &task_id, &worker,
                &latency_ms, &input_tokens, &output_tokens, &status, &error,
            ],
        )?;
        self.last_id()
    }

    pub fn list_llm_records(&self, limit: i64) -> crate::Result<Vec<LlmRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, ts, model, profile_name, session_id, task_id, worker, latency_ms, input_tokens, output_tokens, status, error
                 FROM llm_records ORDER BY id DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(rusqlite::params![limit], record_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// LlmUsage aggregates token spend (Go: llm_usage.go dashboard stats).
    pub fn llm_usage_summary(&self) -> crate::Result<serde_json::Value> {
        let (calls, in_tok, out_tok) = self.with_conn(|c| {
            c.query_row(
                "SELECT count(*), COALESCE(sum(input_tokens),0), COALESCE(sum(output_tokens),0) FROM llm_records",
                [],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)),
            )
        })?;
        Ok(serde_json::json!({
            "calls": calls,
            "input_tokens": in_tok,
            "output_tokens": out_tok,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn llm_records_roundtrip() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        s.record_llm_call("glm-4.7", "nvidia", "sess-1", "1", "planner", 812, 100, 50, "ok", "").unwrap();
        s.record_llm_call("glm-4.7", "nvidia", "sess-1", "1", "worker", 240, 80, 30, "error", "402 no credit").unwrap();
        let rows = s.list_llm_records(10).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].worker, "worker");
        let u = s.llm_usage_summary().unwrap();
        assert_eq!(u["calls"], 2);
        assert_eq!(u["input_tokens"], 180);
    }
}
