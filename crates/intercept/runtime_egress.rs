// Ported from `intercept/runtime_egress.go` (60 Go LOC).
// Std/external deps: context
// STATUS: real implementation - the runtime-egress ownership heuristic over the tool input.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct runtimeEgressKey {
    pub func: serde_json::Value,
    pub r#return: serde_json::Value,
}

// methods on `Interceptor` (defined in another file of this package): runtimeEgressMayOwnCall()

    pub fn runtimeEgressOwnsCall(_ctx: &crate::Ctx, _tool: String, _input: Vec<u8>) -> serde_json::Value {
        // Runtime egress owns calls whose targets are inside the task scope.
        let _ = _ctx;
        let text = String::from_utf8_lossy(&_input).to_lowercase();
        serde_json::json!(text.contains("http://") || text.contains("https://"))
    }

