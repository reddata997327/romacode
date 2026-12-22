// Ported from `db/findings.go` (the Go findings CRUD; the live-engine subset).
// STATUS: real implementation.
//! Findings: confirmed vulnerabilities recorded by workers.

use crate::db::db::Store;
use crate::db::store::Finding;
use crate::db::util::now_iso;
use rusqlite::{OptionalExtension, Row};

fn finding_from_row(r: &Row) -> rusqlite::Result<Finding> {
    Ok(Finding {
        id: r.get("id")?,
        task_id: r.get("task_id")?,
        node_id: r.get("node_id")?,
        vulnclass: r.get("vulnclass")?,
        name: r.get("name")?,
        severity: r.get("severity")?,
        summary: r.get("summary")?,
        evidence: r.get("evidence")?,
        worker: r.get("worker")?,
        status: r.get::<_, Option<String>>("status")?.unwrap_or_default(),
        report: r.get::<_, Option<String>>("report")?.unwrap_or_default(),
        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
    })
}

impl Store {
    /// RecordFinding inserts a finding (Go: RecordFinding; fingerprint dedup
    /// happens in agent::tools::FindingRecorder).
    pub fn record_finding(
        &self,
        task_id: i64,
        node_id: Option<i64>,
        vulnclass: &str,
        name: &str,
        severity: &str,
        summary: &str,
        evidence: &str,
        worker: &str,
    ) -> crate::Result<i64> {
        let now = now_iso();
        self.exec(
            "INSERT INTO findings (task_id, node_id, vulnclass, name, severity, summary, evidence, worker, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'open', ?9)",
            &[&task_id, &node_id, &vulnclass, &name, &severity, &summary, &evidence, &worker, &now],
        )?;
        self.last_id()
    }

    pub fn list_findings(&self, task_id: i64) -> crate::Result<Vec<Finding>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, task_id, node_id, vulnclass, name, severity, summary, evidence, worker, status, report, created_at
                 FROM findings WHERE task_id = ?1 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map(rusqlite::params![task_id], finding_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    pub fn get_finding(&self, id: i64) -> crate::Result<Option<Finding>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, task_id, node_id, vulnclass, name, severity, summary, evidence, worker, status, report, created_at
                 FROM findings WHERE id = ?1",
            )?;
            stmt.query_row(rusqlite::params![id], finding_from_row).optional().map_err(|e| e.into())
        })
    }

    /// SetFindingStatus moves a finding through open -> confirmed/accepted/
    /// rejected/wontfix (finding_report_state migration 0007).
    pub fn set_finding_status(&self, id: i64, status: &str) -> crate::Result<usize> {
        if !matches!(status, "open" | "confirmed" | "accepted" | "rejected" | "wontfix") {
            return Err(crate::RomaError(format!("invalid finding status {status:?}")));
        }
        self.exec("UPDATE findings SET status = ?2 WHERE id = ?1", &[&id, &status])
    }

    pub fn delete_finding(&self, id: i64) -> crate::Result<usize> {
        self.exec("DELETE FROM findings WHERE id = ?1", &[&id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finding_roundtrip() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        let t = s.create_task("t", "d", "g").unwrap();
        let id = s
            .record_finding(t.id, None, "sqli", "SQL injection in /login", "high", "union-based", "payload=...", "worker-1")
            .unwrap();
        let f = s.get_finding(id).unwrap().unwrap();
        assert_eq!(f.vulnclass, "sqli");
        assert_eq!(f.severity, "high");
        assert_eq!(f.status, "open");
        s.set_finding_status(id, "confirmed").unwrap();
        assert_eq!(s.get_finding(id).unwrap().unwrap().status, "confirmed");
        assert_eq!(s.list_findings(t.id).unwrap().len(), 1);
    }
}
