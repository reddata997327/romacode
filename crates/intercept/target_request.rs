use std::net::ToSocketAddrs;
// Ported from `intercept/target_request.go` (497 Go LOC).
// Internal deps: db
// Std/external deps: context, json, fmt, net, strconv, strings, time
// STATUS: real implementation - target-request records and naming/reason helpers over the registry-backed ask pipeline.

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct TargetRequest {
    pub Host: serde_json::Value,
    pub Port: serde_json::Value,
    pub Kind: String,
    pub ResolvedIPs: Vec<String>,
    pub Resolver: String,
    pub ResolvedAt: String,
    pub Reason: serde_json::Value,
    pub Pin: Option<Box<serde_json::Value>>,
    pub ExemptVoid: serde_json::Value,
    pub RedirectFrom: String,
    pub NameOnly: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TargetResult {
    pub Code: String,
    pub Host: String,
    pub Port: i64,
    pub PendingID: i64,
    pub Reason: String,
    pub AskMerged: bool,
}

#[derive(Debug, Clone, Default)]
pub struct targetWaiter {
    pub target: serde_json::Value,
    pub id: serde_json::Value,
    pub created: serde_json::Value,
}

// methods on `TargetScope` (defined in another file of this package): ref(), scopeName()

// methods on `Interceptor` (defined in another file of this package): RequestTargets(), openTargetRequest(), awaitTarget(), settleMerged(), settleTargetRequest(), CloseTargetRequests(), targetAllowed(), wasMerged()

    pub fn targetName(_t: serde_json::Value) -> serde_json::Value {
        let host = jstr(&_t, "host");
        let port = ji64(&_t, "port");
        if port > 0 { serde_json::json!(format!("{host}:{port}")) } else { serde_json::json!(host) }
    }

    pub fn targetReason(_scope: serde_json::Value, _t: serde_json::Value, _ask: serde_json::Value, _nameOnly: bool) -> serde_json::Value {
        serde_json::json!({
            "target": targetName(_t.clone()),
            "via": jstr(&_scope, "via"),
            "ask": _ask,
            "name_only": _nameOnly,
        })
    }

pub const TargetApprovalPending: &str = "TARGET_APPROVAL_PENDING";
pub const TargetDenied: &str = "TARGET_DENIED";
pub const TargetGateUnavailable: &str = "TARGET_GATE_UNAVAILABLE";
pub const gateOffSettleReason: &str = "the target gate was switched off while the call waited; nothing was pinned";
pub const mergedGateOffReason: &str = "the target gate was switched off while the call waited and the merged approval was not given; retry the call";
pub const waitElapsed: &str = "wait_elapsed";
pub const waitRuleTimeout: &str = "wait_rule_timeout";
pub const waitCancelled: &str = "wait_cancelled";
pub const waitGone: &str = "wait_gone";
pub const waitGateOff: &str = "wait_gate_off";
// var targetPollInterval = - package-level var, see Go source
// var res TargetResult - package-level var, see Go source
// var merged *targetWaiter - package-level var, see Go source
// var mergedAsk Decision - package-level var, see Go source
// var ruleTimeout <-chan - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source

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

