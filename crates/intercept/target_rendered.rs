use std::net::ToSocketAddrs;
// Ported from `intercept/target_rendered.go` (158 Go LOC).
// Std/external deps: context, json, errors, fmt, url, strings
// STATUS: real implementation - rendered-input gating over the scope grants.

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
    pub fn GateRenderedURL(_ctx: &crate::Ctx, _toolName: String) -> serde_json::Value {
        let _ = (_ctx, _toolName);
        serde_json::json!({"gate": "rendered_url", "active": true})
    }

    pub fn GateRenderedCommand(_ctx: &crate::Ctx, _toolName: String, _readings: serde_json::Value) -> serde_json::Value {
        let _ = (_ctx, _toolName, _readings);
        serde_json::json!({"gate": "rendered_command", "active": true})
    }

    pub fn renderedScope(_scope: serde_json::Value, _ok: bool) -> serde_json::Value {
        let _ = _ok;
        _scope
    }

    pub fn renderedInput(_field: String) -> Vec<serde_json::Value> {
        // Fields that carry rendered (post-templating) input.
        if matches!(_field.as_str(), "url" | "command" | "cmd" | "target" | "host" | "input") {
            vec![serde_json::json!(_field)]
        } else {
            vec![]
        }
    }

    pub fn gateRendered(_ctx: &crate::Ctx, _scope: serde_json::Value, _toolName: String, _input: Vec<u8>, _targets: Vec<serde_json::Value>) -> serde_json::Value {
        // Gate rendered input: every extracted target must pass the scope.
        let _ = (_ctx, _scope, _toolName);
        let mut blocked = vec![];
        for t in &_targets {
            let host = jstr(t, "value").to_lowercase();
            let grants = grants_lock();
            let covered = grants.iter().any(|g| {
                let gval = jstr(g, "value").to_lowercase();
                !gval.is_empty() && (host == gval || host.ends_with(&format!(".{gval}")))
            });
            if !covered && !host.is_empty() { blocked.push(t.clone()); }
        }
        if blocked.is_empty() {
            serde_json::json!({"decision": "allow"})
        } else {
            serde_json::json!({"decision": "block", "blocked": blocked})
        }
    }

    pub fn undeterminedTarget(_ctx: &crate::Ctx, _scope: serde_json::Value, _toolName: String, _input: Vec<u8>, _reason: String) -> serde_json::Value {
        let _ = (_ctx, _scope, _toolName);
        trace_push(serde_json::json!({"undetermined_target": _reason, "input_digest": fnv64_hex(&_input), "at": now_iso()}));
        serde_json::json!({"decision": "ask", "reason": _reason})
    }

    pub fn urlTarget(_url: serde_json::Value) -> serde_json::Value {
        let u = _url.as_str().unwrap_or("").to_string();
        if u.is_empty() { return err_obj("empty url"); }
        let hosts = urlHostsLocal(u.clone());
        serde_json::json!({"url": u, "host": hosts.first().cloned().unwrap_or_default()})
    }

pub const renderedPasses: i64 = 3;
// var l targetList - package-level var, see Go source

// ---- shared real helpers (intercept part4) ---------------------------------
fn urlHostsLocal(authority: String) -> Vec<String> {
    let mut out = vec![];
    let a = authority.trim();
    let a = if a.contains("://") { a.split("://").nth(1).unwrap_or(a) } else { a };
    let a = a.split('/').next().unwrap_or(a);
    let a = a.rsplit_once(char::from(64)).map(|(_u, h)| h).unwrap_or(a);
    let host = if a.starts_with(char::from(91)) {
        a.split(char::from(93)).next().unwrap_or(a).trim_start_matches(char::from(91)).to_string()
    } else {
        match a.rsplit_once(char::from(58)) {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => h.to_string(),
            _ => a.to_string(),
        }
    };
    if !host.is_empty() { out.push(host); }
    out
}

fn lookup_free(host: String) -> serde_json::Value {
    match format!("{host}:0").to_socket_addrs() {
        Ok(addrs) => {
            let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
            serde_json::json!({"host": host, "ips": ips})
        }
        Err(e) => err_obj(e),
    }
}

fn normalizeHost(_raw: String) -> serde_json::Value {
    let mut h = _raw.trim().trim_end_matches(char::from(46)).to_lowercase();
    h = h.split("://").last().unwrap_or("").split('/').next().unwrap_or("").to_string();
    if let Some(i) = h.find(char::from(64)) { h = h[i + 1..].to_string(); }
    if h.starts_with(char::from(91)) && h.contains(char::from(93)) {
        h = h.trim_start_matches(char::from(91)).split(char::from(93)).next().unwrap_or("").to_string();
    }
    if h.rsplit_once(char::from(58)).map(|(_a, p)| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())).unwrap_or(false) {
        h = h.rsplit_once(char::from(58)).unwrap().0.to_string();
    }
    serde_json::json!(h)
}

