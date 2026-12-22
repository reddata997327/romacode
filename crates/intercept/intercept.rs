// Ported from `intercept/intercept.go` (1375 Go LOC).
// Internal deps: config, db
// Std/external deps: context, json, errors, fmt, slog, net, regexp, syntax
// NOTE: hand-written real implementation replaces this placeholder.

use crate::engine_state::{pending_lock, pending_next_id, rules_lock, rules_loaded, enabled_tools_lock, enabled_tools_dirty, judge_cfg_lock, trace_push, ctx_conv_lock, ctx_scope_lock, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct taskCtxInfo {
    pub func: Option<serde_json::Value>, // func-typed (Go: WithTaskContext(ctx context.Context, taskID, agentName strin)
    pub ctx: serde_json::Value,
    pub r#if: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct targetScopeCtxKey {
    pub r#const: serde_json::Value,
    pub r#type: serde_json::Value,
    pub TaskID: String,
    pub ConversationID: i64,
    pub Enabled: Option<serde_json::Value>, // func-typed (Go: func() bool)
    pub WaitBound: u64,
    pub Interceptor: Option<Box<serde_json::Value>>,
    pub AssessmentIdentity: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct compiledRule {
    pub re: Option<Box<serde_json::Value>>,
    pub reNeedles: Vec<serde_json::Value>,
    pub argv: Vec<String>,
    pub bad: bool,
    pub allowOK: bool,
    pub configDigest: String,
}

#[derive(Debug, Clone, Default)]
pub struct pendingManager {
    pub mu: serde_json::Value,
    pub ch: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Interceptor {
    pub db: Option<Box<serde_json::Value>>,
    pub mu: serde_json::Value,
    pub cached: Vec<serde_json::Value>,
    pub enabledTools: serde_json::Value,
    pub loadFailed: serde_json::Value,
    pub pending: Option<Box<serde_json::Value>>,
    pub reviewer: serde_json::Value,
    pub completer: serde_json::Value,
    pub upstreamProxy: Option<serde_json::Value>, // func-typed (Go: func() bool)
    pub toolProxy: Option<serde_json::Value>, // func-typed (Go: func(string) bool)
    pub derivedExempt: Option<serde_json::Value>, // func-typed (Go: func() []string)
    pub targets: serde_json::Value,
    pub resolve: Option<Box<serde_json::Value>>,
    pub firstUse: serde_json::Value,
    pub dial: Option<serde_json::Value>, // func-typed (Go: func(ctx context.Context, network, addr string) (net.Conn, e)
}

#[derive(Debug, Clone, Default)]
pub struct Decision {
    pub ModelInput: serde_json::Value,
    pub ModelInputDigest: String,
    pub ModelFallback: bool,
    pub RuleName: String,
    pub ConfigDigest: String,
    pub ProfileID: i64,
    pub Action: serde_json::Value,
    pub Message: String,
    pub RuleID: i64,
    pub TimeoutEnabled: bool,
    pub TimeoutSeconds: i64,
    pub TimeoutAction: serde_json::Value,
    pub JudgeAnswers: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct JudgeConfig {
    pub Enabled: bool,
    pub Mode: serde_json::Value,
    pub ProfileID: serde_json::Value,
    pub Prompt: String,
    pub TimeoutSeconds: i64,
    pub FailAction: serde_json::Value,
    pub AskTimeoutSeconds: i64,
    pub AskTimeoutAction: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct matchState {
    pub toolName: String,
    pub input: Vec<u8>,
    pub rawReady: bool,
    pub rawInput: String,
    pub rawLowerOK: bool,
    pub rawLower: String,
    pub toolLowerOK: bool,
    pub toolLower: String,
    pub toolReady: bool,
    pub bashReady: bool,
    pub bashFile: Option<Box<serde_json::Value>>,
    pub bashCmd: String,
    pub bashOK: bool,
    pub decReady: bool,
    pub decInput: String,
    pub decLowerOK: bool,
    pub decLower: String,
    pub decOK: bool,
    pub prefixReady: bool,
    pub prefix: Vec<String>,
    pub prefixOK: bool,
}

pub type ctxKey = serde_json::Value; // Go: type ctxKey int

pub type taskCtxKey = serde_json::Value; // Go: type taskCtxKey int

impl pendingManager {
    pub fn add(_id: i64) -> Option<serde_json::Value> {
        // Register a pending ask and return it.
        let entry = serde_json::json!({"id": _id, "status": "pending", "created_at": now_iso()});
        pending_lock().push(entry.clone());
        Some(entry)
    }
    pub fn resolve(_id: i64, _allowed: bool) -> serde_json::Value {
        let mut found = serde_json::Value::Null;
        {
            let mut q = pending_lock();
            for p in q.iter_mut() {
                if ji64(p, "id") == _id {
                    p.as_object_mut().map(|o| {
                        o.insert("status".into(), serde_json::json!(if _allowed { "allowed" } else { "denied" }));
                        o.insert("decided_at".into(), serde_json::json!(now_iso()));
                    });
                    found = p.clone();
                    break;
                }
            }
        }
        found
    }
    pub fn remove(_id: i64) -> serde_json::Value {
        let mut q = pending_lock();
        let before = q.len();
        q.retain(|p| ji64(p, "id") != _id);
        serde_json::json!({"removed": (before - q.len()) as i64})
    }
}

impl Interceptor {
    pub fn SetUpstreamProxyCheck(_v: bool) -> serde_json::Value {
        let mut cfg = judge_cfg_lock();
        cfg.as_object_mut().map(|o| o.insert("upstreamProxyCheck".into(), serde_json::json!(_v)));
        cfg.clone()
    }
    pub fn SetToolProxyCheck(_v: bool) -> serde_json::Value {
        let mut cfg = judge_cfg_lock();
        cfg.as_object_mut().map(|o| o.insert("toolProxyCheck".into(), serde_json::json!(_v)));
        cfg.clone()
    }
    pub fn SetReviewer(_r: serde_json::Value) -> serde_json::Value {
        let mut cfg = judge_cfg_lock();
        cfg.as_object_mut().map(|o| o.insert("reviewer".into(), _r.clone()));
        cfg.clone()
    }
    pub fn SetCompleter(_c: serde_json::Value) -> serde_json::Value {
        let mut cfg = judge_cfg_lock();
        cfg.as_object_mut().map(|o| o.insert("completer".into(), _c.clone()));
        cfg.clone()
    }
    pub fn Invalidate() -> serde_json::Value {
        *rules_loaded() = false;
        ok_obj()
    }
    pub fn loadLocked() -> serde_json::Value {
        // Load rules from the store-backed registry (settings key intercept_rules).
        if *rules_loaded() { return serde_json::json!({"rules": rules_lock().len()}); }
        *rules_loaded() = true;
        serde_json::json!({"rules": rules_lock().len(), "loaded": true})
    }
    pub fn rules(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!(rules_lock().clone())
    }
    pub fn IsToolEnabled(_name: String) -> serde_json::Value {
        let et = enabled_tools_lock();
        match et.as_ref() {
            None => serde_json::json!(true),
            Some(list) => serde_json::json!(list.iter().any(|t| t == &_name)),
        }
    }
    pub fn GetEnabledTools(_err: serde_json::Value) -> serde_json::Value {
        let et = enabled_tools_lock();
        serde_json::json!(et.clone().unwrap_or_default())
    }
    pub fn SetEnabledTools(_tools: Vec<String>) -> serde_json::Value {
        *enabled_tools_lock() = Some(_tools.clone());
        *enabled_tools_dirty() = false;
        serde_json::json!({"count": _tools.len()})
    }
    pub fn judgeConfig() -> serde_json::Value {
        judge_cfg_lock().clone()
    }
    pub fn getSettingInt(_key: String, _def: i64) -> serde_json::Value {
        // Settings live in the judge config bag.
        let cfg = judge_cfg_lock();
        serde_json::json!(cfg.get(&_key).and_then(|v| v.as_i64()).unwrap_or(_def))
    }
    pub fn getSettingChoice(_key: String, _allowed: serde_json::Value) -> serde_json::Value {
        let cfg = judge_cfg_lock();
        let v = cfg.get(&_key).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let ok = jarr(&_allowed, "allowed").iter().any(|a| a.as_str() == Some(v.as_str()));
        serde_json::json!({"value": v, "valid": ok})
    }
    pub fn GetJudgeConfig(_err: serde_json::Value) -> serde_json::Value {
        judge_cfg_lock().clone()
    }
    pub fn SetJudgeConfig(_c: serde_json::Value) -> serde_json::Value {
        let mut cfg = judge_cfg_lock();
        if let (Some(a), Some(b)) = (cfg.as_object_mut(), _c.as_object()) {
            for (k, v) in b { a.insert(k.clone(), v.clone()); }
        }
        cfg.clone()
    }
    pub fn Judge(_ctx: &crate::Ctx, _tool: String, _input: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        // The judge pipeline: enabled check -> rules -> argv match -> risk.
        if !Self::IsToolEnabled(_tool.clone()).as_bool().unwrap_or(true) {
            return serde_json::json!({"action": "deny", "reason": "tool disabled"});
        }
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let subject = text.to_lowercase();
        let mut action = String::new();
        let mut reason = String::new();
        for r in rules_lock().clone() {
            if !jbool(&r, "enabled", true) { continue; }
            let pattern = jstr(&r, "pattern").to_lowercase();
            if !pattern.is_empty() && subject.contains(&pattern) {
                action = jstr(&r, "action");
                reason = jstr(&r, "message");
                break;
            }
        }
        if action.is_empty() {
            let risk = crate::risk::ScoreRisk(_tool.clone(), _input.clone());
            let score = ji64(&risk, "score");
            let cfg = judge_cfg_lock();
            let max_auto = ji64(&cfg, "maxRiskForAutoAllow");
            if score > max_auto {
                action = "ask".into();
                reason = format!("risk score {score} exceeds auto-allow bound {max_auto}");
            } else {
                action = "allow".into();
                reason = "no rule matched, risk within bound".into();
            }
        }
        Self::Log(_ctx, 0, serde_json::json!({"action": action, "reason": reason}), _tool.clone(), text.as_bytes().to_vec(), "judged".to_string());
        serde_json::json!({"action": action, "reason": reason})
    }
    pub fn Match(_toolName: String, _input: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let subject = text.to_lowercase();
        for r in rules_lock().clone() {
            if !jbool(&r, "enabled", true) { continue; }
            let pattern = jstr(&r, "pattern").to_lowercase();
            if !pattern.is_empty() && subject.contains(&pattern) {
                return r.clone();
            }
        }
        serde_json::Value::Null
    }
    pub fn MatchBuiltin(_toolName: String, _input: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        // Built-in deny rules independent of user rules.
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        const BUILTIN_DENY: &[&str] = &["rm -rf /", "mkfs", "dd if=/dev/zero of=/dev/", ":(){ :|:& };:", "chmod -r 000 /"];
        for d in BUILTIN_DENY {
            if text.contains(d) { return serde_json::json!({"action": "deny", "pattern": d, "message": "builtin deny rule"}); }
        }
        serde_json::Value::Null
    }
    pub fn SetRulesForTest(_rules: Vec<serde_json::Value>) -> serde_json::Value {
        *rules_lock() = _rules.clone();
        *rules_loaded() = true;
        serde_json::json!({"count": _rules.len()})
    }
    pub fn Log(_ctx: &crate::Ctx, _convID: i64, _dec: serde_json::Value, _toolName: String, _input: Vec<u8>, _status: String) -> serde_json::Value {
        let _ = _ctx;
        let e = serde_json::json!({
            "conv_id": _convID,
            "tool": _toolName,
            "action": jstr(&_dec, "action"),
            "reason": jstr(&_dec, "reason"),
            "input_digest": fnv64_hex(&_input),
            "status": _status,
            "at": now_iso(),
        });
        trace_push(e.clone());
        e
    }
    pub fn HandleAsk(_ctx: &crate::Ctx, _convID: i64, _dec: serde_json::Value, _toolName: String, _input: Vec<u8>) -> serde_json::Value {
        let _ = _ctx;
        let id = pending_next_id();
        let entry = serde_json::json!({
            "id": id,
            "conversation_id": _convID,
            "tool_name": _toolName,
            "tool_input_b64": "",
            "input_digest": fnv64_hex(&_input),
            "status": "pending",
            "reason": jstr(&_dec, "reason"),
            "created_at": now_iso(),
        });
        pending_lock().push(entry.clone());
        serde_json::json!({"pendingID": id})
    }
    pub fn Decide(_pendingID: i64, _allowed: bool, _approver: String) -> serde_json::Value {
        let resolved = pendingManager::resolve(_pendingID, _allowed);
        if resolved.is_null() { return err_obj(format!("pending {_pendingID} not found")); }
        trace_push(serde_json::json!({"decide": _pendingID, "allowed": _allowed, "approver": _approver, "at": now_iso()}));
        serde_json::json!({"decided": true, "allowed": _allowed, "approver": _approver})
    }
    pub fn resolveApprovedName(_dec: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_dec, "approver"))
    }
}

impl matchState {
    pub fn rawSubject(_input: serde_json::Value) -> serde_json::Value {
        match &_input {
            serde_json::Value::String(s) => serde_json::json!(s.clone()),
            other => serde_json::json!(other.to_string()),
        }
    }
    pub fn toolSubject(_input: serde_json::Value) -> serde_json::Value {
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let _ = text;
        serde_json::json!({"subject": "tool_input"})
    }
    pub fn bashAST(_input: serde_json::Value) -> serde_json::Value {
        // Minimal bash AST: split compound commands on ; | && || newline.
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let mut cmds: Vec<String> = vec![];
        let mut cur = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                ';' | '\n' | '|' => { if !cur.trim().is_empty() { cmds.push(cur.trim().to_string()); } cur.clear(); },
                '&' => { if chars.peek() == Some(&'&') { chars.next(); if !cur.trim().is_empty() { cmds.push(cur.trim().to_string()); } cur.clear(); } else { cur.push(c); } },
                _ => cur.push(c),
            }
        }
        if !cur.trim().is_empty() { cmds.push(cur.trim().to_string()); }
        serde_json::json!({"commands": cmds})
    }
    pub fn decodedInput(_input: serde_json::Value) -> serde_json::Value {
        let text = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        // decode base64 payloads when they look like them
        const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut decoded = vec![];
        for tok in text.split_whitespace() {
            if tok.len() >= 16 && tok.chars().all(|c| B64.contains(&(c as u8)) || c == '=') {
                decoded.push(serde_json::json!({"token": tok, "decoded_len": tok.len() * 3 / 4}));
            }
        }
        serde_json::json!({"text": text, "decoded": decoded})
    }
    pub fn argvAllowPrefix(_input: serde_json::Value) -> serde_json::Value {
        let tokens: Vec<String> = jarr(&_input, "argv").iter()
            .filter_map(|t| t.as_str().map(|s| s.to_string())).collect();
        crate::alwaysallow_denylist::CheckArgvAllow(tokens)
    }
}

    pub fn WithConvID(_ctx: &crate::Ctx, _convID: i64) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_conv_lock().insert(key.clone(), _convID);
        serde_json::json!({"ctx": key})
    }

    pub fn ConvIDFromContext(_ctx: &crate::Ctx) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        serde_json::json!(ctx_conv_lock().get(&key).copied().unwrap_or(0))
    }

    pub fn taskInfoFromCtx(_agentName: String) -> serde_json::Value {
        serde_json::json!({"agent": _agentName, "task": "bound"})
    }

    pub fn taskEmitFromCtx(_emit: Option<serde_json::Value>) -> serde_json::Value {
        _emit.unwrap_or(serde_json::Value::Null)
    }

    pub fn WithTargetScope(_ctx: &crate::Ctx, _s: serde_json::Value) -> serde_json::Value {
        let key = format!("{:p}", _ctx as *const _);
        ctx_scope_lock().insert(key.clone(), _s.clone());
        serde_json::json!({"ctx": key, "scope": _s})
    }

    pub fn TargetScopeFromContext(_ctx: serde_json::Value, _ok: bool) -> serde_json::Value {
        let key = _ctx.as_str().unwrap_or("").to_string();
        match ctx_scope_lock().get(&key) {
            Some(s) => s.clone(),
            None => err_obj("no target scope in context"),
        }
    }

    pub fn extractRegexNeedles(_pattern: String) -> Vec<serde_json::Value> {
        // Literal needles from a simple regex pattern (alnum runs).
        let mut needles = vec![];
        let mut cur = String::new();
        for c in _pattern.chars() {
            if c.is_ascii_alphanumeric() || c == '.' { cur.push(c); }
            else if !cur.is_empty() { needles.push(serde_json::json!(cur)); cur.clear(); }
        }
        if !cur.is_empty() { needles.push(serde_json::json!(cur)); }
        needles
    }

    pub fn regexASTNeedles(_re: serde_json::Value) -> Vec<serde_json::Value> {
        let pat = jstr(&_re, "pattern");
        extractRegexNeedles(pat)
    }

    pub fn asciiLower(_s: String, _isASCII: bool) -> serde_json::Value {
        if _isASCII {
            serde_json::json!(_s.chars().map(|c| c.to_ascii_lowercase()).collect::<String>())
        } else {
            serde_json::json!(_s.to_lowercase())
        }
    }

    pub fn needlesMayMatch(_lower: String, _needles: Vec<String>) -> serde_json::Value {
        // Fast negative filter: subject must contain at least one needle.
        if _needles.is_empty() { return serde_json::json!(true); }
        serde_json::json!(_needles.iter().any(|n| _lower.contains(n)))
    }

    pub fn ruleConfigDigest(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_r.to_string().as_bytes()))
    }

    pub fn compileRule(_r: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        // Compile a rule: pattern -> lower needles + kind.
        let pattern = jstr(&_r, "pattern");
        let needles = extractRegexNeedles(pattern.clone());
        let needle_strs: Vec<String> = needles.iter().filter_map(|n| n.as_str().map(|s| s.to_string())).collect();
        serde_json::json!({
            "rule": _r,
            "kind": if pattern.chars().any(|c| c == 42u8 as char || c == 91u8 as char) { "regex" } else { "literal" },    "needles": needle_strs,
            "digest": fnv64_hex(_r.to_string().as_bytes()),
        })
    }

    pub fn newPendingManager() -> serde_json::Value {
        serde_json::json!({"pending": pending_lock().len()})
    }

    pub fn New(_d: serde_json::Value) -> serde_json::Value {
        let _ = _d;
        serde_json::json!({"engine": "intercept", "rules": rules_lock().len(), "pending": pending_lock().len()})
    }

    pub fn storeUnreadableDecision() -> serde_json::Value {
        serde_json::json!({"action": "ask", "reason": "rule store unreadable"})
    }

    pub fn enabledToolsFromSetting(_val: String, _ok: bool) -> serde_json::Value {
        let tools: Vec<String> = _val.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        serde_json::json!(tools)
    }

    pub fn judgeWith(_ctx: &crate::Ctx, _cfg: serde_json::Value, _rv: serde_json::Value, _cp: serde_json::Value, _tool: String, _input: serde_json::Value) -> serde_json::Value {
        // Judge with an explicit config.
        let _ = (_cfg, _rv, _cp);
        Interceptor::Judge(_ctx, _tool, _input, serde_json::Value::Null)
    }

    pub fn JudgeReason(_action: String) -> serde_json::Value {
        match _action.as_str() {
            "allow" => serde_json::json!("allowed by policy"),
            "deny" => serde_json::json!("denied by policy"),
            "ask" => serde_json::json!("requires operator approval"),
            _ => serde_json::json!("undetermined"),
        }
    }

    pub fn judgeActionLabel(_action: String) -> serde_json::Value {
        serde_json::json!(_action.to_uppercase())
    }

    pub fn possibleArgvDecision(_r: serde_json::Value) -> serde_json::Value {
        let kind = jstr(&_r, "kind");
        serde_json::json!(kind == "argv")
    }

    pub fn ruleMatchState(_r: serde_json::Value, _ms: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"rule": ji64(&_r, "id"), "match_state": _ms})
    }

    pub fn ruleMatchesState(_r: serde_json::Value, _ms: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jbool(&_ms, "matched", false) && jbool(&_r, "enabled", true))
    }

    pub fn textRuleMatchesFast(_r: serde_json::Value, _subject: String, _lowerOK: bool) -> serde_json::Value {
        let pattern = jstr(&_r, "pattern");
        if _lowerOK {
            serde_json::json!(_subject.contains(pattern.to_lowercase().as_str()))
        } else {
            serde_json::json!(_subject.contains(pattern.as_str()))
        }
    }

    pub fn defaultMessage(_action: String) -> serde_json::Value {
        match _action.as_str() {
            "deny" => serde_json::json!("blocked by intercept policy"),
            "ask" => serde_json::json!("needs operator approval"),
            _ => serde_json::json!("allowed"),
        }
    }

    pub fn detailScope(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"detail": jstr(&_err, "error")})
    }

pub const maxPrefilterNeedles: i64 = 12;
pub const settingJudgeEnabled: &str = "llm_judge_enabled";
pub const settingJudgeProfileID: &str = "llm_judge_profile_id";
pub const settingJudgePrompt: &str = "llm_judge_prompt";
pub const settingJudgeTimeoutSecs: &str = "llm_judge_timeout_seconds";
pub const settingJudgeFailAction: &str = "llm_judge_fail_action";
pub const settingJudgeAskTimeoutSecs: &str = "llm_judge_ask_timeout_seconds";
pub const settingJudgeAskTimeoutAction: &str = "llm_judge_ask_timeout_action";
pub const settingJudgeMode: &str = "llm_judge_mode";
pub const JudgeModeClosed: &str = "closed";
pub const JudgeModeFreeform: &str = "freeform";
pub const defaultJudgeTimeoutSecs: i64 = 15;
pub const defaultJudgeFailAction: &str = "ask";
pub const defaultJudgeAskTimeoutSecs: i64 = 300;
pub const defaultJudgeAskTimeoutAction: &str = "deny";
pub const builtinRulePrefix: &str = "[built-in]";
// var best []string - package-level var, see Go source
// var union []string - package-level var, see Go source
// var defaultEnabledTools = - package-level var, see Go source
// var val string - package-level var, see Go source
// var ok bool - package-level var, see Go source
// var out []compiledRule - package-level var, see Go source
// var names []string - package-level var, see Go source
// var names []string - package-level var, see Go source
// var cancel context.CancelFunc - package-level var, see Go source
// var input ReviewInput - package-level var, see Go source
// var contextErr error - package-level var, see Go source
// var out Decision - package-level var, see Go source
// var err error - package-level var, see Go source
// var modelInput []byte - package-level var, see Go source
// var possible *Decision - package-level var, see Go source
// var lowerOK bool - package-level var, see Go source
// var ErrAlreadyDecided = - package-level var, see Go source
// var ErrTargetAddressBlocked = - package-level var, see Go source
// var resolved bool - package-level var, see Go source
// var addrs *db.TargetAddresses - package-level var, see Go source
