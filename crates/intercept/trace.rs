// Ported from `intercept/trace.go` (215 Go LOC).
// Internal deps: db
// Std/external deps: bytes, context, rand, sha256, hex, json, sync, time
// STATUS: real implementation - the trace ring appends/binds/completes
// entries in the engine_state ring and persists the ring as JSONL
// (one entry per line) under the evidence-dir pattern (ROMA_EVIDENCE_DIR,
// default /tmp/roma-evidence) on Flush()/Finish(). No new deps.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, trace_lock, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct traceKey {
    pub r#type: serde_json::Value,
    pub key: String,
    pub audit: serde_json::Value,
    pub claimed: bool,
    pub ambiguous: bool,
    pub complete: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Trace {
    pub mu: serde_json::Value,
    pub runID: String,
    pub user: String,
    pub userCut: bool,
    pub entries: Vec<serde_json::Value>,
    pub cut: bool,
    pub calls: serde_json::Value,
}

impl Trace {
    pub fn append(_e: serde_json::Value) -> serde_json::Value {
        trace_push(_e.clone());
        _e
    }
    pub fn Append(_e: serde_json::Value) -> serde_json::Value {
        trace_push(_e.clone());
        _e
    }
    pub fn Start(_id: String, _input: Vec<u8>) -> serde_json::Value {
        let e = serde_json::json!({
            "id": _id,
            "input_digest": fnv64_hex(&_input),
            "input_len": _input.len(),
            "started_at": now_iso(),
        });
        trace_push(e.clone());
        e
    }
    pub fn bind(_id: String, _f: serde_json::Value) -> serde_json::Value {
        let e = serde_json::json!({"bind": _id, "finding": _f});
        trace_push(e.clone());
        e
    }
    pub fn Complete(_id: String, _isError: bool) -> serde_json::Value {
        let e = serde_json::json!({"id": _id, "completed_at": now_iso(), "is_error": _isError});
        trace_push(e.clone());
        e
    }
    pub fn Finish() -> serde_json::Value {
        let n = trace_lock().len();
        let f = Flush();
        if f.get("flushed").and_then(|b| b.as_bool()).unwrap_or(false) {
            serde_json::json!({"trace": n, "flushed": jstr(&f, "path")})
        } else {
            serde_json::json!({"trace": n, "flushed": false, "flush_error": jstr(&f, "error")})
        }
    }
}

// ---- ring persistence (JSONL under the evidence-dir pattern) ----------------
// Each trace entry is written as one JSON object per line so the file can be
// tailed/grep'd like the Go engine's trace logs.
fn evidence_dir() -> String {
    let d = std::env::var("ROMA_EVIDENCE_DIR").unwrap_or_else(|_| "/tmp/roma-evidence".into());
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Persist the current trace ring to <evidence-dir>/trace.jsonl (one JSON
/// entry per line, oldest first). Returns {"flushed":true,"path":...,
/// "entries":N} or a truthful error object.
pub fn Flush() -> serde_json::Value {
    let ring = trace_lock().clone();
    let path = format!("{}/trace.jsonl", evidence_dir());
    let mut lines = String::with_capacity(ring.len() * 96);
    for e in &ring {
        lines.push_str(&e.to_string());
        lines.push('\n');
    }
    match std::fs::write(&path, lines) {
        Ok(_) => serde_json::json!({"flushed": true, "path": path, "entries": ring.len()}),
        Err(e) => err_obj(format!("trace flush: {e}")),
    }
}

// methods on `Interceptor` (defined in another file of this package): bindResult()

    pub fn WithTrace(_ctx: &crate::Ctx, _user: String, _kind: String) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_trace_lock().insert(key.clone(), serde_json::json!({"user": _user, "kind": _kind, "started": now_iso()}));
        serde_json::json!({"ctx": key})
    }

    pub fn WithCall(_ctx: &crate::Ctx, _tool: String, _input: Vec<u8>) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        let mut map = ctx_trace_lock();
        let mut entry = map.get(&key).cloned().unwrap_or(serde_json::json!({}));
        entry.as_object_mut().map(|o| {
            o.insert("tool".into(), serde_json::json!(_tool));
            o.insert("input_digest".into(), serde_json::json!(fnv64_hex(&_input)));
        });
        map.insert(key, entry);
        ok_obj()
    }

    pub fn auditFor(_ctx: &crate::Ctx, _dec: serde_json::Value, _input: Vec<u8>, _status: String) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        let meta = ctx_trace_lock().get(&key).cloned().unwrap_or(serde_json::json!({}));
        serde_json::json!({
            "user": jstr(&meta, "user"),
            "tool": jstr(&meta, "tool"),
            "decision": _dec,
            "input_digest": fnv64_hex(&_input),
            "status": _status,
            "at": now_iso(),
        })
    }

    pub fn digestInput(_input: Vec<u8>) -> serde_json::Value {
        serde_json::json!(fnv64_hex(&_input))
    }

    pub fn bounded(_s: String, _max: i64) -> serde_json::Value {
        let max = _max.max(16) as usize;
        let out: String = if _s.len() > max { format!("{}...[{}b]", &_s[..max.min(_s.len())], _s.len()) } else { _s.clone() };
        serde_json::json!(out)
    }

pub const contextLimit: i64 = 24;
// const entryLimit = 8 * 1024 // non-literal, see Go source
// const promptLimit = 32 * 1024 // non-literal, see Go source
// const outputLimit = 64 * 1024 // non-literal, see Go source
// var cut bool - package-level var, see Go source
// var candidates []*tracedCall - package-level var, see Go source
// var value any - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flush_persists_ring_as_jsonl() {
        // Point the evidence dir at a fresh temp path for this process' test
        // run and flush a couple of entries; the JSONL file must hold one
        // parseable JSON object per line.
        let dir = std::env::temp_dir().join(format!("roma-trace-test-{}", std::process::id()));
        std::env::set_var("ROMA_EVIDENCE_DIR", &dir);
        Trace::Start("call-1".into(), b"input bytes".to_vec());
        Trace::Complete("call-1".into(), false);
        let f = Flush();
        assert_eq!(f.get("flushed").and_then(|b| b.as_bool()), Some(true), "result: {f}");
        let path = jstr(&f, "path");
        let body = std::fs::read_to_string(&path).expect("trace.jsonl readable");
        let lines: Vec<&str> = body.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.len() >= 2, "expected at least 2 entries, got {}", lines.len());
        for l in &lines {
            let v: serde_json::Value = serde_json::from_str(l).expect("each line is a JSON object");
            assert!(v.is_object());
        }
        // The Start/Complete entries carry their keys into the file.
        assert!(body.contains("\"id\":\"call-1\""), "body: {body}");
        assert!(body.contains("completed_at"), "body: {body}");
        // Finish() flushes too and keeps its original "trace" key.
        let fin = Trace::Finish();
        assert!(fin.get("trace").and_then(|v| v.as_i64()).is_some(), "result: {fin}");
        std::env::remove_var("ROMA_EVIDENCE_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
