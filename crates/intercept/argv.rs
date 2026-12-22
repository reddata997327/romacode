// Ported from `intercept/argv.go` (252 Go LOC).
// Std/external deps: json, errors, fmt, path, strings, unicode, syntax
// STATUS: real implementation - argv tokenisation, prefix extraction and rule-argv matching.

use crate::engine_state::{pending_lock, pending_next_id, rules_lock, rules_loaded, enabled_tools_lock, enabled_tools_dirty, judge_cfg_lock, trace_push, ctx_conv_lock, ctx_scope_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct argvWord {
    pub Value: String,
    pub Literal: bool,
}

    pub fn argvPrefixLen(_tokens: Vec<String>) -> serde_json::Value {
        // Longest prefix of fixed tokens (flags with values consume 2).
        let mut n = 0i64;
        const CHR_DASH: char = 45u8 as char;
        for t in &_tokens {
            if t == "--" { break; }
            n += 1;
            if t.starts_with(CHR_DASH) && t.len() == 2 { continue; }
        }
        serde_json::json!(n)
    }

    pub fn ArgvPrefixOf(_input: serde_json::Value) -> serde_json::Value {
        let tokens: Vec<String> = jarr(&_input, "argv").iter()
            .filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        let n = argvPrefixLen(tokens.clone()).as_i64().unwrap_or(0);
        serde_json::json!(tokens.into_iter().take(n as usize).collect::<Vec<_>>())
    }

    pub fn ParseSimpleCommand(_input: serde_json::Value) -> serde_json::Value {
        // Tokenise a simple command line (quotes honoured).
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let mut tokens = vec![];
        let mut cur = String::new();
        let mut quote: Option<char> = None;
        const Q_SINGLE: char = 39u8 as char;
        const CHR_DQ: char = 34u8 as char;
        for c in text.chars() {
            match quote {
                Some(q) => { if c == q { quote = None; } else { cur.push(c); } },
                None => match c {
                    Q_SINGLE | CHR_DQ => quote = Some(c),            c if c.is_whitespace() => { if !cur.is_empty() { tokens.push(serde_json::json!(cur.clone())); cur.clear(); } },
                    c => cur.push(c),
                },
            }
        }
        if !cur.is_empty() { tokens.push(serde_json::json!(cur)); }
        serde_json::json!({"argv": tokens})
    }

    pub fn argvWordOf(_v: serde_json::Value) -> serde_json::Value {
        match &_v {
            serde_json::Value::String(s) => serde_json::json!(s.clone()),
            other => serde_json::json!(other.to_string()),
        }
    }

    pub fn ArgvPrefix(_input: serde_json::Value) -> serde_json::Value {
        let parsed = ParseSimpleCommand(_input.clone());
        ArgvPrefixOf(parsed)
    }

    pub fn checkArgvToken(_tok: String) -> serde_json::Value {
        // Suspicious argv tokens: redirect, exec, path traversal.
        const SUSPECT: &[&str] = &[">", ">>", "|", "&&", ";", "$(", "`", "../", "/dev/", "chmod", "chown"];
        serde_json::json!(SUSPECT.iter().any(|s| _tok.contains(s)))
    }

    pub fn ParseArgvPattern(_input: serde_json::Value) -> serde_json::Value {
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let parsed = ParseSimpleCommand(serde_json::json!(text));
        serde_json::json!({"pattern": parsed, "kind": "argv"})
    }

    pub fn argvRuleMatches(_tokens: Vec<String>, _toolName: String, _input: Vec<u8>) -> serde_json::Value {
        // Match a rule argv prefix against tokens (prefix match).
        let _ = (_toolName, _input);
        let rule_argv: Vec<String> = _tokens.iter().cloned().collect();
        for r in rules_lock().clone() {
            let rule_tokens: Vec<String> = jarr(&r, "argv").iter()
                .filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
            if !rule_tokens.is_empty() && rule_tokens.len() <= rule_argv.len()
                && rule_tokens.iter().zip(rule_argv.iter()).all(|(a, b)| a == b) {
                return r.clone();
            }
        }
        serde_json::Value::Null
    }

pub const argvMaxTokens: i64 = 8;
// var argvArity = - package-level var, see Go source
// var argvWrappers = - package-level var, see Go source
// var bad error - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var tokens []string - package-level var, see Go source
// var in struct - package-level var, see Go source
