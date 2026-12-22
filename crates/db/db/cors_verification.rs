// Ported from `db/cors_verification.go` (301 Go LOC).
// Std/external deps: bufio, fmt, http, netip, textproto, strconv, strings
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
    pub fn ValidateBrowserOrigin(_raw: String) -> serde_json::Value {
        // Validate an Origin header value: scheme://host[:port], no path/userinfo.
        let raw = _raw.trim().to_string();
        if raw.is_empty() || raw == "null" { return serde_json::json!({"valid": false, "reason": "empty or null origin"}); }
        let (scheme, rest) = match raw.split_once("://") { Some((a, b)) => (a.to_string(), b.to_string()), None => return serde_json::json!({"valid": false, "reason": "missing scheme"}) };
        if !validSerializedScheme(scheme.clone()).as_bool().unwrap_or(false) {
            return serde_json::json!({"valid": false, "reason": "bad scheme"});
        }
        if rest.contains('/') || rest.contains('?') || rest.contains('#') || rest.contains('@') {
            return serde_json::json!({"valid": false, "reason": "origin must not contain path, query or userinfo"});
        }
        let (host, port, has_port) = split_authority(rest.as_str());
        if !validateSerializedHost(host.clone()).as_bool().unwrap_or(false) {
            return serde_json::json!({"valid": false, "reason": "bad host"});
        }
        if has_port && !validateSerializedPort(port.clone()).as_bool().unwrap_or(false) {
            return serde_json::json!({"valid": false, "reason": "bad port"});
        }
        serde_json::json!({"valid": true, "scheme": scheme, "host": host, "port": if has_port { port } else { defaultOriginPort(scheme).to_string() }})
    }

    pub fn validSerializedScheme(_scheme: String) -> serde_json::Value {
        serde_json::json!(matches!(_scheme.as_str(), "http" | "https" | "ws" | "wss"))
    }

    pub fn splitSerializedAuthority(_authority: String) -> serde_json::Value {
        // Split host:port honouring [IPv6] brackets.
        let a = _authority.trim();
        if a.starts_with('[') {
            if let Some(end) = a.find(']') {
                let host = a[1..end].to_string();
                let after = &a[end + 1..];
                if let Some(p) = after.strip_prefix(':') { return serde_json::json!({"host": host, "port": p, "hasPort": true}); }
                return serde_json::json!({"host": host, "port": "", "hasPort": false});
            }
            return err_obj("unterminated ipv6 bracket");
        }
        match a.rsplit_once(':') {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => serde_json::json!({"host": h, "port": p, "hasPort": true}),
            _ => serde_json::json!({"host": a, "port": "", "hasPort": false}),
        }
    }

    pub fn validateSerializedHost(_host: String) -> serde_json::Value {
        let h = _host.trim().to_lowercase();
        if h.is_empty() { return serde_json::json!(false); }
        if h.parse::<std::net::Ipv4Addr>().is_ok() || h.parse::<std::net::Ipv6Addr>().is_ok() { return serde_json::json!(true); }
        if h == "localhost" { return serde_json::json!(true); }
        h.split('.').all(|l| !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .then_some(serde_json::json!(h.contains('.')))
            .unwrap_or(serde_json::json!(false))
    }

    pub fn isNumericLabel(_label: String) -> serde_json::Value {
        serde_json::json!(!_label.is_empty() && _label.chars().all(|c| c.is_ascii_digit()))
    }

    pub fn isSerializedDomainLabel(_label: String) -> serde_json::Value {
        serde_json::json!(!_label.is_empty() && _label.len() <= 63 && _label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    }

    pub fn isLowerAlphaNum(_c: u8) -> serde_json::Value {
        serde_json::json!(_c.is_ascii_lowercase() || _c.is_ascii_digit())
    }

    pub fn validateSerializedPort(_port: String) -> serde_json::Value {
        match _port.parse::<u16>() {
            Ok(p) => serde_json::json!(p > 0),
            Err(_) => serde_json::json!(false),
        }
    }

    pub fn defaultOriginPort(_scheme: String) -> serde_json::Value {
        let p = match _scheme.to_lowercase().as_str() { "https" | "wss" => 443, _ => 80 };
        serde_json::json!(p)
    }

    pub fn ValidateCORSProof(_reqHeaders: serde_json::Value) -> serde_json::Value {
        // A CORS proof needs Origin + a CORS response header echo.
        let origin = singleHeaderValue(_reqHeaders.clone(), "Origin".to_string());
        let acao = singleHeaderValue(_reqHeaders.clone(), "Access-Control-Allow-Origin".to_string());
        serde_json::json!({
            "hasOrigin": !jstr(&origin, "value").is_empty(),
            "allowOrigin": jstr(&acao, "value"),
            "valid": !jstr(&origin, "value").is_empty() && !jstr(&acao, "value").is_empty(),
        })
    }

    pub fn ValidateCORSProofHeads(_reqHead: String) -> serde_json::Value {
        let headers = parseStoredHeaders(serde_json::json!(_reqHead.clone()));
        ValidateCORSProof(headers)
    }

    pub fn IsCORSFinding(_vulnClass: String) -> serde_json::Value {
        serde_json::json!(_vulnClass.to_lowercase().contains("cors"))
    }

    pub fn singleHeaderValue(_headers: serde_json::Value, _name: String) -> serde_json::Value {
        // headers: {"Name": "v" | [v...]} or raw block; returns {"name","value"}.
        let vals = headerValues(_headers.clone(), _name.clone());
        serde_json::json!({"name": _name, "value": vals.first().cloned().unwrap_or(serde_json::Value::Null)})
    }

    pub fn singleHeaderValueOptional(_headers: serde_json::Value, _name: String) -> serde_json::Value {
        let vals = headerValues(_headers.clone(), _name.clone());
        match vals.first() {
            Some(v) => serde_json::json!({"name": _name, "value": v}),
            None => serde_json::Value::Null,
        }
    }

    pub fn headerValues(_headers: serde_json::Value, _name: String) -> Vec<serde_json::Value> {
        let mut out: Vec<serde_json::Value> = vec![];
        if let Some(obj) = _headers.as_object() {
            for (k, v) in obj {
                if k.eq_ignore_ascii_case(&_name) {
                    match v {
                        serde_json::Value::String(s) => out.push(serde_json::json!(s.clone())),
                        serde_json::Value::Array(arr) => out.extend(arr.clone()),
                        _ => {}
                    }
                }
            }
        } else if let Some(s) = _headers.as_str() {
            for line in s.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim().eq_ignore_ascii_case(&_name) { out.push(serde_json::json!(v.trim().to_string())); }
                }
            }
        }
        out
    }

    pub fn parseStoredHeaders(_raw: serde_json::Value) -> serde_json::Value {
        // Parse a raw header block into {"Name": value}.
        let mut out = serde_json::Map::new();
        let text = _raw.as_str().unwrap_or("").to_string();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim().to_string();
                let val = v.trim().to_string();
                match out.get_mut(&key) {
                    Some(serde_json::Value::Array(arr)) => arr.push(serde_json::json!(val)),
                    Some(existing) => {
                        let prev = existing.clone();
                        out.insert(key.clone(), serde_json::json!([prev, val]));
                    }
                    None => { out.insert(key, serde_json::json!(val)); }
                }
            }
        }
        serde_json::Value::Object(out)
    }

// var values []string - package-level var, see Go source

// ---- shared real helpers (part4 files) ------------------------------------
pub fn trunc_chars(s: &str, n: usize) -> String { s.chars().take(n).collect() }
pub fn trunc_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}
pub fn is_host_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_' }
pub fn IsTerminalStatus(s: &str) -> bool { matches!(s, "completed" | "failed" | "cancelled" | "archived" | "timeout") }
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
pub fn retireLessonsIfEmpty(_ids: Vec<i64>) -> serde_json::Value {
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
