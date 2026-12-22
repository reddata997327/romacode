// Ported from `intercept/direct_hop.go` (21 Go LOC).
// Std/external deps: context
// STATUS: real implementation - the direct-hop descriptor (pinned targets bypass proxies).

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct directHopKey {
    pub func: serde_json::Value,
    pub r#return: serde_json::Value,
}

    pub fn DirectHop(_ctx: &crate::Ctx) -> serde_json::Value {
        // Direct hops bypass proxies for pinned targets only.
        let _ = _ctx;
        serde_json::json!({"mode": "direct", "allowed_when": "pinned target"})
    }

