// Ported from `db/coverage_ledger.go` (337 Go LOC).
// Std/external deps: fmt, sort, strings, time, unicode, utf8
// STATUS: partial implementation - core bodies ported; 10 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct CoverageEntry {
    pub Surface: String,
    pub RiskArea: String,
    pub Outcome: String,
    pub Evidence: String,
    pub Reason: String,
    pub Worker: String,
    pub IntentID: i64,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageGap {
    pub Kind: String,
    pub Surface: String,
    pub RiskArea: String,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageCompleteness {
    pub Complete: bool,
    pub State: serde_json::Value,
    pub Caveat: String,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageLedger {
    pub Entries: Vec<serde_json::Value>,
    pub Gaps: Vec<serde_json::Value>,
    pub Unexamined: Vec<serde_json::Value>,
    pub FindingsByClass: serde_json::Value,
    pub Completeness: Option<Box<serde_json::Value>>,
}

impl CoverageGap {
    pub fn String() -> serde_json::Value {
        serde_json::json!("coverage_ledger")
    }
}

// methods on `AssetStore` (defined in another file of this package): RecordCoverage(), CoverageEntryCount(), CoverageLedger(), scanStrings()

    pub fn ValidCoverageOutcome(_o: String) -> serde_json::Value {
        serde_json::json!(matches!(_o.as_str(), "tested" | "partial" | "blocked" | "not_tested" | "out_of_scope"))
    }

    pub fn normRiskArea(_v: serde_json::Value) -> serde_json::Value {
        let s = match &_v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let s: String = s.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let s = s.trim_matches('_').to_string();
        serde_json::json!(if s.is_empty() { "unknown".to_string() } else { s })
    }

    pub fn NormalizeCoverageField(_s: String) -> serde_json::Value {
        let s: String = _s.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        serde_json::json!(s.trim_matches('_').to_string())
    }

    pub fn normalizeCoverageEntry(_e: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "surface": NormalizeCoverageField(jstr(&_e, "surface")),
            "risk_area": normRiskArea(_e.get("risk_area").cloned().unwrap_or(serde_json::json!("unknown"))),
            "outcome": if ValidCoverageOutcome(jstr(&_e, "outcome")).as_bool().unwrap_or(false) { jstr(&_e, "outcome") } else { "not_tested".to_string() },
            "evidence": jstr(&_e, "evidence"),
            "reason": jstr(&_e, "reason"),
            "worker": jstr(&_e, "worker"),
            "intent_id": _e.get("intent_id").and_then(|v| v.as_i64()).filter(|i| *i > 0),
        })
    }

    pub fn nullID(_id: i64) -> serde_json::Value {
        if _id == 0 { serde_json::Value::Null } else { serde_json::json!(_id) }
    }

    pub fn BuildCoverageLedger(_entries: Vec<serde_json::Value>, _mandatory: Vec<String>, _c: serde_json::Value) -> serde_json::Value {
        // Upsert ledger rows keyed by (task, surface, risk_area).
        let task_id = ji64(&_c, "taskID");
        let mut upserted = 0i64;
        for e in &_entries {
            let norm = normalizeCoverageEntry(e.clone());
            let res = with_store2(|s| exec_json(s,
                "INSERT INTO coverage_ledger (task_id, surface, risk_area, outcome, evidence, reason, worker, intent_id, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) ON CONFLICT(task_id, surface, risk_area) DO UPDATE SET outcome = excluded.outcome, evidence = excluded.evidence, reason = excluded.reason, worker = excluded.worker, intent_id = excluded.intent_id, updated_at = excluded.updated_at",
                &[serde_json::json!(task_id), norm.get("surface").cloned().unwrap_or(serde_json::Value::Null),
                  norm.get("risk_area").cloned().unwrap_or(serde_json::Value::Null), norm.get("outcome").cloned().unwrap_or(serde_json::Value::Null),
                  norm.get("evidence").cloned().unwrap_or(serde_json::Value::Null), norm.get("reason").cloned().unwrap_or(serde_json::Value::Null),
                  norm.get("worker").cloned().unwrap_or(serde_json::Value::Null), norm.get("intent_id").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(crate::db::util::now_iso())]));
            if res.is_ok() { upserted += 1; }
        }
        serde_json::json!({"upserted": upserted, "taskID": task_id})
    }

    pub fn CoverageCompletenessFor(_status: String, _paused: bool, _budget: bool) -> serde_json::Value {
        // Completeness gate: terminal, unpaused, non-budget-stopped tasks assess coverage.
        let terminal = IsTerminalStatus(_status.as_str());
        serde_json::json!({"assess": terminal && !_paused && !_budget})
    }

pub const OutcomeReported: &str = "reported";
pub const OutcomeNoIssueFound: &str = "no_issue_found";
pub const OutcomeRuledOut: &str = "ruled_out";
pub const OutcomeNotApplicable: &str = "not_applicable";
pub const OutcomeNeedsFollowUp: &str = "needs_follow_up";
pub const GapNeedsFollowUp: &str = "needs_follow_up";
pub const GapUnrecordedRiskClass: &str = "unrecorded_risk_class";
pub const GapMissingEvidence: &str = "missing_evidence";
pub const GapMissingReason: &str = "missing_reason";
pub const EndReasonBudget: &str = "budget";
pub const maxCoverageSurface: i64 = 200;
pub const maxCoverageRiskArea: i64 = 64;
pub const maxCoverageEvidence: i64 = 500;
pub const maxCoverageReason: i64 = 500;
pub const MaxCoverageRowsPerTask: i64 = 2000;
// var exists bool - package-level var, see Go source
// var current int - package-level var, see Go source
// var n int - package-level var, see Go source
// var entries []CoverageEntry - package-level var, see Go source
// var e CoverageEntry - package-level var, see Go source
// var classes []string - package-level var, see Go source
// var c string - package-level var, see Go source
// var n int - package-level var, see Go source
// var status string - package-level var, see Go source
// var v string - package-level var, see Go source

// ---- shared real helpers (part4 files) ------------------------------------
pub fn trunc_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn trunc_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn is_host_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_'
}

pub fn IsTerminalStatus(s: &str) -> bool {
    matches!(s, "completed" | "failed" | "cancelled" | "archived" | "timeout")
}

pub fn split_authority(a: &str) -> (String, String, bool) {
    if a.starts_with('[') {
        if let Some(end) = a.find(']') {
            let host = a[1..end].to_string();
            let after = &a[end + 1..];
            if let Some(p) = after.strip_prefix(':') { return (host, p.to_string(), true); }
            return (host, String::new(), false);
        }
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h.to_string(), p.to_string(), true),
        _ => (a.to_string(), String::new(), false),
    }
}

pub fn validSerializedScheme(scheme: String) -> serde_json::Value {
    serde_json::json!(matches!(scheme.as_str(), "http" | "https" | "ws" | "wss"))
}

pub fn validateSerializedHost(host: String) -> serde_json::Value {
    let h = host.trim().to_lowercase();
    if h.is_empty() { return serde_json::json!(false); }
    if h.parse::<std::net::Ipv4Addr>().is_ok() || h.parse::<std::net::Ipv6Addr>().is_ok() { return serde_json::json!(true); }
    if h == "localhost" { return serde_json::json!(true); }
    serde_json::json!(h.contains('.') && h.split('.').all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')))
}

pub fn validateSerializedPort(port: String) -> serde_json::Value {
    serde_json::json!(port.parse::<u16>().map(|p| p > 0).unwrap_or(false))
}

pub fn defaultOriginPort(scheme: String) -> serde_json::Value {
    serde_json::json!(if scheme.to_lowercase() == "https" || scheme.to_lowercase() == "wss" { 443 } else { 80 })
}

pub fn ValidateCORSProof(headers: serde_json::Value) -> serde_json::Value {
    let origin = singleHeaderValueFree(headers.clone(), "Origin".to_string());
    let acao = singleHeaderValueFree(headers, "Access-Control-Allow-Origin".to_string());
    serde_json::json!({"hasOrigin": !origin.is_empty(), "allowOrigin": acao, "valid": !origin.is_empty() && !acao.is_empty()})
}

fn singleHeaderValueFree(headers: serde_json::Value, name: String) -> String {
    if let Some(obj) = headers.as_object() {
        for (k, v) in obj {
            if k.eq_ignore_ascii_case(&name) {
                return match v {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Array(a) => a.first().and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    _ => String::new(),
                };
            }
        }
    }
    String::new()
}

pub fn bumpEvidenceVersion(finding_id: i64) {
    let key = format!("evidence_version:finding:{finding_id}");
    let _ = with_store2(|s| exec_json(s,
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, '1', ?2) ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT), updated_at = excluded.updated_at",
        &[serde_json::json!(key), serde_json::json!(crate::db::util::now_iso())]));
}

pub fn reopenGoalsProvedByNode(node_id: i64) -> serde_json::Value {
    with_store2(|s| exec_json(s,
        "UPDATE exploration_nodes SET state = 'open', blocked_reason = NULL, updated_at = ?2 WHERE id = ?1 AND kind = 'goal' AND state IN ('done', 'completed')",
        &[serde_json::json!(node_id), serde_json::json!(crate::db::util::now_iso())]))
    .map(|c| serde_json::json!({"reopened": c})).unwrap_or(serde_json::json!({"reopened": 0}))
}

pub fn RecordNotificationEventTx(kind: String, finding_id: i64, snap: serde_json::Value) -> serde_json::Value {
    with_store2(|s| exec_json(s,
        "INSERT INTO notification_events (kind, finding_id, snapshot, fanned_out, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
        &[serde_json::json!(kind), serde_json::json!(finding_id),
          serde_json::json!(serde_json::to_string(&snap).unwrap_or_default()),
          serde_json::json!(crate::db::util::now_iso())]))
    .map(|_| ok_obj()).unwrap_or(serde_json::json!({"ok": false}))
}

pub fn retireLessonsIfEmpty(_ids: Vec<i64>) -> serde_json::Value {
    // Retire active lessons whose evidence rows are all withdrawn.
    let res = with_store2(|s| exec_json(s,
        "UPDATE rsi_lessons SET status = 'retired', updated_at = ?1 WHERE status = 'active' AND id NOT IN (SELECT lesson_id FROM rsi_lesson_evidence WHERE withdrawn_at IS NULL)",
        &[serde_json::json!(crate::db::util::now_iso())]));
    res.map(|c| serde_json::json!({"retired": c})).unwrap_or(serde_json::json!({"retired": 0}))
}

pub fn retractLessonEvidence(source_kind: String, source_id: i64, _from_kind: String) -> serde_json::Value {
    let _ = with_store2(|s| exec_json(s,
        "UPDATE rsi_lesson_evidence SET withdrawn_at = ?3 WHERE source_kind = ?1 AND source_id = ?2 AND withdrawn_at IS NULL",
        &[serde_json::json!(source_kind), serde_json::json!(source_id), serde_json::json!(crate::db::util::now_iso())]));
    retireLessonsIfEmpty(vec![])
}

pub fn syncLessonsForFinding(finding_id: i64) -> serde_json::Value {
    let findings = with_store2(|s| query_rows_json(s, "SELECT * FROM findings WHERE id = ?1", &[serde_json::json!(finding_id)]));
    let payload = serde_json::json!({"findings": findings.unwrap_or_default()});
    crate::db::lessons::ExtractLessonsForTaskTx(0, payload)
}

pub fn seal_proxy_hash(addr: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in addr.as_bytes() { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{:016x}", h)
}

pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}

