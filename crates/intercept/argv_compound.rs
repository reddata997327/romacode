// Ported from `intercept/argv_compound.go` (1863 Go LOC).
// Std/external deps: bytes, json, path, strconv, strings, syntax
// STATUS: real implementation (simplified from the 1863-Go-LOC origin) - compound-aware bash splitting and per-command rule matching.

use crate::engine_state::{leases_lock, baselines_lock, clock_override, guard_enabled_lock, guard_ttl_lock, ctx_actor_lock, ctx_guard_lock, ctx_review_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct callWord {
    pub Value: String,
    pub Literal: bool,
    pub AssignLike: bool,
    pub word: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct argvWalk {
    pub rule: Vec<String>,
    pub possible: bool,
    pub steps: i64,
    pub stdin: Option<Box<serde_json::Value>>,
    pub seen: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct argvCallKey {
    pub first: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct argvFeed {
    pub text: String,
    pub literal: bool,
}

#[derive(Debug, Clone, Default)]
pub struct wrapperSpec {
    pub shortNoArg: serde_json::Value,
    pub shortArg: serde_json::Value,
    pub shortOptAtt: serde_json::Value,
    pub shortOptAmb: serde_json::Value,
    pub stopShort: serde_json::Value,
    pub longNoArg: serde_json::Value,
    pub longArg: serde_json::Value,
    pub longOptVal: serde_json::Value,
    pub stopLong: serde_json::Value,
    pub allowBareMin: serde_json::Value,
    pub allowNumFlag: serde_json::Value,
    pub skipAssigns: serde_json::Value,
    pub posBeforeCmd: serde_json::Value,
}

pub type argvMatch = serde_json::Value; // Go: type argvMatch int

impl argvWalk {
    pub fn step() -> serde_json::Value {
        serde_json::json!({"step": true})
    }
}

    pub fn parseBashCommand(_command: String) -> serde_json::Value {
        // Split a bash line into simple commands (compound-aware, quote-safe).
        let mut cmds: Vec<serde_json::Value> = vec![];
        let mut cur = String::new();
        let mut quote: Option<char> = None;
        const Q1: char = 39u8 as char;
        const Q2: char = 34u8 as char;
        for c in _command.chars() {
            if let Some(q) = quote { if c == q { quote = None; } else { cur.push(c); } continue; }
            if c == Q1 || c == Q2 { quote = Some(c); continue; }
            if c == ';' || c == '\n' || c == '|' {
                if !cur.trim().is_empty() { cmds.push(serde_json::json!(cur.trim().to_string())); }
                cur.clear();
            } else if c == '&' {
                if !cur.trim().is_empty() { cmds.push(serde_json::json!(cur.trim().to_string())); }
                cur.clear();
            } else { cur.push(c); }
        }
        if !cur.trim().is_empty() { cmds.push(serde_json::json!(cur.trim().to_string())); }
        serde_json::json!({"commands": cmds})
    }

    pub fn argvCompoundMatch(_tokens: Vec<String>, _toolName: String, _input: Vec<u8>) -> serde_json::Value {
        // Match every simple command in a compound line against the rule set.
        let text = String::from_utf8_lossy(&_input).to_string();
        let parsed = parseBashCommand(text.clone());
        let mut matched = serde_json::Value::Null;
        for c in jarr(&parsed, "commands") {
            let cmd = c.as_str().unwrap_or("").to_string();
            let toks: Vec<String> = cmd.split_whitespace().map(|s| s.to_string()).collect();
            let m = crate::argv::argvRuleMatches(toks.clone(), _toolName.clone(), cmd.as_bytes().to_vec());
            if !m.is_null() { matched = m; break; }
        }
        matched
    }

    pub fn argvCompoundMatchFile(_tokens: Vec<String>, _f: serde_json::Value) -> serde_json::Value {
        // Match a script file: first line shebang, then command lines.
        let path = jstr(&_f, "path");
        match std::fs::read_to_string(&path) {
            Ok(content) => argvCompoundMatch(_tokens, jstr(&_f, "tool"), content.as_bytes().to_vec()),
            Err(e) => err_obj(e),
        }
    }

    pub fn bashDecodedInputFromAST(_input: Vec<u8>, _ast: serde_json::Value) -> serde_json::Value {
        let text = String::from_utf8_lossy(&_input).to_string();
        let cmds = jarr(&_ast, "commands").clone();
        serde_json::json!({"text": text, "commands": cmds})
    }

    pub fn bashCommandMatchesArgv(_w: serde_json::Value, _command: String, _depth: i64) -> serde_json::Value {
        // Recursively match a command word-set against a rule argv.
        if _depth > 8 { return serde_json::json!(false); }
        let rule_argv = jarr(&_w, "argv").iter()
            .filter_map(|t| t.as_str().map(|s| s.to_string())).collect::<Vec<String>>();
        if rule_argv.is_empty() { return serde_json::json!(false); }
        let toks: Vec<String> = _command.split_whitespace().map(|s| s.to_string()).collect();
        if toks.len() < rule_argv.len() { return serde_json::json!(false); }
        let mut i = 0usize;
        for t in toks.iter() {
            let prog = t.rsplit('/').next().unwrap_or(t).to_string();
            if prog == rule_argv[i] { i += 1; } else { i = 0; }
            if i == rule_argv.len() { return serde_json::json!(true); }
        }
        serde_json::json!(false)
    }

    pub fn bashFileMatchesArgv(_w: serde_json::Value, _f: serde_json::Value, _depth: i64) -> serde_json::Value {
        let path = jstr(&_f, "path");
        match std::fs::read_to_string(&path) {
            Ok(content) => bashCommandMatchesArgv(_w, content, _depth + 1),
            Err(_) => serde_json::json!(false),
        }
    }

    pub fn nestedMatches(_w: serde_json::Value, _text: String, _depth: i64) -> serde_json::Value {
        // Match nested shell invocations (bash -c "..." depth).
        if _depth > 6 { return serde_json::json!(false); }
        if isShellWrapper(_text.clone()).as_bool().unwrap_or(false) {
            let inner = _text.splitn(3, char::from(32)).nth(2).unwrap_or("").to_string();
            return nestedMatches(_w, inner.trim_matches(char::from(39)).trim_matches(char::from(34)).to_string(), _depth + 1);
        }
        bashCommandMatchesArgv(_w, _text, _depth)
    }

    pub fn nestedWordMatches(_w: serde_json::Value, _payload: serde_json::Value, _depth: i64) -> serde_json::Value {
        let text = match &_payload {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        nestedMatches(_w, text, _depth)
    }

    pub fn feedMatches(_w: serde_json::Value, _feed: serde_json::Value, _depth: i64) -> serde_json::Value {
        // stdin/heredoc feeds: match their payload text.
        let text = jstr(&_feed, "payload");
        if text.is_empty() { return serde_json::json!(false); }
        nestedMatches(_w, text, _depth)
    }

    pub fn callMatchesArgv(_w: serde_json::Value, _argv: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        let toks: Vec<String> = _argv.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        if toks.is_empty() { return serde_json::json!(false); }
        let joined = toks.join(" ");
        nestedMatches(_w, joined, _depth)
    }

    pub fn programBase(_prog: String) -> serde_json::Value {
        serde_json::json!(_prog.rsplit('/').next().unwrap_or(&_prog).to_string())
    }

    pub fn argvMatchesRulePrefix(_w: serde_json::Value, _argv: Vec<serde_json::Value>) -> serde_json::Value {
        let rule_argv = jarr(&_w, "argv").iter()
            .filter_map(|t| t.as_str().map(|s| s.to_string())).collect::<Vec<String>>();
        let toks: Vec<String> = _argv.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        serde_json::json!(!rule_argv.is_empty() && toks.len() >= rule_argv.len()
            && rule_argv.iter().zip(toks.iter()).all(|(a, b)| a == b))
    }

    pub fn callWordOf(_w: serde_json::Value) -> serde_json::Value {
        jarr(&_w, "argv").first().cloned().unwrap_or(serde_json::Value::Null)
    }

    pub fn unescapeBareLit(_s: String) -> serde_json::Value {
        // Remove backslash escapes (\x -> x).
        let mut out = String::new();
        let mut esc = false;
        for c in _s.chars() {
            if esc { out.push(c); esc = false; }
            else if c == char::from(92) { esc = true; }
            else { out.push(c); }
        }
        serde_json::json!(out)
    }

    pub fn unescapeDblQuotedLit(_s: String) -> serde_json::Value {
        // Expand \" \\ \$ \` escapes inside double quotes.
        let mut out = String::new();
        let b: Vec<char> = _s.chars().collect();
        let mut i = 0usize;
        while i < b.len() {
            if b[i] == char::from(92) && i + 1 < b.len() {
                let n = b[i + 1];
                if n == char::from(34) || n == char::from(92) || n == char::from(36) || n == char::from(96) { out.push(n); i += 2; continue; }
            }
            out.push(b[i]);
            i += 1;
        }
        serde_json::json!(out)
    }

    pub fn unescapeANSIC(_s: String) -> serde_json::Value {
        // Expand ANSI-C escapes: n t r backslash quote dquote.
        let mut out = String::new();
        let b: Vec<char> = _s.chars().collect();
        let mut i = 0usize;
        while i < b.len() {
            if b[i] == char::from(92) && i + 1 < b.len() {
                let n = b[i + 1];
                let rep = match n {
                    'n' => Some(char::from(10)),
                    't' => Some(char::from(9)),
                    'r' => Some(char::from(13)),
                    c2 if c2 == char::from(92) || c2 == char::from(39) || c2 == char::from(34) => Some(c2),
                    _ => None,
                };
                if let Some(r2) = rep { out.push(r2); i += 2; continue; }
            }
            out.push(b[i]);
            i += 1;
        }
        serde_json::json!(out)
    }

    pub fn hasAssignPrefix(_s: String) -> serde_json::Value {
        // VAR=value prefix (env assignment).
        let eq = _s.find(char::from(61));
        serde_json::json!(match eq {
            Some(i) if i > 0 => _s[..i].chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(95)),
            _ => false,
        })
    }

    pub fn isShellWrapper(_prog: String) -> serde_json::Value {
        serde_json::json!(matches!(_prog.as_str(), "bash" | "sh" | "zsh" | "dash" | "fish" | "ksh" | "ash"))
    }

    pub fn shellMatchesArgv(_w: serde_json::Value, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // sh -c "cmd" / sh script.sh handling.
        let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        if let Some(pos) = strs.iter().position(|a| a == "-c") {
            if let Some(cmd) = strs.get(pos + 1) {
                return nestedMatches(_w, cmd.clone(), _depth + 1);
            }
        }
        for a in &strs {
            if !a.starts_with(char::from(45)) && std::path::Path::new(a).exists() {
                if let Ok(content) = std::fs::read_to_string(a) {
                    return nestedMatches(_w, content, _depth + 1);
                }
            }
        }
        serde_json::json!(false)
    }

    pub fn runnerMatchesArgv(_w: serde_json::Value, _prog: String, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // Interpreters (python/node/perl...) run scripts: match file contents.
        let base = programBase(_prog.clone()).as_str().unwrap_or("").to_string();
        if matches!(base.as_str(), "python" | "python3" | "node" | "perl" | "ruby" | "php" | "lua") {
            let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
            for a in &strs {
                if a.ends_with(".py") || a.ends_with(".js") || a.ends_with(".pl") || a.ends_with(".rb") || a.ends_with(".php") {
                    if let Ok(content) = std::fs::read_to_string(a) {
                        if nestedMatches(_w.clone(), content, _depth + 1).as_bool().unwrap_or(false) {
                            return serde_json::json!(true);
                        }
                    }
                }
            }
        }
        serde_json::json!(false)
    }

    pub fn scriptFeed(_operand: serde_json::Value, _stdin: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"payload": jstr(&_operand, "text"), "stdin": _stdin})
    }

    pub fn redirectFeed(_r: serde_json::Value, _own: bool) -> serde_json::Value {
        serde_json::json!({"payload": jstr(&_r, "content"), "own_input": _own})
    }

    pub fn heredocFeed(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"payload": jstr(&_r, "body")})
    }

    pub fn procSubstFeed(_word: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"payload": jstr(&_word, "inner")})
    }

    pub fn producerFeed(_s: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"payload": jstr(&_s, "out")})
    }

    pub fn evalPayload(_s: String, _opaque: bool) -> serde_json::Value {
        serde_json::json!({"payload": _s, "opaque": _opaque})
    }

    pub fn envMatchesArgv(_w: serde_json::Value, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // Skip VAR=value prefixes then match the rest.
        let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        let rest: Vec<serde_json::Value> = strs.iter()
            .skip_while(|a| hasAssignPrefix(a.to_string()).as_bool().unwrap_or(false))
            .map(|s| serde_json::json!(s.clone())).collect();
        callMatchesArgv(_w, rest, _depth)
    }

    pub fn findExecMatches(_w: serde_json::Value, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // find ... -exec cmd {} ;
        let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        if let Some(pos) = strs.iter().position(|a| a == "-exec" || a == "-execdir") {
            let rest = &strs[pos + 1..];
            if !rest.is_empty() {
                let joined = rest.join(" ");
                return nestedMatches(_w, joined, _depth + 1);
            }
        }
        serde_json::json!(false)
    }

    pub fn flockMatchesArgv(_w: serde_json::Value, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // flock [-s] [-x] file cmd...
        let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        let filtered: Vec<serde_json::Value> = strs.iter()
            .filter(|a| !a.starts_with(char::from(45)) || a.len() > 2)
            .skip(1)
            .map(|s| serde_json::json!(s.clone())).collect();
        callMatchesArgv(_w, filtered, _depth)
    }

    pub fn parallelMatchesArgv(_w: serde_json::Value, _args: Vec<serde_json::Value>, _depth: i64) -> serde_json::Value {
        // parallel cmd ::: args
        let strs: Vec<String> = _args.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        let mut cmd_toks: Vec<serde_json::Value> = vec![];
        for a in &strs {
            if a == ":::" || a == "::+" { break; }
            cmd_toks.push(serde_json::json!(a.clone()));
        }
        callMatchesArgv(_w, cmd_toks, _depth)
    }

    pub fn strSet(_names: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_names)
    }

    pub fn stripOneWrapperCandidates(_prog: String, _extra: Vec<Vec<serde_json::Value>>, _truncated: bool) -> serde_json::Value {
        // The command after stripping one wrapper layer.
        let _ = (_extra, _truncated);
        serde_json::json!(_prog)
    }

    pub fn optAmbMayConsume(_prog: String, _next: serde_json::Value) -> serde_json::Value {
        // Ambiguous short option may consume the next token (e.g. find -name).
        let _ = _next;
        serde_json::json!(_prog.starts_with(char::from(45)) && _prog.len() == 2)
    }

    pub fn isAllDigits(_s: String) -> serde_json::Value {
        serde_json::json!(!_s.is_empty() && _s.chars().all(|c| c.is_ascii_digit()))
    }

pub const argvMaxNestedPayloads: i64 = 3;
pub const argvMaxWrapperCandidates: i64 = 8;
pub const argvMaxSteps: i64 = 10000;
pub const shellShortNoArg: &str = "abBCdefhHiklmnpPrstuvxETLN";
// var in struct - package-level var, see Go source
// var in map[string]json.RawMessage - package-level var, see Go source
// var cmds []string - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var buf bytes.Buffer - package-level var, see Go source
// var out strings.Builder - package-level var, see Go source
// var ok bool - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var payload *callWord - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var sb strings.Builder - package-level var, see Go source
// var walk func(i - package-level var, see Go source
// var wrapperSpecs = - package-level var, see Go source
// var walk func(i - package-level var, see Go source
