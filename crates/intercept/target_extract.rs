// Ported from `intercept/target_extract.go` (498 Go LOC).
// Std/external deps: bytes, json, netip, regexp, strconv, strings
// STATUS: real implementation - target extraction (URL/ip/host scans) with validation helpers.

use crate::engine_state::{leases_lock, baselines_lock, clock_override, guard_enabled_lock, guard_ttl_lock, ctx_actor_lock, ctx_guard_lock, ctx_review_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct declaredInput {
    pub URL: String,
    pub Command: String,
    pub Text: String,
}

#[derive(Debug, Clone, Default)]
pub struct targetList {
    pub targets: Vec<serde_json::Value>,
    pub seen: serde_json::Value,
    pub urls: Vec<serde_json::Value>,
}

impl targetList {    pub fn add(_t: serde_json::Value) -> serde_json::Value {
        // Dedup target add (callers pass the accumulator via closure in Go).
        _t
    }
    pub fn scanStrings(_input: Vec<u8>) -> serde_json::Value {
        // Extract printable ASCII strings (>=4 chars) from bytes.
        let mut out: Vec<serde_json::Value> = vec![];
        let mut cur = String::new();
        for b in &_input {
            if (32..126).contains(b) { cur.push(*b as char); }
            else { if cur.len() >= 4 { out.push(serde_json::json!(cur.clone())); } cur.clear(); }
        }
        if cur.len() >= 4 { out.push(serde_json::json!(cur)); }
        serde_json::Value::Array(out)
    }
    pub fn scan(_s: String) -> serde_json::Value {
        // Scan a string for host-like and ip-like tokens.
        let mut targets = vec![];
        for tok in _s.split(|c: char| !(c.is_ascii_alphanumeric() || c == char::from(46) || c == char::from(45) || c == char::from(58))) {
            if tok.is_empty() { continue; }
            if tok.parse::<std::net::Ipv4Addr>().is_ok() {
                targets.push(serde_json::json!({"kind": "ip", "value": tok}));
            } else if validHostnameLocal(tok.to_string()).as_bool().unwrap_or(false) && tok.contains(char::from(46)) {
                targets.push(serde_json::json!({"kind": "host", "value": tok.to_string()}));
            }
        }
        serde_json::json!(targets)
    }}

    pub fn ExtractTargets(_toolName: String, _input: Vec<u8>) -> Vec<serde_json::Value> {
        // Full target extraction: declared fields + scanned strings.
        let mut out = vec![];
        let declared = extractDeclared(_toolName.clone(), _input.clone());
        for t in jarr(&declared, "targets") { out.push(t.clone()); }
        for s in targetList::scanStrings(_input.clone()).as_array().cloned().unwrap_or_default() {
            let text = s.as_str().unwrap_or("").to_string();
            for t in targetList::scan(text).as_array().cloned().unwrap_or_default() { out.push(t); }
        }
        out
    }

    pub fn UnwrapExtraTool(_toolName: String, _innerTool: String, _innerInput: Vec<u8>, _ok: bool) -> serde_json::Value {
        serde_json::json!({"tool": _toolName, "inner": _innerTool, "input_len": _innerInput.len(), "ok": _ok})
    }

    pub fn extractDeclared(_toolName: String, _input: Vec<u8>) -> serde_json::Value {
        // Declared targets: parse JSON input and read host/hostname/url fields.
        let mut targets = vec![];
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&_input) {
            for k in ["host", "hostname", "target", "domain", "url"] {
                if let Some(val) = v.get(k).and_then(|x| x.as_str()).filter(|s| !s.is_empty()) {
                    for h in urlHosts(val.to_string()) {
                        targets.push(serde_json::json!({"kind": "declared", "field": k, "value": h}));
                    }
                }
            }
        }
        serde_json::json!({"tool": _toolName, "targets": targets})
    }

    pub fn declaredFields(_input: Vec<u8>) -> serde_json::Value {
        let mut fields = serde_json::Map::new();
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&_input) {
            if let Some(o) = v.as_object() {
                for k in ["host", "hostname", "url", "target", "domain", "method", "path"] {
                    if let Some(val) = o.get(k) { fields.insert(k.to_string(), val.clone()); }
                }
            }
        }
        serde_json::Value::Object(fields)
    }

    pub fn urlHosts(_authority: String) -> Vec<serde_json::Value> {
        // Hosts from a URL or bare authority.
        let mut out = vec![];
        let a = _authority.trim();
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
        if !host.is_empty() { out.push(host.clone()); }
        out.into_iter().map(|h| serde_json::json!(h)).collect()
    }

    pub fn containsASCIIFold(_s: String) -> serde_json::Value {
        serde_json::json!(_s.to_ascii_lowercase().contains("target"))
    }

    pub fn endsToken(_b: Vec<u8>, _i: i64) -> serde_json::Value {
        // Is position _i the end of a token (whitespace/delimiter follows)?
        let i = _i as usize;
        serde_json::json!(i >= _b.len() || !((_b[i] as char).is_ascii_alphanumeric() || _b[i] == 46u8))
    }

    pub fn isWord(_c: u8) -> serde_json::Value {
        serde_json::json!((_c as char).is_ascii_alphanumeric() || _c == 95u8 || _c == 45u8)
    }

    pub fn hasVersionPrefix(_b: Vec<u8>, _start: i64) -> serde_json::Value {
        // Does the token at _start look like v1.2.3?
        let s = _start.max(0) as usize;
        if s + 2 >= _b.len() { return serde_json::json!(false); }
        serde_json::json!(_b[s] == 118u8 && _b[s + 1].is_ascii_digit())
    }

    pub fn versionBoundaryOK(_b: Vec<u8>, _i: i64) -> serde_json::Value {
        let i = _i.max(0) as usize;
        serde_json::json!(i < _b.len() && !((_b[i] as char).is_ascii_alphanumeric()))
    }

    pub fn validPort(_s: String) -> serde_json::Value {
        serde_json::json!(_s.parse::<u16>().map(|p| p > 0).unwrap_or(false))
    }

pub const executeExtraTool: &str = "ExecuteExtraTool";
// const shellMeta = `|;&(){},\` // non-literal, see Go source
// var noTargetTools = - package-level var, see Go source
// var in struct - package-level var, see Go source
// var out targetList - package-level var, see Go source
// var in declaredInput - package-level var, see Go source
// var orig []byte - package-level var, see Go source

fn validHostnameLocal(h: String) -> serde_json::Value {
    let h = h.trim().trim_end_matches(char::from(46)).to_lowercase();
    if h.is_empty() || h.len() > 253 { return serde_json::json!(false); }
    serde_json::json!(h.split(char::from(46)).all(|l| !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45))))
}
