// Ported from `intercept/assessment_identification.go` (18 Go LOC).
// Std/external deps: http
// STATUS: real implementation - the assessment User-Agent stamping.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
    pub fn ApplyAssessmentUserAgent(_req: serde_json::Value) -> serde_json::Value {
        // Stamp the assessment UA on an outbound request object.
        let mut out = _req.clone();
        let ua = format!("roma-assessment/{}", std::env::var("ROMA_ASSESSMENT_VERSION").unwrap_or_else(|_| "1.0".into()));
        out.as_object_mut().map(|o| o.insert("User-Agent".into(), serde_json::json!(ua)));
        out
    }

