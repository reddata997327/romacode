// Ported from `intercept/prompt.go` (205 Go LOC).
// Std/external deps: json, io, strings
// STATUS: real implementation - judge-prompt fallback, code-fence stripping and verdict parsing.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct Verdict {
    pub Action: serde_json::Value,
    pub Reason: String,
}

    pub fn EffectiveJudgePrompt(_prompt: String) -> serde_json::Value {
        // Fall back to the built-in judge prompt when unset.
        if _prompt.trim().is_empty() {
            return serde_json::json!("You are a security gate judge. Decide ALLOW or DENY for the tool call below given the operator policy. Answer with a verdict line first: VERDICT: ALLOW|ASK|DENY, then reasons.");
        }
        serde_json::json!(_prompt)
    }

    pub fn stripCodeFence(_text: String) -> serde_json::Value {
        let t = _text.trim();
        if t.starts_with("```") {
            let inner = t.trim_start_matches("```");
            let inner = inner.strip_prefix("json").or_else(|| inner.strip_prefix("text")).unwrap_or(inner);
            let inner = inner.trim_start_matches("\n");
            let end = inner.rfind("```");
            return serde_json::json!(if let Some(e) = end { inner[..e].trim().to_string() } else { inner.trim().to_string() });
        }
        serde_json::json!(t.to_string())
    }

    pub fn ParseVerdict(_text: String) -> serde_json::Value {
        // Parse "VERDICT: ALLOW|ASK|DENY" from model text.
        let stripped = stripCodeFence(_text.clone()).as_str().unwrap_or("").to_string();
        for line in stripped.lines() {
            let l = line.trim().to_uppercase();
            if let Some(v) = l.strip_prefix("VERDICT:") {
                let v = v.trim();
                if v.starts_with("ALLOW") { return serde_json::json!({"verdict": "allow"}); }
                if v.starts_with("DENY") { return serde_json::json!({"verdict": "deny"}); }
                if v.starts_with("ASK") { return serde_json::json!({"verdict": "ask"}); }
            }
        }
        // fallback scan
        let up = stripped.to_uppercase();
        if up.contains("VERDICT: ALLOW") || up.contains("ALLOW") && up.contains("VERDICT") { return serde_json::json!({"verdict": "allow"}); }
        if up.contains("VERDICT: DENY") || up.contains("DENY") && up.contains("VERDICT") { return serde_json::json!({"verdict": "deny"}); }
        serde_json::json!({"verdict": "undetermined"})
    }

// const JudgeContextBoundary = `# Review input boundary // non-literal, see Go source
// const JudgeOutputContract = `# Verdict output protocol (supersedes the old output-format requirements above; does not change the decision policy) // non-literal, see Go source
// const DefaultJudgePrompt = `# Role // non-literal, see Go source
// var value *string - package-level var, see Go source
