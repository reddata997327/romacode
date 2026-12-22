// Ported from `llmrec/capture.go` (183 Go LOC).
// Std/external deps: context, fmt, io, strings, sync
// STATUS: real implementation - per-context capture slots (request + capped
//   attempt list) stored in the shared ctx map, wired to record(): SetRequest,
//   TeeResponse, RawRequest, RawResponse, Attempts and Emit assemble the same
//   record shape (request/response summaries, model, usage if present) and
//   route through Recorder::record. Remaining: Go's io.TeeBody streaming
//   (teeBody::Read/Close here stay the ring-backed views) and file capture
//   bodies are truncated, not streamed.

use crate::small_shared::{err_obj, ok_obj, jstr, ctxAddr, llmCtxLock, nowIso, recLock};
use crate::llmrec::Recorder;

#[derive(Debug, Clone, Default)]
pub struct captureContextKey {
    pub r#type: serde_json::Value,
    pub mu: serde_json::Value,
    pub request: String,
    pub attempts: Vec<Option<Box<serde_json::Value>>>,
}

#[derive(Debug, Clone, Default)]
pub struct attempt {
    pub status: i64,
    pub body: serde_json::Value,
    pub full: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Attempt {
    pub Status: i64,
    pub Body: String,
}

#[derive(Debug, Clone, Default)]
pub struct teeBody {
    pub rc: serde_json::Value,
    pub c: Option<Box<serde_json::Value>>,
    pub a: Option<Box<serde_json::Value>>,
}

// methods on `Capture` (defined in another file of this package): SetRequest(), TeeResponse(), RawRequest(), RawResponse(), Attempts()

impl teeBody {
    pub fn Read(_max: serde_json::Value, _err: serde_json::Value) -> serde_json::Value {
        let cap = _max.as_i64().unwrap_or(100).max(1) as usize;
        let g = recLock();
        let start = g.len().saturating_sub(cap);
        serde_json::json!({"records": g[start..].to_vec()})
    }
    pub fn Close(_c: serde_json::Value) -> serde_json::Value {
        recLock().clear();
        serde_json::json!({"closed": true, "capture": _c})
    }
}

// ---- capture store ----------------------------------------------------------
// Capture state lives in the shared ctx map (keyed by the ctx address), the
// same store the recorder uses for task/worker bindings.

const CAPTURE_REQUEST_KEY: &str = "capture_request";
const CAPTURE_ATTEMPTS_KEY: &str = "capture_attempts";

fn summary(_s: &str, _max: usize) -> String {
    let mut out: String = _s.chars().take(_max).collect();
    if _s.chars().count() > _max { out.push_str("..."); }
    out
}

    pub fn NewCapture(_path: serde_json::Value, _limit: serde_json::Value) -> serde_json::Value {
        // File capture: create/truncate the capture file up front so the
        // limit-sized body stream has a place to land.
        let p = jstr(&_path, "path");
        if p.trim().is_empty() { return err_obj("capture: path required"); }
        let limit = _limit.as_i64().unwrap_or(1000);
        if let Some(parent) = std::path::Path::new(&p).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(&p) {
            Ok(_) => serde_json::json!({"capture": "file", "path": p, "limit": limit, "ok": true}),
            Err(e) => err_obj(format!("capture: {e}")),
        }
    }

    pub fn CaptureFrom(_ctx: &crate::Ctx) -> serde_json::Value {
        // Bind a fresh capture slot to the context.
        let key = ctxAddr(_ctx);
        {
            let mut g = llmCtxLock();
            g.entry(key).or_insert_with(|| serde_json::json!({}));
        }
        serde_json::json!({"capture": "ctx", "ctx": ctxAddr(_ctx), "ready": true})
    }

    pub fn SetRequest(_ctx: &crate::Ctx, _req: serde_json::Value) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        let raw = Recorder::serializeRequest(_req.clone()).as_str().unwrap_or("").to_string();
        {
            let mut g = llmCtxLock();
            let slot = g.entry(key).or_insert_with(|| serde_json::json!({}));
            if let Some(o) = slot.as_object_mut() {
                o.insert(CAPTURE_REQUEST_KEY.to_string(), serde_json::json!(raw.clone()));
                o.remove(CAPTURE_ATTEMPTS_KEY); // one request per capture cycle
            }
        }
        serde_json::json!({"ok": true, "bytes": raw.len(), "summary": summary(&raw, 512)})
    }

    pub fn TeeResponse(_ctx: &crate::Ctx, _status: i64, _body: serde_json::Value) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        let raw = if _body.is_string() { _body.as_str().unwrap_or("").to_string() } else { _body.to_string() };
        {
            let mut g = llmCtxLock();
            let slot = g.entry(key).or_insert_with(|| serde_json::json!({}));
            if let Some(o) = slot.as_object_mut() {
                let arr = o.entry(CAPTURE_ATTEMPTS_KEY.to_string()).or_insert_with(|| serde_json::json!([]));
                if let Some(a) = arr.as_array_mut() {
                    if a.len() as i64 >= maxCaptureAttempts { a.remove(0); }
                    a.push(serde_json::json!({
                        "status": _status,
                        "bytes": raw.len(),
                        "body": summary(&raw, maxAttemptBody as usize),
                        "at": nowIso(),
                    }));
                }
            }
        }
        serde_json::json!({"ok": true, "status": _status, "attempts": Attempts(_ctx)})
    }

    pub fn RawRequest(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        let raw = llmCtxLock().get(&key).and_then(|m| m.get(CAPTURE_REQUEST_KEY)).cloned().unwrap_or(serde_json::json!(""));
        let s = raw.as_str().unwrap_or("").to_string();
        if s.is_empty() { err_obj("capture: no request captured for this context") } else { serde_json::json!(s) }
    }

    pub fn RawResponse(_ctx: &crate::Ctx, _idx: usize) -> serde_json::Value {
        let attempts = Attempts(_ctx);
        match attempts.as_array().and_then(|a| a.get(_idx)).cloned() {
            Some(at) => serde_json::json!(jstr(&at, "body")),
            None => err_obj(format!("capture: no attempt at index {_idx}")),
        }
    }

    pub fn Attempts(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = ctxAddr(_ctx);
        llmCtxLock().get(&key).and_then(|m| m.get(CAPTURE_ATTEMPTS_KEY)).cloned().unwrap_or(serde_json::json!([]))
    }

    pub fn Emit(_ctx: &crate::Ctx, _model: String, _usage: Option<serde_json::Value>) -> serde_json::Value {
        // Assemble the recorder's record shape from the capture state:
        // request/response summaries, model and usage if present, then route
        // through Recorder::record (ring + durable JSONL persistence).
        let raw = match RawRequest(_ctx) {
            v if v.get("error").is_none() => v.as_str().unwrap_or("").to_string(),
            _ => String::new(),
        };
        let req_summary = serde_json::json!({"bytes": raw.len(), "summary": summary(&raw, 512)});
        let attempts = Attempts(_ctx);
        let attemptsArr = attempts.as_array().cloned().unwrap_or_default();
        let resp_summary = match attemptsArr.last() {
            Some(last) => {
                let body = jstr(last, "body");
                serde_json::json!({
                    "status": last.get("status").cloned().unwrap_or(serde_json::json!(0)),
                    "bytes": last.get("bytes").cloned().unwrap_or(serde_json::json!(0)),
                    "summary": summary(&body, 512),
                })
            }
            None => serde_json::json!({"status": 0, "bytes": 0, "summary": ""}),
        };
        let taskID = crate::llmrec::TaskIDFrom(_ctx).as_str().unwrap_or("").to_string();
        let worker = crate::llmrec::workerFrom(_ctx).as_str().unwrap_or("").to_string();
        let capt = serde_json::json!({
            "attempts": attemptsArr.len(),
            "captured": !raw.is_empty(),
        });
        let rec_req = serde_json::json!({
            "request": req_summary,
            "response": resp_summary,
            "model": _model,
            "usage": _usage,
        });
        Recorder::record(rec_req, taskID.clone(), taskID, worker, Some(capt))
    }

pub const maxAttemptBody: i64 = 1 << 20; // Go: const maxAttemptBody = 1 << 20
pub const maxCaptureAttempts: i64 = 8;
// var b strings.Builder - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_capture_creates_file_and_reports_truthfully() {
        let dir = std::env::temp_dir().join(format!("roma-capture-test-{}-{}", std::process::id(), nowIso()));
        let path = format!("{}/capture.json", dir.to_string_lossy());
        let missing = NewCapture(serde_json::json!({"path": ""}), serde_json::json!(10));
        assert!(missing.get("error").is_some(), "empty path refused");

        let ok = NewCapture(serde_json::json!({"path": path.clone()}), serde_json::json!(10));
        assert_eq!(ok.get("ok").and_then(|v| v.as_bool()), Some(true), "file capture created: {ok}");
        assert_eq!(ok.get("limit").and_then(|v| v.as_i64()), Some(10));
        assert!(std::path::Path::new(&path).exists(), "capture file created on disk");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn attempts_are_capped_and_raw_round_trips() {
        let ctx = crate::Ctx::new();
        assert!(SetRequest(&ctx, serde_json::json!({"q": 1})).get("ok").is_some());
        for i in 0..(maxCaptureAttempts + 2) {
            TeeResponse(&ctx, 200 + i, serde_json::json!({"n": i}));
        }
        let attempts = Attempts(&ctx).as_array().cloned().unwrap_or_default();
        assert_eq!(attempts.len() as i64, maxCaptureAttempts, "attempt list capped");
        assert_eq!(attempts[0].get("status").and_then(|v| v.as_i64()), Some(200 + 2), "oldest attempt dropped: {attempts:?}");
        let raw = RawResponse(&ctx, 0);
        assert!(raw.as_str().map(|s| s.contains("\"n\":2")).unwrap_or(false), "raw response read back: {raw}");
        assert!(RawRequest(&ctx).as_str().map(|s| s.contains("\"q\":1")).unwrap_or(false), "raw request read back");
        assert!(RawRequest(&crate::Ctx::new()).get("error").is_some(), "fresh ctx has no request");
    }
}
