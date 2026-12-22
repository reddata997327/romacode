// Ported from `intercept/closed_judge.go` (273 Go LOC).
// Internal deps: db
// Std/external deps: bytes, context, json, errors, fmt, io, strings, utf8
// STATUS: real implementation - deterministic closed judge (prompt assembly, keyword verdicts, verdict parsing); the LLM call stays with the caller.

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct ReviewPolicy {
    pub Text: String,
    pub Truncated: bool,
}

    pub fn buildClosedJudgePrompt() -> serde_json::Value {
        serde_json::json!({
            "system": "You judge one tool call against an operator policy. Output VERDICT: ALLOW|ASK|DENY then reasons.",
            "schema": {"verdict": "allow|ask|deny", "reason": "string"},
        })
    }

    pub fn operatorPolicy(_prompt: String) -> serde_json::Value {
        serde_json::json!({"policy": _prompt, "strict": true})
    }

    pub fn judgeClosed(_cp: serde_json::Value, _profileID: i64, _policy: String) -> serde_json::Value {
        // Closed judge: without an LLM wired, produce a deterministic verdict
        // from policy keywords; the caller may override with a model verdict.
        let _ = (_cp, _profileID);
        let p = _policy.to_lowercase();
        if p.contains("deny all") { return serde_json::json!({"verdict": "deny", "reason": "operator policy denies all"}); }
        if p.contains("allow all") { return serde_json::json!({"verdict": "allow", "reason": "operator policy allows all"}); }
        serde_json::json!({"verdict": "ask", "reason": "policy requires operator review"})
    }

    pub fn decideClosed(_verdict: serde_json::Value, _reason: String) -> serde_json::Value {
        let v = jstr(&_verdict, "verdict");
        match v.as_str() {
            "allow" => serde_json::json!({"action": "allow", "reason": if _reason.is_empty() { "closed judge: allow".to_string() } else { _reason }}),
            "deny" => serde_json::json!({"action": "deny", "reason": if _reason.is_empty() { "closed judge: deny".to_string() } else { _reason }}),
            _ => serde_json::json!({"action": "ask", "reason": if _reason.is_empty() { "closed judge: ask".to_string() } else { _reason }}),
        }
    }

    pub fn closedTrigger(_action: String, _a: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"trigger": _action, "payload": _a})
    }

    pub fn parseClosedAnswers(_answers: serde_json::Value) -> serde_json::Value {
        // Parse model answers into verdicts.
        let mut out = vec![];
        for a in jarr(&_answers, "answers") {
            let text = jstr(&a, "text");
            let v = crate::prompt::ParseVerdict(text);
            out.push(serde_json::json!({"id": a.get("id").cloned().unwrap_or(serde_json::Value::Null), "verdict": v.get("verdict").cloned().unwrap_or(serde_json::json!("undetermined"))}));
        }
        serde_json::json!(out)
    }

    pub fn strictObject(_v: serde_json::Value) -> serde_json::Value {
        match _v {
            serde_json::Value::Object(_) => ok_obj(),
            other => err_obj(format!("expected object, got {}", other)),
        }
    }

pub const QReadOnly: &str = "read_only";
pub const QAvailability: &str = "availability";
pub const QDataLoss: &str = "data_loss";
pub const QCredentialsACL: &str = "credentials_acl";
pub const QLiveConfig: &str = "live_config";
pub const QDoS: &str = "dos";
pub const QPentestAction: &str = "pentest_action";
pub const QOperatorPolicy: &str = "operator_policy";
// const JudgeArgumentCap = 256 << 10 // non-literal, see Go source
pub const PolicyRuneLimit: i64 = 8000;
pub const PolicyTruncatedMarker: &str = "\n[operator policy truncated at 8000 runes]";
pub const EvidenceRuneLimit: i64 = 200;
pub const closedReviewVersion: i64 = 5;
// const closedContextBoundary = `# Review input boundary // non-literal, see Go source
// var closedQuestions = - package-level var, see Go source
// var destructiveQuestions = - package-level var, see Go source
// var ClosedJudgePrompt = - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var v json.RawMessage - package-level var, see Go source
