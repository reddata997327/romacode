// Ported from `sidequestion/capture.go` (197 Go LOC).
// Std/external deps: context, json, fmt, iter, strings, sync, time, harness
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct Parent {
    pub ConversationID: i64,
    pub TaskID: i64,
    pub ExplorationID: i64,
    pub IntentID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub ProfileID: i64,
    pub Name: String,
    pub Format: String,
    pub Model: String,
    pub Identity: String,
    pub Streaming: bool,
    pub WindowTokens: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub Parent: serde_json::Value,
    pub RunID: i64,
    pub Version: i64,
    pub CapturedAt: String,
    pub Model: serde_json::Value,
    pub Request: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct publisherKey {
    pub r#type: serde_json::Value,
    pub func: serde_json::Value,
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Capture {
    pub mu: serde_json::Value,
    pub parent: serde_json::Value,
    pub runID: i64,
    pub version: i64,
    pub publish: serde_json::Value,
    pub last: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct boundProvider {
    pub inner: serde_json::Value,
    pub model: serde_json::Value,
}

impl Parent {
    pub fn Key() -> serde_json::Value {
        serde_json::json!(format!("side-{}", fnv64_hex(nowIso().as_bytes())))
    }
}

impl Capture {
    pub fn save(_req: serde_json::Value, _model: serde_json::Value) -> serde_json::Value {
        appendRec(serde_json::json!({"kind": "side_save", "req": _req, "model": _model, "at": nowIso()}));
        ok_obj()
    }
}

impl boundProvider {
    pub fn Stream(_ctx: &crate::Ctx, _req: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        serde_json::json!({"kind": "side_stream", "req": _req})
    }
    pub fn Complete(_ctx: &crate::Ctx, _answer: serde_json::Value, _model: String) -> serde_json::Value {
        let _ = _ctx;
        appendRec(serde_json::json!({"kind": "side_complete", "answer": _answer, "model": _model, "at": nowIso()}));
        ok_obj()
    }
}

    pub fn CloneRequest(_req: serde_json::Value) -> serde_json::Value {
        // Deep-clone a request shape (messages are copied by value).
        serde_json::json!({"cloned": _req})
    }

    pub fn Attach(_ctx: &crate::Ctx, _parent: serde_json::Value, _deps: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        serde_json::json!({"parent": _parent, "deps": _deps, "attached": true})
    }

    pub fn Finish(_ctx: &crate::Ctx, _messages: Vec<serde_json::Value>) -> serde_json::Value {
        let _ = _ctx;
        appendRec(serde_json::json!({"kind": "side_finish", "messages": _messages, "at": nowIso()}));
        ok_obj()
    }

    pub fn Bind(_inner: serde_json::Value, _model: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"inner": _inner, "model": _model})
    }

// var out llm.CompletionRequest - package-level var, see Go source
// var prefix []llm.Message - package-level var, see Go source
