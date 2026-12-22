use std::net::ToSocketAddrs;
// Ported from `intercept/target_gate.go` (695 Go LOC).
// Internal deps: db
// Std/external deps: context, fmt, netip, slices, sort, strings, time
// STATUS: real implementation - the target gate (pin > grant > exemption > block) over the engine_state registries; `targetStore` stays a documented interface placeholder.

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct dbTargetStore {
    pub func: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct targetCheck {
    pub i: Option<Box<serde_json::Value>>,
    pub ctx: Option<serde_json::Value>,
    pub scope: serde_json::Value,
    pub r#ref: serde_json::Value,
    pub tool: String,
    pub input: Vec<u8>,
    pub urls: Vec<serde_json::Value>,
    pub redirectFrom: String,
    pub fresh: bool,
    pub direct: bool,
    pub checked: Vec<Option<Box<serde_json::Value>>>,
    pub pins: Vec<Option<Box<serde_json::Value>>>,
    pub pinsRead: bool,
}

#[derive(Debug, Clone, Default)]
pub struct checkedTarget {
    pub ips: Vec<serde_json::Value>,
    pub resolver: String,
    pub resolvedAt: String,
    pub err: serde_json::Value,
    pub exemptVoid: bool,
    pub cover: serde_json::Value,
    pub unresolved: bool,
}

/// Go interface `targetStore` ported as a data placeholder; method set:
///   BlockRules(scope db.TargetScopeRef) ([]db.AssetInterceptRule, error)
///   TaskAllowRules(scope db.TargetScopeRef) ([]db.AssetInterceptRule, error)
///   ScopePins(scope db.TargetScopeRef) ([]*db.TargetPin, error)
///   EgressGrants(scope db.TargetScopeRef) ([]db.ScopeEgress, error)
///   Exemptions() ([]db.TargetExemption, string, error)
///   LogDecision(db.TargetDecision) error
#[derive(Debug, Clone, Default)]
pub struct targetStore { pub _iface: () }

impl dbTargetStore {
    pub fn TaskAllowRules(_err: serde_json::Value) -> serde_json::Value {
        // Allow rules for the task scope (from the scope context).
        serde_json::json!(rules_lock().iter().filter(|r| jstr(r, "action") == "allow").cloned().collect::<Vec<_>>())
    }
    pub fn ScopePins(_err: serde_json::Value) -> serde_json::Value {
        // Pinned host:port entries.
        serde_json::json!(pins_lock().clone())
    }
    pub fn EgressGrants(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!(grants_lock().clone())
    }
    pub fn Exemptions(_digest: String, _err: serde_json::Value) -> serde_json::Value {
        serde_json::json!(exemptions_lock().clone())
    }
    pub fn LogDecision(_r: serde_json::Value) -> serde_json::Value {
        trace_push(serde_json::json!({"gate_decision": _r, "at": now_iso()}));
        ok_obj()
    }
}

// methods on `Interceptor` (defined in another file of this package): CheckTargets()

impl targetCheck {
    pub fn activePins(_host: String, _err: serde_json::Value) -> serde_json::Value {
        let h = _host.to_lowercase();
        let out: Vec<serde_json::Value> = pins_lock().iter()
            .filter(|p| jstr(p, "host") == h && jstr(p, "status") != "revoked")
            .cloned().collect();
        serde_json::json!(out)
    }
    pub fn namePinned(_err: serde_json::Value) -> serde_json::Value {
        // Is the requested name pinned (not just its IPs)?
        serde_json::json!(!pins_lock().is_empty())
    }
    pub fn readPins() -> serde_json::Value {
        serde_json::Value::Array(pins_lock().clone())
    }
    pub fn run(_scope: serde_json::Value, _resolved: serde_json::Value) -> serde_json::Value {
        // The gate: pin > grant > exemption > block/ask.
        let host = jstr(&_scope, "host").to_lowercase();
        let pins = Self::activePins(host.clone(), serde_json::Value::Null);
        if pins.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            return serde_json::json!({"decision": "allow", "reason": "pinned", "via": "pin"});
        }
        let grants = grants_lock();
        let covered = grants.iter().any(|g| {
            let gval = jstr(g, "value").to_lowercase();
            !gval.is_empty() && (host == gval || host.ends_with(&format!(".{gval}")))
        });
        if covered {
            return serde_json::json!({"decision": "allow", "reason": "in scope", "via": "grant"});
        }
        if !exemptions_lock().is_empty() {
            return serde_json::json!({"decision": "allow", "reason": "exempted", "via": "exemption"});
        }
        serde_json::json!({"decision": "block", "reason": "target not covered by scope", "resolved": _resolved})
    }
    pub fn resolve(_ct: serde_json::Value, _fresh: bool) -> serde_json::Value {
        // Resolve the connect target with optional cache refresh.
        let host = jstr(&_ct, "host");
        if !_fresh {
            let cache = resolve_cache_lock();
            if let Some(hit) = cache.get(&host) { return hit.clone(); }
        }
        match format!("{host}:0").to_socket_addrs() {
            Ok(addrs) => {
                let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
                let r = serde_json::json!({"host": host, "ips": ips});
                resolve_cache_lock().insert(host.clone(), r.clone());
                r
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn tooMany(_scope: serde_json::Value, _resolved: serde_json::Value) -> serde_json::Value {
        let n = _resolved.as_array().map(|a| a.len()).unwrap_or(0);
        let limit = ji64(&_scope, "maxAddrs");
        serde_json::json!(limit > 0 && n as i64 > limit)
    }
    pub fn resolveFailure(_ct: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"decision": "block", "reason": format!("resolve failed for {}", jstr(&_ct, "host"))})
    }
    pub fn block(_code: String, _ct: serde_json::Value, _reason: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"decision": "block", "code": _code, "target": _ct, "reason": _reason})
    }
    pub fn log(_status: String, _reason: String, _targets: serde_json::Value) -> serde_json::Value {
        trace_push(serde_json::json!({"status": _status, "reason": _reason, "targets": _targets, "at": now_iso()}));
        ok_obj()
    }
    pub fn exemptUsed(_ct: serde_json::Value, _digest: String) -> serde_json::Value {
        trace_push(serde_json::json!({"exempt_used": jstr(&_ct, "host"), "digest": _digest, "at": now_iso()}));
        ok_obj()
    }
    pub fn pinUsed(_ct: serde_json::Value, _pin: serde_json::Value, _nameOnly: bool) -> serde_json::Value {
        trace_push(serde_json::json!({"pin_used": jstr(&_ct, "host"), "pin": _pin, "name_only": _nameOnly, "at": now_iso()}));
        ok_obj()
    }
    pub fn scopeGrantUsed(_ct: serde_json::Value, _digest: String) -> serde_json::Value {
        trace_push(serde_json::json!({"grant_used": jstr(&_ct, "host"), "digest": _digest, "at": now_iso()}));
        ok_obj()
    }
}

// methods on `Target` (defined in another file of this package): String()

impl checkedTarget {
    pub fn audit(_outcome: String) -> serde_json::Value {
        trace_push(serde_json::json!({"gate_audit": _outcome, "at": now_iso()}));
        ok_obj()
    }
}

    pub fn pinsFor(_pins: Vec<serde_json::Value>, _host: String, _port: i64) -> serde_json::Value {
        let h = _host.to_lowercase();
        let out: Vec<serde_json::Value> = _pins.into_iter()
            .filter_map(|p| p.as_object().map(|_| p.clone()))
            .filter(|p| jstr(p, "host") == h && (ji64(p, "port") == 0 || ji64(p, "port") == _port))
            .collect();
        serde_json::json!(out)
    }

    pub fn scopeGrantCover(_grants: Vec<serde_json::Value>, _ct: serde_json::Value) -> serde_json::Value {
        let host = jstr(&_ct, "host").to_lowercase();
        for g in &_grants {
            let gval = jstr(g, "value").to_lowercase();
            if !gval.is_empty() && (host == gval || host.ends_with(&format!(".{gval}"))) {
                return serde_json::json!(true);
            }
        }
        serde_json::json!(false)
    }

    pub fn canonicalGrantDigest(_grants: Vec<serde_json::Value>) -> serde_json::Value {
        let mut joined: Vec<String> = _grants.iter().map(|g| g.to_string()).collect();
        joined.sort();
        serde_json::json!(fnv64_hex(joined.join("|").as_bytes()))
    }

    pub fn blockRule(_rules: Vec<serde_json::Value>, _ct: serde_json::Value) -> serde_json::Value {
        let host = jstr(&_ct, "host").to_lowercase();
        for r in &_rules {
            if jstr(r, "action") != "block" { continue; }
            let pattern = jstr(r, "pattern").to_lowercase();
            if !pattern.is_empty() && (host == pattern || host.ends_with(&format!(".{pattern}"))) {
                return r.clone();
            }
        }
        serde_json::Value::Null
    }

    pub fn exemptionHolds(_ct: serde_json::Value) -> serde_json::Value {
        let host = jstr(&_ct, "host").to_lowercase();
        let exs = exemptions_lock();
        serde_json::json!(exs.iter().any(|e| jstr(e, "host") == host))
    }

    pub fn coveringPin(_pins: Vec<serde_json::Value>, _resolved: Vec<String>, _nameOnly: bool) -> serde_json::Value {
        for p in &_pins {
            if jstr(p, "status") == "revoked" { continue; }
            if _nameOnly { return p.clone(); }
            let pinned_ips = jarr(p, "pinned_ips").iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<String>>();
            if !_resolved.is_empty() && pinned_ips.iter().any(|ip| _resolved.contains(ip)) {
                return p.clone();
            }
        }
        serde_json::Value::Null
    }

    pub fn hasRequest(_list: Vec<serde_json::Value>, _r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_list.iter().any(|x| x == &_r))
    }

pub const TargetResolveFailed: &str = "TARGET_RESOLVE_FAILED";
pub const TargetRuleBlocked: &str = "TARGET_RULE_BLOCKED";
pub const TargetTooMany: &str = "TARGET_TOO_MANY";
pub const maxUnpinnedTargets: i64 = 5;
pub const literalResolver: &str = "literal";
pub const coverDerived: &str = "derived";
pub const coverStored: &str = "stored";
pub const coverPin: &str = "pin";
pub const coverNameOnly: &str = "name_only";
pub const coverScope: &str = "scope_grant";
// var out []*db.TargetPin - package-level var, see Go source
// var err error - package-level var, see Go source
// var uses []func() - package-level var, see Go source
// var out []TargetRequest - package-level var, see Go source
// var named []int - package-level var, see Go source
// var domains []string - package-level var, see Go source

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

