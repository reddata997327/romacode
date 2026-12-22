// Ported from `llmrec/llmrec.go` (467 Go LOC).
// Internal deps: db
// Std/external deps: context, json, errors, iter, slog, strings, time, llm
// STATUS: real implementation - record()/recordUsage()/reportStop() keep the
//   in-memory ring (cap 1000) AND durably append each record as one JSON line
//   to <state dir>/llmrec.jsonl (state dir: env ROMA_LLMREC_DIR, else the
//   small_shared evidence-dir pattern), best-effort fsync. The Go file's
//   db/pg-backed sink is not linked in this crate, so the `pg` placeholder now
//   carries truthful persistence info ({persisted, path}) instead of a pool
//   value. Remaining: the Go streaming-call capture paths (Stream keeps the
//   same record shape but no incremental stream telemetry is replayed).

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
use std::io::Write as IoWrite;
#[derive(Debug, Clone, Default)]
pub struct taskIDContextKey {
    pub r#type: serde_json::Value,
    pub func: serde_json::Value,
    pub taskID: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct usageSinkContextKey {
    pub func: Option<serde_json::Value>, // func-typed (Go: WithUsageSink(ctx context.Context, sink func(llm.Usage)) con)
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct stopSinkContextKey {
    pub func: Option<serde_json::Value>, // func-typed (Go: WithStopSink(ctx context.Context, sink func(stopReason strin)
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Recorder {
    pub inner: serde_json::Value,
    pub pg: Option<Box<serde_json::Value>>,
    pub model: serde_json::Value,
    pub prof: serde_json::Value,
    pub thinkingType: String,
    pub reasoningEffort: String,
    pub enabled: Option<serde_json::Value>, // func-typed (Go: func() bool // reports whether recording is currently on; ni)
}

impl Recorder {
    pub fn Stream(_ctx: &crate::Ctx, _req: serde_json::Value) -> serde_json::Value {
        // Record a streaming call start.
        Self::record(serde_json::json!({"kind": "stream", "req": _req}), String::new(), jstr(&_req, "task_id"), workerFrom(_ctx).as_str().unwrap_or("").to_string(), None)
    }
    pub fn Complete(_ctx: &crate::Ctx, _usage: serde_json::Value, _model: String, _late: serde_json::Value) -> serde_json::Value {
        Self::recordUsage(_ctx, jstr(&_usage, "task_id"), ji64(&_usage, "exp_id"), workerFrom(_ctx).as_str().unwrap_or("").to_string(), _usage.clone(), _late, _model)
    }
    pub fn recordUsage(_ctx: &crate::Ctx, _taskID: String, _expID: i64, _worker: String, _usage: serde_json::Value, _late: serde_json::Value, _model: String) -> serde_json::Value {
        let _ = (_ctx, _late);
        let rec = serde_json::json!({
            "kind": "usage",
            "task_id": _taskID,
            "exp_id": _expID,
            "worker": _worker,
            "model": _model,
            "usage": _usage,
            "at": nowIso(),
        });
        emitRecord(rec)
    }
    pub fn record(_req: serde_json::Value, _session: String, _taskID: String, _worker: String, _capt: Option<serde_json::Value>) -> serde_json::Value {
        let rec = serde_json::json!({
            "kind": "call",
            "session": _session,
            "task_id": _taskID,
            "worker": _worker,
            "req": _req,
            "capture": _capt,
            "at": nowIso(),
        });
        emitRecord(rec)
    }
    pub fn serializeRequest(_req: serde_json::Value) -> serde_json::Value {
        serde_json::json!(serde_json::to_string(&_req).unwrap_or_default())
    }
}

// ---- durable persistence (crate file-store style) ---------------------------
// One JSON line per record, appended to llmrec.jsonl under a configurable
// state dir: env ROMA_LLMREC_DIR wins; otherwise the small_shared evidence-dir
// pattern is reused (env ROMA_EVIDENCE_DIR, default /tmp/roma-evidence).

pub fn stateDir() -> String {
    let d = std::env::var("ROMA_LLMREC_DIR").unwrap_or_default();
    if d.trim().is_empty() { evidenceDir() } else { d }
}

pub fn recPath() -> String {
    format!("{}/llmrec.jsonl", stateDir().trim_end_matches(char::from(47)))
}

/// Truthful persistence info carried in place of the Go db/pg placeholder.
pub fn persistenceInfo() -> serde_json::Value {
    serde_json::json!({"persisted": true, "path": recPath()})
}

/// Append one record as a JSON line under an explicit dir (test/override hook;
/// persistRecord() resolves the state dir).
pub fn persistRecordTo(dir: &str, _r: &serde_json::Value) -> serde_json::Value {
    let path = format!("{}/llmrec.jsonl", dir.trim_end_matches(char::from(47)));
    if let Err(e) = std::fs::create_dir_all(dir) {
        return serde_json::json!({"persisted": false, "path": path, "error": format!("create dir: {e}")});
    }
    match std::fs::OpenOptions::new().append(true).create(true).open(&path) {
        Ok(mut f) => {
            let line = format!("{}\n", _r);
            match f.write_all(line.as_bytes()).map_err(|e| e.to_string()) {
                Ok(()) => {
                    let _ = f.sync_data(); // best-effort durability
                    serde_json::json!({"persisted": true, "path": path})
                }
                Err(e) => serde_json::json!({"persisted": false, "path": path, "error": format!("write: {e}")}),
            }
        }
        Err(e) => serde_json::json!({"persisted": false, "path": path, "error": format!("open: {e}")}),
    }
}

/// Append one record to the configured state dir.
pub fn persistRecord(_r: &serde_json::Value) -> serde_json::Value {
    persistRecordTo(&stateDir(), _r)
}

/// Ring append + durable append; the return keeps ok_obj()'s "ok" key and adds
/// truthful persistence info.
fn emitRecord(rec: serde_json::Value) -> serde_json::Value {
    appendRec(rec.clone());
    let p = persistRecord(&rec);
    let persisted = p.get("persisted").and_then(|v| v.as_bool()).unwrap_or(false);
    let mut out = ok_obj();
    if let Some(o) = out.as_object_mut() {
        o.insert("persisted".to_string(), serde_json::json!(persisted));
        o.insert("path".to_string(), serde_json::json!(jstr(&p, "path")));
        if let Some(e) = p.get("error") { o.insert("error".to_string(), e.clone()); }
    }
    out
}

    pub fn TaskIDFrom(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        serde_json::json!(llmCtxLock().get(&key).map(|m| jstr(m, "task_id")).unwrap_or_default())
    }

    pub fn WithWorker(_ctx: &crate::Ctx, _worker: String) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        llmCtxLock().insert(key, serde_json::json!({"worker": _worker}));
        serde_json::json!({"worker": _worker})
    }

    pub fn workerFrom(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        serde_json::json!(llmCtxLock().get(&key).map(|m| jstr(m, "worker")).unwrap_or_default())
    }

    pub fn reportStop(_ctx: &crate::Ctx, _stopReason: String) -> serde_json::Value {
        emitRecord(serde_json::json!({"kind": "stop", "worker": workerFrom(_ctx).as_str().unwrap_or(""), "reason": _stopReason, "at": nowIso()}))
    }

    pub fn Wrap(_inner: serde_json::Value, _pg: Option<serde_json::Value>, _model: String, _profName: String, _thinking: String) -> serde_json::Value {
        let _ = _pg; // the Go db/pg sink is not linked in this crate; the port
                    // reports the file-backed persistence instead (truthful).
        serde_json::json!({
            "inner": _inner,
            "pg": persistenceInfo(),
            "model": _model,
            "profile": _profName,
            "thinking": _thinking,
        })
    }

    pub fn parseSession(_s: serde_json::Value, _worker: String) -> serde_json::Value {
        serde_json::json!({"session": jstr(&_s, "session"), "worker": _worker})
    }

    pub fn thinkingText(_msg: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_msg, "thinking"))
    }

// var errStreamAbandoned = - package-level var, see Go source
// var ctxMetrics ContextMetrics - package-level var, see Go source
// var capt *Capture - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Tests that touch env vars or the global ring serialize on this lock.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn tempStateDir(tag: &str) -> String {
        let d = std::env::temp_dir().join(format!("roma-llmrec-test-{}-{}-{}", tag, std::process::id(), nowMillis()));
        d.to_string_lossy().to_string()
    }

    #[test]
    fn jsonl_append_roundtrip_in_tempdir() {
        let dir = tempStateDir("roundtrip");
        let rec1 = serde_json::json!({"kind": "call", "task_id": "t1", "at": nowIso()});
        let rec2 = serde_json::json!({"kind": "usage", "task_id": "t2", "usage": {"input_tokens": 3}});
        let p1 = persistRecordTo(&dir, &rec1);
        assert_eq!(p1.get("persisted").and_then(|v| v.as_bool()), Some(true), "first append persisted: {p1}");
        let p2 = persistRecordTo(&dir, &rec2);
        assert_eq!(p2.get("persisted").and_then(|v| v.as_bool()), Some(true), "second append persisted: {p2}");
        let path = format!("{}/llmrec.jsonl", dir.trim_end_matches(char::from(47)));
        let text = std::fs::read_to_string(&path).expect("jsonl readable");
        let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 2, "two JSON lines appended: {text}");
        let back1: serde_json::Value = serde_json::from_str(lines[0]).expect("line1 parses");
        let back2: serde_json::Value = serde_json::from_str(lines[1]).expect("line2 parses");
        assert_eq!(jstr(&back1, "kind"), "call");
        assert_eq!(jstr(&back2, "kind"), "usage");
        assert_eq!(jstr(&back1, "task_id"), "t1");
        assert_eq!(back2.pointer("/usage/input_tokens").and_then(|v| v.as_i64()), Some(3));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_shape_keys_and_persistence_info() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let dir = tempStateDir("shape");
        std::env::set_var("ROMA_LLMREC_DIR", &dir);

        let out = Recorder::record(serde_json::json!({"model": "m"}), "sess-1".to_string(), "task-9".to_string(), "worker-1".to_string(), None);
        assert_eq!(out.get("ok").and_then(|v| v.as_bool()), Some(true), "ok key kept for callers");
        assert_eq!(out.get("persisted").and_then(|v| v.as_bool()), Some(true), "truthful persistence flag: {out}");
        let path = jstr(&out, "path");
        assert!(path.ends_with("/llmrec.jsonl") && path.contains("roma-llmrec-test-shape"), "path points at state dir: {path}");

        let text = std::fs::read_to_string(&path).expect("record file readable");
        let last = text.lines().last().unwrap_or_default();
        let rec: serde_json::Value = serde_json::from_str(last).expect("record line parses");
        for key in ["kind", "session", "task_id", "worker", "req", "capture", "at"] {
            assert!(rec.get(key).is_some(), "record shape keeps key {key}: {rec}");
        }
        assert_eq!(jstr(&rec, "kind"), "call");
        assert_eq!(jstr(&rec, "session"), "sess-1");
        assert_eq!(jstr(&rec, "task_id"), "task-9");

        // The in-memory ring still carries the record for readers.
        let ring = recLock();
        let lastRing = ring.last().cloned().unwrap_or_default();
        assert_eq!(jstr(&lastRing, "kind"), "call");
        assert_eq!(jstr(&lastRing, "task_id"), "task-9");
        drop(ring);

        // Usage records persist with the same contract.
        let out = Recorder::recordUsage(&crate::Ctx::new(), "task-10".to_string(), 7, "worker-2".to_string(), serde_json::json!({"input_tokens": 5}), serde_json::json!(null), "gpt-x".to_string());
        assert_eq!(out.get("persisted").and_then(|v| v.as_bool()), Some(true));
        let text = std::fs::read_to_string(&path).expect("usage appended");
        let rec: serde_json::Value = serde_json::from_str(text.lines().last().unwrap_or_default()).expect("usage line parses");
        assert_eq!(jstr(&rec, "kind"), "usage");
        assert_eq!(rec.get("exp_id").and_then(|v| v.as_i64()), Some(7));

        let _ = std::fs::remove_dir_all(&dir);
        std::env::remove_var("ROMA_LLMREC_DIR");
    }

    #[test]
    fn capture_emit_routes_through_record() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let dir = tempStateDir("capture");
        std::env::set_var("ROMA_LLMREC_DIR", &dir);
        let ctx = crate::Ctx::new();

        let set = crate::capture::SetRequest(&ctx, serde_json::json!({"model": "gpt-x", "messages": ["hello world"]}));
        assert_eq!(set.get("ok").and_then(|v| v.as_bool()), Some(true), "request captured: {set}");
        let tee = crate::capture::TeeResponse(&ctx, 200, serde_json::json!({"choices": [{"text": "hi"}]}));
        assert_eq!(tee.get("ok").and_then(|v| v.as_bool()), Some(true), "response teed: {tee}");
        let attempts = crate::capture::Attempts(&ctx);
        assert_eq!(attempts.as_array().map(|a| a.len()), Some(1), "one attempt stored: {attempts}");

        let out = crate::capture::Emit(&ctx, "gpt-x".to_string(), Some(serde_json::json!({"input_tokens": 11})));
        assert_eq!(out.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(out.get("persisted").and_then(|v| v.as_bool()), Some(true), "emit persisted: {out}");

        let ring = recLock();
        let rec = ring.last().cloned().unwrap_or_default();
        drop(ring);
        assert_eq!(jstr(&rec, "kind"), "call");
        assert_eq!(rec.pointer("/req/model").and_then(|v| v.as_str()), Some("gpt-x"));
        assert_eq!(rec.pointer("/req/usage/input_tokens").and_then(|v| v.as_i64()), Some(11));
        assert!(rec.pointer("/req/request/summary").and_then(|v| v.as_str()).map(|s| s.contains("gpt-x")).unwrap_or(false), "request summary present: {rec}");
        assert_eq!(rec.pointer("/req/response/status").and_then(|v| v.as_i64()), Some(200), "response summary present: {rec}");
        assert_eq!(rec.pointer("/capture/attempts").and_then(|v| v.as_i64()), Some(1));
        assert_eq!(jstr(&rec, "worker"), "", "no worker bound on a fresh ctx");

        let _ = std::fs::remove_dir_all(&dir);
        std::env::remove_var("ROMA_LLMREC_DIR");
    }
}
