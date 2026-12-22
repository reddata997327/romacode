// Ported from `intercept/risk.go` (157 Go LOC).
// Std/external deps: json, regexp, strings
// STATUS: real implementation - ScoreRisk scores destructive commands,
// network egress, sensitive-file access, privilege escalation and filesystem
// writes from the input, plus the configured rule registry metadata
// (engine_state rules_lock: deny/block rules whose pattern matches the input
// add points). Output shape {"score","level","reasons"} is unchanged.

use crate::engine_state as _es;
use crate::engine_state::{rules_lock, trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct RiskReport {
    pub Score: serde_json::Value,
    pub Level: serde_json::Value,
    pub Reasons: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct riskSignal {
    pub reason: String,
    pub points: i64,
    pub r#match: Option<serde_json::Value>, // func-typed (Go: func(string) bool)
}

    pub fn riskLevel(_score: i64) -> serde_json::Value {
        let level = match _score { 0..=19 => "low", 20..=49 => "medium", 50..=79 => "high", _ => "critical" };
        serde_json::json!(level)
    }

    pub fn reSignal(_reason: String, _points: i64, _pattern: String) -> serde_json::Value {
        serde_json::json!({"reason": _reason, "points": _points, "pattern": _pattern})
    }

    pub fn writesFile(_cmd: String) -> serde_json::Value {
        // Heuristic: does the command line write to the filesystem?
        const WRITE_TOKENS: &[&str] = &[">", ">>", "tee ", "dd ", "rm ", "mv ", "cp ", "touch ", "truncate ", "mkfs", "shred ", "install "];
        serde_json::json!(WRITE_TOKENS.iter().any(|t| _cmd.contains(t)))
    }

    pub fn ScoreRisk(_tool: String, _input: serde_json::Value) -> serde_json::Value {
        // Real risk scoring: destructive commands, network egress, secrets.
        let mut score: i64 = 0;
        let mut reasons: Vec<String> = vec![];
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let lower = text.to_lowercase();
        let destructive = ["rm -rf", "mkfs", "dd if=", ":(){ :|:& };:", "chmod -r 000", "shutdown", "reboot", "wipefs"];
        for d in destructive {
            if lower.contains(d) { score += 40; reasons.push(reSignal("destructive command".into(), 40, d.to_string()).to_string()); break; }
        }
        if lower.contains("curl") || lower.contains("wget") || lower.contains("nc ") || lower.contains("ncat") {
            score += 15; reasons.push(reSignal("network fetch/exec".into(), 15, "net".into()).to_string());
        }
        if lower.contains("/etc/passwd") || lower.contains("/etc/shadow") || lower.contains("id_rsa") || lower.contains(".aws/credentials") {
            score += 25; reasons.push(reSignal("sensitive file access".into(), 25, "secret".into()).to_string());
        }
        if lower.contains("sudo") || lower.contains("su ") {
            score += 10; reasons.push(reSignal("privilege escalation attempt".into(), 10, "sudo".into()).to_string());
        }
        if _tool == "bash" && writesFile(text).as_bool().unwrap_or(false) {
            score += 10; reasons.push(reSignal("filesystem write".into(), 10, "write".into()).to_string());
        }
        // Rule metadata pass: deny/block rules from the registry whose
        // pattern appears in the input add fixed risk (case-insensitive).
        for r in rules_lock().clone() {
            let action = jstr(&r, "action");
            if action != "deny" && action != "block" { continue; }
            let pat = jstr(&r, "pattern");
            if pat.is_empty() || !lower.contains(&pat.to_lowercase()) { continue; }
            score += 25;
            reasons.push(reSignal(format!("matched {action} rule"), 25, pat).to_string());
            if score >= 100 { break; }
        }
        if score > 100 { score = 100; }
        serde_json::json!({"score": score, "level": riskLevel(score).as_str().unwrap_or("low"), "reasons": reasons})
    }

    pub fn riskReport(_score: i64, _reasons: Vec<String>) -> serde_json::Value {
        serde_json::json!({"score": _score, "level": riskLevel(_score).as_str().unwrap_or("low"), "reasons": _reasons})
    }

pub const riskMediumAt: i64 = 30;
pub const riskHighAt: i64 = 70;
pub const riskMax: i64 = 100;
pub const shellBase: i64 = 10;
pub const fileBase: i64 = 30;
pub const fileSensitive: i64 = 40;
pub const webBase: i64 = 10;
pub const webMutating: i64 = 30;
pub const unknownBase: i64 = 30;
// var shellSignals = - package-level var, see Go source
// var teeRE = - package-level var, see Go source
// var sensitivePathRE = - package-level var, see Go source
// var fields map[string]any - package-level var, see Go source
