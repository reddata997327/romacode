// Ported from `chatbridge/router.go` (277 Go LOC).
// Std/external deps: context, fmt, slices, sort, strings, sync, time, unicode
// STATUS: real implementation - real command parsing, a registry of command
//   handlers (OnceLock<Mutex<HashMap>>, register via router::registerHandler)
//   and real dispatch for Route/RouteCallback. Built-ins: /status /tasks
//   /approve /deny /help /pause /resume /stop /goal. Engine-backed state
//   (task store, approvals) is not linked into this crate, so those built-ins
//   answer "not available: <why>" unless a handler was registered.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

#[derive(Debug, Clone, Default)]
pub struct Access {
    pub Chats: Vec<String>,
    pub Users: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Request {
    pub Kind: serde_json::Value,
    pub ChatID: String,
    pub ChatType: serde_json::Value,
    pub UserID: String,
    pub UserName: String,
    pub Command: serde_json::Value,
    pub Args: serde_json::Value,
    pub MessageID: String,
}

#[derive(Debug, Clone, Default)]
pub struct CallbackReply {
    pub Toast: String,
    pub Edit: String,
}

#[derive(Debug, Clone, Default)]
pub struct Command {
    pub Name: serde_json::Value,
    pub Usage: serde_json::Value,
    pub Summary: serde_json::Value,
    pub Run: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Router {
    pub BotUserName: String,
    pub Commands: Vec<serde_json::Value>,
    pub Text: serde_json::Value,
    pub Callback: serde_json::Value,
    pub Now: Option<serde_json::Value>, // func-typed (Go: func() time.Time)
    pub mu: serde_json::Value,
    pub refused: serde_json::Value,
}

pub type Decision = serde_json::Value; // Go: type Decision int

// methods on `Decision` (defined in another file of this package): String()

// ---- command-handler registry ----------------------------------------------
// Go carried `Commands []Command` with Run closures on the Router struct. The
// port keeps a global registry keyed by command name (without the leading
// slash, lowercased); registered handlers win over the built-ins.

pub type CommandHandler = Arc<dyn Fn(&crate::Ctx, serde_json::Value) -> serde_json::Value + Send + Sync>;

fn handlerLock() -> MutexGuard<'static, HashMap<String, CommandHandler>> {
    static HANDLERS: OnceLock<Mutex<HashMap<String, CommandHandler>>> = OnceLock::new();
    HANDLERS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

/// Register a command handler under `name` (the name without the leading
/// slash; callers may pass "approve" or "/approve"). Registered handlers win
/// over the built-in table.
pub fn registerHandler(name: &str, handler: CommandHandler) -> serde_json::Value {
    let key = name.trim().trim_start_matches(char::from(47)).to_lowercase();
    if key.is_empty() { return err_obj("registerHandler: name required"); }
    handlerLock().insert(key.clone(), handler);
    serde_json::json!({"registered": key, "handlers": handlerNames()})
}

/// Convenience wrapper for plain fn pointers/closures without captures.
pub fn registerHandlerFn(name: &str, handler: fn(&crate::Ctx, serde_json::Value) -> serde_json::Value) -> serde_json::Value {
    registerHandler(name, Arc::new(handler))
}

/// Drop a registered handler (used to swap handlers; built-ins stay).
pub fn unregisterHandler(name: &str) -> serde_json::Value {
    let key = name.trim().trim_start_matches(char::from(47)).to_lowercase();
    let removed = handlerLock().remove(&key).is_some();
    serde_json::json!({"unregistered": key, "removed": removed})
}

/// Names of the currently registered handlers (sorted, no leading slash).
pub fn handlerNames() -> Vec<String> {
    let mut names: Vec<String> = handlerLock().keys().cloned().collect();
    names.sort();
    names
}

// ---- pause gate -------------------------------------------------------------
// /pause and /resume gate the router itself: while paused, everything except
// the control commands (/status /help /pause /resume) is refused with a
// truthful "paused" reply instead of silently passing through.

fn pausedLock() -> MutexGuard<'static, bool> {
    static PAUSED: OnceLock<Mutex<bool>> = OnceLock::new();
    PAUSED.get_or_init(|| Mutex::new(false)).lock().unwrap_or_else(|p| p.into_inner())
}

fn paused() -> bool { *pausedLock() }

fn setPaused(v: bool) { *pausedLock() = v; }

// ---- refusals ---------------------------------------------------------------
// Go tracked refused chats in a Router map (bounded); the port keeps the same
// shape in a global map bounded by maxRefusedChats.

fn refusalsLock() -> MutexGuard<'static, BTreeMap<String, String>> {
    static REFUSED: OnceLock<Mutex<BTreeMap<String, String>>> = OnceLock::new();
    REFUSED.get_or_init(|| Mutex::new(BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

impl Router {
    pub fn Route(_ctx: &crate::Ctx, _kind: String, _acc: serde_json::Value, _text: String) -> serde_json::Value {
        // Route an inbound chat command: parse, dispatch through the handler
        // registry (registered handlers, then built-ins), keep the parsed
        // command fields for existing callers.
        let parsed = parseCommand(serde_json::json!(_text.clone()), _text.clone(), false);
        let (cmd, args) = splitCommand(&_text);
        let dispatch = dispatchCommand(_ctx, _kind.clone(), _acc.clone(), &cmd, &args, parsed.clone());
        let mut env = serde_json::json!({"kind": _kind, "account": _acc, "command": parsed, "ctx": ctxAddr(_ctx)});
        if let (Some(e), Some(d)) = (env.as_object_mut(), dispatch.as_object()) {
            for (k, v) in d { e.insert(k.clone(), v.clone()); }
        }
        env
    }
    pub fn RouteCallback(_ctx: &crate::Ctx, _kind: String, _acc: serde_json::Value, _cb: serde_json::Value) -> serde_json::Value {
        let mut env = serde_json::json!({"kind": _kind, "account": _acc, "callback": _cb, "ctx": ctxAddr(_ctx)});
        let cbID = jstr(&_cb, "id");
        let data = jstr(&_cb, "data");
        let dispatch = if cbID.is_empty() {
            serde_json::json!({"dispatched": false, "handled": false, "result": err_obj("callback: missing callback id")})
        } else if data.is_empty() {
            serde_json::json!({"dispatched": false, "handled": false, "result": err_obj("callback: missing callback data")})
        } else if data.starts_with(char::from(47)) {
            let (cmd, args) = splitCommand(&data);
            dispatchCommand(_ctx, _kind.clone(), _acc.clone(), &cmd, &args, parseCommand(serde_json::json!(data.clone()), String::new(), true))
        } else {
            // Button payloads carry "name:arg" (e.g. "approve:42"); route them
            // through the same dispatch table.
            let mut it = data.splitn(2, char::from(58));
            let name = it.next().unwrap_or("").trim().to_lowercase();
            let arg = it.next().unwrap_or("").trim().to_string();
            dispatchCommand(_ctx, _kind.clone(), _acc.clone(), &name, &arg, serde_json::json!({"command": name, "args": arg, "forOther": true}))
        };
        if let (Some(e), Some(d)) = (env.as_object_mut(), dispatch.as_object()) {
            for (k, v) in d { e.insert(k.clone(), v.clone()); }
        }
        env
    }
    pub fn refuse(_key: serde_json::Value, _reason: String) -> serde_json::Value {
        // Track the refusal (bounded), then echo the shape callers expect.
        let key = jstr(&_key, "chat");
        let key = if key.is_empty() { _key.to_string().trim_matches('"').to_string() } else { key };
        {
            let mut g = refusalsLock();
            g.insert(key, _reason.clone());
            while g.len() as i64 > maxRefusedChats {
                let first = g.keys().next().cloned().unwrap_or_default();
                g.remove(&first);
            }
        }
        serde_json::json!({"refused": _key, "reason": _reason})
    }
    pub fn KeepRefusals(_prev: Option<serde_json::Value>) -> serde_json::Value {
        // Keep the current refusal list across polls (Go refilled the Router
        // map here); fall back to the caller-supplied list when empty.
        let cur: Vec<serde_json::Value> = refusalsLock().iter().map(|(k, r)| serde_json::json!({"refused": k, "reason": r})).collect();
        if !cur.is_empty() { return serde_json::json!(cur); }
        _prev.unwrap_or(serde_json::json!([]))
    }
    pub fn help() -> serde_json::Value {
        serde_json::json!("/status /tasks /approve <id> /deny <id> /pause /resume /stop /goal <text> /help")
    }
}

// ---- command parsing --------------------------------------------------------

    pub fn parseCommand(_text: serde_json::Value, _args: String, _forOther: bool) -> serde_json::Value {
        let t = match &_text {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let t = t.trim().to_string();
        if !t.starts_with(char::from(47)) {
            return serde_json::json!({"command": "", "args": _args, "forOther": _forOther});
        }
        let mut parts = t.splitn(2, char::from(32));
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let rest = parts.next().unwrap_or("").trim().to_string();
        serde_json::json!({"command": cmd, "args": if rest.is_empty() { _args } else { rest }, "forOther": _forOther})
    }

    pub fn contains(_list: Vec<String>, _v: String) -> serde_json::Value {
        serde_json::json!(_list.iter().any(|x| x == &_v))
    }

/// Split an inbound message into a dispatchable command name (no slash,
/// lowercased) and its argument tail. Returns ("", text) for plain text.
fn splitCommand(_text: &str) -> (String, String) {
    let t = _text.trim();
    if !t.starts_with(char::from(47)) { return (String::new(), t.to_string()); }
    let mut parts = t.splitn(2, char::from(32));
    let cmd = parts.next().unwrap_or("").trim_start_matches(char::from(47)).to_lowercase();
    let rest = parts.next().unwrap_or("").trim().to_string();
    (cmd, rest)
}

// ---- dispatch ---------------------------------------------------------------

fn dispatchCommand(_ctx: &crate::Ctx, _kind: String, _acc: serde_json::Value, _cmd: &str, _args: &str, _parsed: serde_json::Value) -> serde_json::Value {
    let cmd = _cmd.trim().trim_start_matches(char::from(47)).to_lowercase();
    if cmd.is_empty() {
        return serde_json::json!({"dispatched": false, "handled": false, "result": err_obj("not a command: plain text is not routed; send /help for the command list")});
    }
    // Pause gate: control commands still pass while paused.
    if paused() && !matches!(cmd.as_str(), "status" | "help" | "pause" | "resume") {
        return serde_json::json!({
            "dispatched": true, "handled": true, "action": cmd,
            "result": {"paused": true, "text": "Roma chat is paused; use /resume to continue."},
        });
    }
    // 1) Registered handlers win. Clone the Arc out and drop the lock before
    //    running so handlers can re-enter the registry without deadlocking.
    let registered = {
        let g = handlerLock();
        g.get(cmd.as_str()).cloned()
    };
    if let Some(h) = registered {
        let payload = serde_json::json!({"kind": _kind, "account": _acc, "command": cmd, "args": _args, "parsed": _parsed});
        let out = h(_ctx, payload);
        return serde_json::json!({"dispatched": true, "handled": true, "action": cmd, "handler": "registered", "result": out});
    }
    // 2) Built-ins.
    match cmd.as_str() {
        "help" => serde_json::json!({
            "dispatched": true, "handled": true, "action": "help",
            "result": {"text": format!("{}{}", Router::help().as_str().unwrap_or(""), if handlerNames().is_empty() { String::new() } else { format!(" | registered: {}", handlerNames().join(" ")) })},
        }),
        "status" => serde_json::json!({"dispatched": true, "handled": true, "action": "status", "result": statusSnapshot()}),
        "tasks" => serde_json::json!({"dispatched": true, "handled": true, "action": "tasks", "result": tasksResult()}),
        "pause" => { setPaused(true); serde_json::json!({"dispatched": true, "handled": true, "action": "pause", "result": {"paused": true, "text": "Paused. Only /status /help /pause /resume are processed until /resume."}}) }
        "resume" => { setPaused(false); serde_json::json!({"dispatched": true, "handled": true, "action": "resume", "result": {"paused": false, "text": "Resumed."}}) }
        "approve" | "deny" => {
            if _args.is_empty() {
                serde_json::json!({"dispatched": true, "handled": true, "action": cmd, "result": err_obj(format!("/{cmd} requires <id>: usage /{cmd} <id>"))})
            } else {
                serde_json::json!({"dispatched": true, "handled": true, "action": cmd, "available": false,
                    "result": err_obj(format!("not available: /{cmd} needs the approval store, which is not linked into the chatbridge crate (request id {_args}); register a '{cmd}' handler via router::registerHandler"))})
            }
        }
        "stop" | "goal" => serde_json::json!({"dispatched": true, "handled": true, "action": cmd, "available": false,
            "result": err_obj(format!("not available: /{cmd} needs the engine task store, which is not linked into the chatbridge crate; register a '{cmd}' handler via router::registerHandler"))}),
        _ => serde_json::json!({"dispatched": true, "handled": false, "action": cmd,
            "result": err_obj(format!("unknown command /{cmd}; {}", Router::help().as_str().unwrap_or("")))}),
    }
}

/// Real in-crate runtime snapshot for /status: bridge kinds, the pending
/// queue, the record ring, cooldowns, sandbox policy and the pause gate.
fn statusSnapshot() -> serde_json::Value {
    let mut byKind: BTreeMap<String, i64> = BTreeMap::new();
    let total = { let g = recLock(); let n = g.len() as i64; for r in g.iter() { let k = jstr(r, "kind"); if k.is_empty() { continue; } *byKind.entry(k).or_insert(0) += 1; } n };
    let queueDepth = { queueLock().len() as i64 };
    let cooldowns = { cooldownLock().len() as i64 };
    let policy = { sandboxPolicy().is_some() };
    let kinds: Vec<String> = crate::bridge::Kinds().iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
    let pausedNow = paused();
    serde_json::json!({
        "text": format!("bridges: {} | queue: {} | records: {} | cooldowns: {} | paused: {}", kinds.join(","), queueDepth, total, cooldowns, pausedNow),
        "bridges": kinds,
        "queue_depth": queueDepth,
        "records": {"total": total, "by_kind": byKind},
        "cooldowns": cooldowns,
        "sandbox_policy": policy,
        "paused": pausedNow,
    })
}

/// /tasks: the only task state reachable from this crate is the pending queue
/// (small_shared::queueLock). The engine task store is not linked, so the
/// result says so instead of faking a task list.
fn tasksResult() -> serde_json::Value {
    let queued: Vec<serde_json::Value> = { queueLock().iter().cloned().collect() };
    if queued.is_empty() {
        serde_json::json!({"tasks": [], "note": "not available: the engine task store is not linked into the chatbridge crate; the pending queue is empty. Register a 'tasks' handler via router::registerHandler for the engine list."})
    } else {
        serde_json::json!({"tasks": queued, "note": "pending queue only; the engine task store is not linked into the chatbridge crate (register a 'tasks' handler for the full list)."})
    }
}

// const MaxUpdateAge = 2 * time.Minute // non-literal, see Go source
pub const maxRefusedChats: i64 = 1024;
// var b strings.Builder - package-level var, see Go source

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn route_dispatches_help_unknown_and_plaintext() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ctx = crate::Ctx::new();
        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/help".to_string());
        assert_eq!(jstr(&env, "kind"), "telegram");
        assert!(env.get("command").is_some(), "parsed command field kept");
        assert_eq!(env.get("dispatched").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(env.get("handled").and_then(|v| v.as_bool()), Some(true));
        let res = env.get("result").cloned().unwrap_or_default();
        assert!(jstr(&res, "text").contains("/status"), "help lists commands: {res}");

        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/bogus".to_string());
        assert_eq!(env.get("handled").and_then(|v| v.as_bool()), Some(false));
        let err = env.pointer("/result/error").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        assert!(err.contains("unknown command"), "unknown command reported: {err}");

        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "just talking".to_string());
        assert_eq!(env.get("dispatched").and_then(|v| v.as_bool()), Some(false));
        setPaused(false);
    }

    #[test]
    fn route_registered_handler_wins() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ctx = crate::Ctx::new();
        let reg = registerHandler("ping", Arc::new(|_ctx: &crate::Ctx, payload: serde_json::Value| {
            serde_json::json!({"pong": true, "args": payload.get("args").cloned().unwrap_or_default()})
        }));
        assert_eq!(reg.get("registered").and_then(|v| v.as_str()), Some("ping"));
        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/ping hi".to_string());
        assert_eq!(jstr(&env, "handler"), "registered");
        let res = env.get("result").cloned().unwrap_or_default();
        assert_eq!(res.get("pong").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(jstr(&res, "args"), "hi");
        unregisterHandler("ping");
        assert!(!handlerNames().contains(&"ping".to_string()));
    }

    #[test]
    fn route_pause_gate_and_not_available() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ctx = crate::Ctx::new();
        setPaused(true);
        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/tasks".to_string());
        let res = env.get("result").cloned().unwrap_or_default();
        assert_eq!(res.get("paused").and_then(|v| v.as_bool()), Some(true), "non-control command blocked while paused");
        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/status".to_string());
        let res = env.get("result").cloned().unwrap_or_default();
        assert!(res.get("bridges").is_some(), "control command passes while paused");
        setPaused(false);

        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/approve 42".to_string());
        let res = env.get("result").cloned().unwrap_or_default();
        assert!(jstr(&res, "error").contains("not available: /approve"), "truthful when approval store absent: {res}");

        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/deny".to_string());
        let res = env.get("result").cloned().unwrap_or_default();
        assert!(jstr(&res, "error").contains("requires <id>"));

        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/pause".to_string());
        assert_eq!(env.pointer("/result/paused").and_then(|v| v.as_bool()), Some(true));
        let env = Router::Route(&ctx, "telegram".to_string(), serde_json::json!({}), "/resume".to_string());
        assert_eq!(env.pointer("/result/paused").and_then(|v| v.as_bool()), Some(false));
    }

    #[test]
    fn route_callback_routes_button_payloads() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ctx = crate::Ctx::new();
        let env = Router::RouteCallback(&ctx, "telegram".to_string(), serde_json::json!({}), serde_json::json!({}));
        let err = env.pointer("/result/error").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        assert!(err.contains("missing callback id"), "missing id flagged: {err}");

        let env = Router::RouteCallback(&ctx, "telegram".to_string(), serde_json::json!({}), serde_json::json!({"id": "cb1", "data": "deny:77"}));
        let res = env.get("result").cloned().unwrap_or_default();
        assert!(jstr(&res, "error").contains("not available: /deny"), "callback payload routed to command: {res}");

        let env = Router::RouteCallback(&ctx, "telegram".to_string(), serde_json::json!({}), serde_json::json!({"id": "cb2", "data": "/resume"}));
        assert_eq!(env.pointer("/result/paused").and_then(|v| v.as_bool()), Some(false));
        setPaused(false);
    }
}
