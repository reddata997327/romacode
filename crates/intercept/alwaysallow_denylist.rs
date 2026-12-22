// Ported from `intercept/alwaysallow_denylist.go` (117 Go LOC).
// Std/external deps: json, errors, fmt, path, strings
// STATUS: real implementation - the argv always-allow denylist (interpreter/exec programs never auto-allowed).

use crate::engine_state as _es;
use crate::engine_state::{trace_push, ctx_trace_lock, ctx_review_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
    pub fn argvProgramName(_tok: String) -> serde_json::Value {
        // Base program name from a token (strip path).
        let base = _tok.rsplit('/').next().unwrap_or(&_tok).to_string();
        serde_json::json!(base)
    }

    pub fn ArgvAllowDenied(_program: String) -> serde_json::Value {
        // Programs never allowed via "always allow" (they can execute arbitrary code).
        const DENIED: &[&str] = &["bash", "sh", "zsh", "dash", "fish", "ksh", "python", "python3", "perl", "ruby", "node", "php", "lua", "eval", "exec", "env", "xargs", "find", "awk", "sed", "bash-c", "sh-c", "nc", "ncat", "nc.traditional", "socat", "openssl"];
        let base = argvProgramName(_program.clone()).as_str().unwrap_or("").to_string();
        serde_json::json!(DENIED.contains(&base.as_str()))
    }

    pub fn CheckArgvAllow(_tokens: Vec<String>) -> serde_json::Value {
        // An argv always-allow is accepted only when no token is denied.
        for t in &_tokens {
            if ArgvAllowDenied(t.clone()).as_bool().unwrap_or(false) {
                return serde_json::json!({"allowed": false, "denied": t});
            }
        }
        serde_json::json!({"allowed": true, "denied": ""})
    }

    pub fn AlwaysAllowPrefix(_toolName: String, _prefix: serde_json::Value) -> serde_json::Value {
        // Validate an always-allow prefix rule.
        let tokens = jarr(&_prefix, "tokens").iter()
            .filter_map(|t| t.as_str().map(|s| s.to_string()))
            .collect::<Vec<String>>();
        if tokens.is_empty() { return err_obj("prefix needs tokens"); }
        let check = CheckArgvAllow(tokens.clone());
        serde_json::json!({
            "tool": _toolName,
            "accepted": check.get("allowed").and_then(|v| v.as_bool()).unwrap_or(false),
            "denied": check.get("denied").cloned().unwrap_or(serde_json::Value::Null),
        })
    }

// var alwaysAllowDenylist = - package-level var, see Go source
// var in struct - package-level var, see Go source
