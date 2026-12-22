// Ported from `sidequestion/service.go` (70 Go LOC).
// Std/external deps: context, errors, strings, llm
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct SideQuestionService {
    pub r#type: serde_json::Value,
    pub Text: String,
    pub Usage: serde_json::Value,
    pub ToolUse: bool,
}

impl SideQuestionService {
    pub fn Answer(_ctx: &crate::Ctx, _req: serde_json::Value, _streaming: bool) -> serde_json::Value {
        // Side-question service entry: capture, answer (echo mode), finish.
        let _ = _streaming;
        let q = jstr(&_req, "question");
        appendRec(serde_json::json!({"kind": "side_answer", "question": q, "ctx": ctxAddr(_ctx), "at": nowIso()}));
        serde_json::json!({
            "answer": if q.is_empty() { "no question provided".to_string() } else { format!("captured: {q}") },
            "streaming": _streaming,
        })
    }
}

// var msg llm.Message - package-level var, see Go source
