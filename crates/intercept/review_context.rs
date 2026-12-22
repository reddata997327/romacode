// Ported from `intercept/review_context.go` (73 Go LOC).
// Std/external deps: context, json, fmt, strings
// STATUS: real implementation - the review context bag (working dir + background) over the ctx registry.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct ReviewBackground {
    pub Source: String,
    pub Text: String,
    pub Truncated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ReviewInput {
    pub Version: i64,
    pub WorkingDir: String,
    pub Background: Option<Box<serde_json::Value>>,
    pub OperatorPolicy: Option<Box<serde_json::Value>>,
    pub Tool: String,
    pub Arguments: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct reviewContextKey {
    pub r#type: serde_json::Value,
    pub workingDir: String,
    pub background: serde_json::Value,
}

    pub fn WithReviewContext(_ctx: &crate::Ctx, _workingDir: String, _background: serde_json::Value) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_review_lock().insert(key.clone(), serde_json::json!({"workingDir": _workingDir, "background": _background}));
        serde_json::json!({"ctx": key})
    }

    pub fn WithReviewWorkingDirectory(_ctx: &crate::Ctx, _workingDir: String) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        let mut map = ctx_review_lock();
        let entry = map.get(&key).cloned().unwrap_or(serde_json::json!({}));
        let mut e = entry;
        e.as_object_mut().map(|o| o.insert("workingDir".into(), serde_json::json!(_workingDir)));
        map.insert(key.clone(), e);
        serde_json::json!({"ctx": key})
    }

    pub fn BuildReviewInput(_ctx: &crate::Ctx, _tool: String, _input: serde_json::Value) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        let rc = ctx_review_lock().get(&key).cloned().unwrap_or(serde_json::json!({}));
        serde_json::json!({
            "tool": _tool,
            "input": _input,
            "workingDir": jstr(&rc, "workingDir"),
            "background": rc.get("background").cloned().unwrap_or(serde_json::json!(false)),
        })
    }

pub const reviewTextLimit: i64 = 4000;
pub const BackgroundUserMessage: &str = "user_message";
// var cut bool - package-level var, see Go source
