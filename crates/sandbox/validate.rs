// Ported from `sandbox/validate.go` (277 Go LOC).
// Std/external deps: fmt, netip, path, regexp, strings
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, dockerDo_free};
    pub fn isValidTaskID(_id: String) -> serde_json::Value {
        serde_json::json!(!_id.is_empty() && _id.len() <= 64 && _id.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45) || c == char::from(95)))
    }

    pub fn isValidEnvName(_k: String) -> serde_json::Value {
        serde_json::json!(!_k.is_empty() && _k.chars().next().map(|c| c.is_ascii_uppercase() || c == char::from(95)).unwrap_or(false) && _k.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == char::from(95)))
    }

    pub fn toUpperFast(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().map(|c| c.to_ascii_uppercase()).collect::<String>())
    }

    pub fn ValidateTaskID(_id: String) -> serde_json::Value {
        if isValidTaskID(_id.clone()).as_bool().unwrap_or(false) { ok_obj() } else { err_obj(format!("invalid task id {_id:?}")) }
    }

    pub fn IsForbiddenEnvName(_name: String) -> serde_json::Value {
        const FORBIDDEN: &[&str] = &["ROMA_TOKEN", "ROMA_ADMIN", "PATH", "LD_PRELOAD", "DYLD_INSERT_LIBRARIES"];
        let n = toUpperFast(_name).as_str().unwrap_or("").to_string();
        serde_json::json!(FORBIDDEN.contains(&n.as_str()))
    }

    pub fn isReservedEnvName(_name: String) -> serde_json::Value {
        const RESERVED: &[&str] = &["HOSTNAME", "HOME", "USER", "SHELL", "TERM", "TMPDIR"];
        let n = toUpperFast(_name).as_str().unwrap_or("").to_string();
        serde_json::json!(RESERVED.contains(&n.as_str()))
    }

    pub fn ValidateEnv(_env: serde_json::Value) -> serde_json::Value {
        // env map: name -> value; reject forbidden/reserved/invalid names.
        let mut rejected = vec![];
        if let Some(o) = _env.as_object() {
            for (k, _v) in o {
                if IsForbiddenEnvName(k.clone()).as_bool().unwrap_or(false)
                    || isReservedEnvName(k.clone()).as_bool().unwrap_or(false)
                    || !isValidEnvName(k.clone()).as_bool().unwrap_or(false) {
                    rejected.push(serde_json::json!(k.clone()));
                }
            }
        }
        if rejected.is_empty() { ok_obj() } else { err_obj(format!("rejected env names: {}", rejected.iter().map(|x| x.as_str().unwrap_or("")).collect::<Vec<_>>().join(", "))) }
    }

    pub fn FilterPanelEnv(_kvs: Vec<String>) -> serde_json::Value {
        let mut out = vec![];
        for kv in _kvs {
            if let Some((k, v)) = kv.split_once(char::from(61)) {
                if isValidEnvName(k.to_string()).as_bool().unwrap_or(false)
                    && !IsForbiddenEnvName(k.to_string()).as_bool().unwrap_or(false)
                    && !isReservedEnvName(k.to_string()).as_bool().unwrap_or(false) {
                    out.push(serde_json::json!(format!("{k}={v}")));
                }
            }
        }
        serde_json::json!(out)
    }

    pub fn ValidateExecRequest(_req: serde_json::Value) -> serde_json::Value {
        let req = _req;
        let task = jstr(&req, "task_id");
        if !isValidTaskID(task).as_bool().unwrap_or(false) { return err_obj("invalid task_id"); }
        let argv = jarr(&req, "argv");
        if argv.is_empty() { return err_obj("argv required"); }
        if let Some(env) = req.get("env") {
            let r = ValidateEnv(env.clone());
            if r.get("error").is_some() { return r; }
        }
        ok_obj()
    }

    pub fn filterScope(_entries: Vec<String>, _dropped: Vec<String>) -> serde_json::Value {
        // Keep valid domains/CIDRs, drop junk.
        let mut kept = vec![];
        let mut dropped = _dropped;
        for e in _entries {
            let canon = canonScopeDomain(serde_json::json!(e.clone())).as_str().unwrap_or("").to_string();
            if !canon.is_empty() { kept.push(canon); }
            else { dropped.push(e.clone()); }
        }
        serde_json::json!(kept)
    }

    pub fn joinedLen(_entries: Vec<String>) -> serde_json::Value {
        serde_json::json!(_entries.join(",").len() as i64)
    }

    pub fn canonScopeDomain(_v: serde_json::Value) -> serde_json::Value {
        let s = _v.as_str().unwrap_or("").trim().trim_end_matches(char::from(46)).to_lowercase();
        let ok = !s.is_empty() && s.contains(char::from(46))
            && s.split(char::from(46)).all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45)));
        serde_json::json!(if ok { s } else { String::new() })
    }

    pub fn canonScopeCIDR(_v: serde_json::Value) -> serde_json::Value {
        let s = _v.as_str().unwrap_or("").trim().to_string();
        let (net, bits) = match s.split_once(char::from(47)) { Some((n, b)) => (n, b), None => return serde_json::json!(String::new()) };
        let bitsn: u8 = match bits.parse() { Ok(b) => b, Err(_) => return serde_json::json!(String::new()) };
        if net.parse::<std::net::Ipv4Addr>().is_ok() && bitsn <= 32 { return serde_json::json!(s); }
        if net.parse::<std::net::Ipv6Addr>().is_ok() && bitsn <= 128 { return serde_json::json!(s); }
        serde_json::json!(String::new())
    }

pub const MaxScopeEntries: i64 = 8192;
// const MaxScopeBytes = 120 << 10 // non-literal, see Go source
