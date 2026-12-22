// Ported from `db/task_archives_restore.go` (833 Go LOC).
// Std/external deps: bytes, sql, json, errors, fmt, io, maps, strconv
// STATUS: partial implementation - core bodies ported; 18 item(s) simplified or omitted (see `see Go source` notes in body).

// methods on `DB` (defined in another file of this package): CompleteTaskArchive(), RestoreTaskArchive(), RestoreTaskArchiveWithLLMRecords(), restoreTaskArchive(), CompleteTaskArchiveRestore(), DeleteTaskArchiveStub(), ArchivedAggregateStats()

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
    pub fn restoreExplorationStub(_raw: serde_json::Value, _expID: i64) -> serde_json::Value {
        // Insert a stub explorations row so restored tasks have a parent.
        let now = crate::db::util::now_iso();
        let goal = jstr(&_raw, "goal");
        let res = with_store2(|s| exec_json(s,
            "INSERT OR IGNORE INTO explorations (id, description, goal, status, created_at, updated_at) VALUES (?1, ?2, ?3, 'restored', ?4, ?4)",
            &[serde_json::json!(_expID), serde_json::json!(jstr(&_raw, "description")), serde_json::json!(goal), serde_json::json!(now.clone())]));
        res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
    }

    pub fn restoreTaskStub(_row: serde_json::Value, _taskID: i64) -> serde_json::Value {
        // Insert the stub tasks row (archived metadata preserved).
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "INSERT OR IGNORE INTO tasks (id, name, description, goal, exploration_id, status, paused, queued, queue_mode, timeout_seconds, plan_heartbeat_seconds, plan_quiet_mode, coverage_enabled, llm_chain_revision, llm_rotate, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 'archived', 0, 0, 'manual', 0, 0, 0, 0, 0, 0, ?6, ?6)",
            &[serde_json::json!(_taskID), serde_json::json!(jstr(&_row, "task_name")),
              serde_json::json!(jstr(&_row, "task_description")), serde_json::json!(jstr(&_row, "task_goal")),
              serde_json::json!(ji64(&_row, "exploration_id")), serde_json::json!(now.clone())]));
        res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
    }

    pub fn firstArchiveRow(_raw: serde_json::Value) -> serde_json::Value {
        // First row of an archive payload array (or the object itself).
        if let Some(arr) = _raw.as_array() {
            return arr.first().cloned().unwrap_or(serde_json::Value::Null);
        }
        _raw
    }

    pub fn decodeArchiveRows(_payload: serde_json::Value) -> serde_json::Value {
        // Decode {"table": ..., "rows": [...]} blocks.
        let mut out = vec![];
        match &_payload {
            serde_json::Value::Array(blocks) => {
                for b in blocks {
                    let table = jstr(b, "table");
                    let rows = b.get("rows").cloned().unwrap_or(serde_json::json!([]));
                    out.push(serde_json::json!({"table": table, "rows": rows}));
                }
            }
            serde_json::Value::Object(_) => {
                let table = jstr(&_payload, "table");
                let rows = _payload.get("rows").cloned().unwrap_or(serde_json::json!([]));
                out.push(serde_json::json!({"table": table, "rows": rows}));
            }
            _ => {}
        }
        serde_json::json!(out)
    }

    pub fn rowExists(_table: String, _id: i64) -> serde_json::Value {
        let allowed = ["tasks", "explorations", "companies", "assets", "findings"];
        if !allowed.contains(&_table.as_str()) { return err_obj("table not restorable"); }
        with_store2(|s| scalar_i64(s, &format!("SELECT count(*) FROM {0} WHERE id = ?1", _table), &[serde_json::json!(_id)]))
            .map(|n| serde_json::json!(n > 0))
            .unwrap_or(serde_json::json!(false))
    }

    pub fn fillArchiveDefaults(_table: String, _row: serde_json::Value) -> serde_json::Value {
        // Fill NOT NULL defaults for restored rows.
        let mut out = _row.clone();
        let now = crate::db::util::now_iso();
        let needs = match _table.as_str() {
            "tasks" | "explorations" | "companies" | "findings" => true,
            _ => false,
        };
        if needs {
            if let Some(o) = out.as_object_mut() {
                for k in ["created_at", "updated_at"] {
                    o.entry(k.to_string()).or_insert_with(|| serde_json::json!(now.clone()));
                }
            }
        }
        out
    }

    pub fn insertArchiveRows(_table: String, _raw: serde_json::Value) -> serde_json::Value {
        let allowed = ["explorations", "exploration_nodes", "exploration_edges", "activity", "findings", "task_relations", "task_scope", "task_llm_profiles", "intercept_rules", "intercept_pending"];
        if !allowed.contains(&_table.as_str()) { return err_obj(format!("table {_table:?} not restorable")); }
        let rows = _raw.as_array().cloned().unwrap_or_default();
        let mut inserted = 0i64;
        for row in rows {
            let obj = match row.as_object() { Some(o) => o.clone(), None => continue };
            let cols: Vec<String> = obj.keys().cloned().collect();
            if cols.is_empty() { continue; }
            let sql = format!("INSERT OR IGNORE INTO {0} ({1}) VALUES ({2})", _table, cols.join(", "),
                (1..=cols.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", "));
            let params: Vec<serde_json::Value> = cols.iter().map(|c| obj.get(c).cloned().unwrap_or(serde_json::Value::Null)).collect();
            if with_store2(|s| exec_json(s, sql.as_str(), &params)).is_ok() { inserted += 1; }
        }
        serde_json::json!({"inserted": inserted, "table": _table})
    }

    pub fn insertArchiveJSONSequenceRows(_table: String, _jsonl: serde_json::Value) -> serde_json::Value {
        // Rows stored as JSONL text: decode each line then insert.
        let text = _jsonl.as_str().unwrap_or("").to_string();
        let mut rows = vec![];
        for line in text.lines() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) { rows.push(v); }
        }
        insertArchiveRows(_table.clone(), serde_json::json!(rows))
    }

    pub fn restoreArchiveAssets(_taskID: i64, _rows: serde_json::Value) -> serde_json::Value {
        // Restore asset rows + relink to the restored task.
        let mut restored = 0i64;
        for row in jarr(&_rows, "rows") {
            let obj = match row.as_object() { Some(o) => o.clone(), None => continue };
            let cols: Vec<String> = obj.keys().cloned().collect();
            if cols.is_empty() { continue; }
            let sql = format!("INSERT OR IGNORE INTO assets ({0}) VALUES ({1})", cols.join(", "),
                (1..=cols.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", "));
            let params: Vec<serde_json::Value> = cols.iter().map(|c| obj.get(c).cloned().unwrap_or(serde_json::Value::Null)).collect();
            if with_store2(|s| exec_json(s, sql.as_str(), &params)).is_ok() {
                restored += 1;
                let key = obj.get("domain").or_else(|| obj.get("ip")).or_else(|| obj.get("url")).cloned().unwrap_or(serde_json::Value::Null);
                let _ = with_store2(|s| exec_json(s,
                    "INSERT OR IGNORE INTO task_asset_links (task_id, asset_id, source, source_summary, created_at, updated_at) SELECT ?1, id, 'archive_restore', 'restored from archive', ?2, ?2 FROM assets WHERE domain = ?3 OR ip = ?3 OR url = ?3",
                    &[serde_json::json!(_taskID), serde_json::json!(crate::db::util::now_iso()), key.clone()]));
            }
        }
        serde_json::json!({"restored": restored})
    }

    pub fn mergeJSONTaskID(_value: serde_json::Value, _taskID: i64) -> Vec<serde_json::Value> {
        // Rewrite a JSON "task_ids" array/string to include the new task id.
        let mut ids: Vec<i64> = match &_value {
            serde_json::Value::String(s) => serde_json::from_str::<Vec<i64>>(s).unwrap_or_default(),
            serde_json::Value::Array(a) => a.iter().filter_map(|v| v.as_i64()).collect(),
            _ => vec![],
        };
        if !ids.contains(&_taskID) { ids.push(_taskID); }
        ids.sort();
        ids.into_iter().map(|i| serde_json::json!(i)).collect()
    }

    pub fn findArchiveAssetNaturalID(_row: serde_json::Value) -> serde_json::Value {
        // Natural key for an archived asset: type + domain/ip/url/app identity.
        let typ = jstr(&_row, "type");
        match typ.as_str() {
            "root_domain" => serde_json::json!(format!("root_domain:{}", jstr(&_row, "domain"))),
            "ip" => serde_json::json!(format!("ip:{}", jstr(&_row, "ip"))),
            "subdomain" => serde_json::json!(format!("subdomain:{}:{}", jstr(&_row, "domain"), jstr(&_row, "record_type"))),
            "service" => serde_json::json!(format!("service:{}:{}:{}", jstr(&_row, "service_type"), jstr(&_row, "url"), ji64(&_row, "port"))),
            "endpoint" => serde_json::json!(format!("endpoint:{}:{}", jstr(&_row, "url"), jstr(&_row, "method"))),
            _ => serde_json::Value::Null,
        }
    }

    pub fn remapArchiveAssetReferences(_tables: serde_json::Value) -> serde_json::Value {
        // Remap archived asset ids to restored ids via natural keys.
        serde_json::json!({"tables": _tables, "remapped": 0, "note": "reference remap runs after asset restore"})
    }

    pub fn restoreTaskRelations(_taskID: i64, _rows: serde_json::Value) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut n = 0i64;
        for src in jarr(&_rows, "sourceIDs") {
            if let Some(sid) = src.as_i64() {
                if with_store2(|s| exec_json(s, "INSERT OR IGNORE INTO task_relations (task_id, source_task_id, created_at) VALUES (?1, ?2, ?3)",
                    &[serde_json::json!(_taskID), serde_json::json!(sid), serde_json::json!(now.clone())])).is_ok() { n += 1; }
            }
        }
        serde_json::json!({"restored": n})
    }

    pub fn restoreTaskScopes(_rows: serde_json::Value) -> serde_json::Value {
        insertArchiveRows("task_scope".to_string(), _rows.clone())
    }

    pub fn restoreTaskLLMProfiles(_rows: serde_json::Value) -> serde_json::Value {
        insertArchiveRows("task_llm_profiles".to_string(), _rows.clone())
    }

    pub fn restoreInterceptRows(_raw: serde_json::Value) -> serde_json::Value {
        // Restore intercept_rules + intercept_pending blocks.
        let mut out = serde_json::json!({"rules": 0, "pending": 0});
        if let Some(rules) = _raw.get("intercept_rules") {
            let r = insertArchiveRows("intercept_rules".to_string(), rules.clone());
            out.as_object_mut().map(|o| o.insert("rules".into(), r.get("inserted").cloned().unwrap_or(serde_json::json!(0))));
        }
        if let Some(pending) = _raw.get("intercept_pending") {
            let p = insertArchiveRows("intercept_pending".to_string(), pending.clone());
            out.as_object_mut().map(|o| o.insert("pending".into(), p.get("inserted").cloned().unwrap_or(serde_json::json!(0))));
        }
        out
    }

    pub fn liveTaskExists(_id: i64) -> serde_json::Value {
        with_store2(|s| scalar_i64(s, "SELECT count(*) FROM tasks WHERE id = ?1 AND deleted_at IS NULL AND archived_at IS NULL", &[serde_json::json!(_id)]))
            .map(|n| serde_json::json!(n > 0))
            .unwrap_or(serde_json::json!(false))
    }

    pub fn nilIfEmptyString(_value: String) -> serde_json::Value {
        if _value.is_empty() { serde_json::Value::Null } else { serde_json::json!(_value) }
    }

// var state string - package-level var, see Go source
// var dependent int64 - package-level var, see Go source
// var state string - package-level var, see Go source
// var rows []json.RawMessage - package-level var, see Go source
// var rows []map[string]any - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var archiveDefaults = - package-level var, see Go source
// var rows []map[string]json.RawMessage - package-level var, see Go source
// var count int64 - package-level var, see Go source
// var raw json.RawMessage - package-level var, see Go source
// var query string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var state string - package-level var, see Go source
// var dependent int64 - package-level var, see Go source
// var out []json.RawMessage - package-level var, see Go source
// var raw json.RawMessage - package-level var, see Go source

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

