// Ported from `db/asset_intercept_match.go` (478 Go LOC).
// Std/external deps: fmt, net, netip, url, strings, unicode, idna
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct AssetGateDecision {
    pub Allowed: bool,
    pub Reason: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct AssetInterceptHit {
    pub Asset: Option<Box<serde_json::Value>>,
    pub Reason: serde_json::Value,
}

// methods on `AssetInterceptRule` (defined in another file of this package): Reason()

// methods on `Asset` (defined in another file of this package): interceptCandidates(), InterceptLabel()

impl AssetInterceptHit {
    pub fn Describe() -> serde_json::Value {
        serde_json::json!("asset intercept: exact/fuzzy domain, ip and url matchers with domain-suffix patterns")
    }
}

// methods on `AssetStore` (defined in another file of this package): ListAssetInterceptRules(), CheckAssetsIntercept()

    pub fn CanonicalInterceptDomain(_s: String) -> serde_json::Value {
        let d = _s.trim().trim_end_matches('.').to_lowercase();
        let d = d.split("://").last().unwrap_or(&d).split('/').next().unwrap_or(&d).to_string();
        serde_json::json!(d)
    }

    pub fn canonicalInterceptDomain(_s: String) -> serde_json::Value {
        CanonicalInterceptDomain(_s.clone())
    }

    pub fn ValidInterceptDomain(_s: serde_json::Value) -> serde_json::Value {
        let d = _s.as_str().unwrap_or("");
        if d.is_empty() { return serde_json::json!(false); }
        let host = CanonicalInterceptDomain(d.to_string()).as_str().unwrap_or("").to_string();
        let ok = !host.is_empty() && host.split('.').all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        serde_json::json!(ok)
    }

    pub fn ValidFuzzyDomainPattern(_s: serde_json::Value) -> serde_json::Value {
        let p = _s.as_str().unwrap_or("");
        serde_json::json!(p.starts_with('*') || (p.contains('*') && p.ends_with(".*")))
    }

    pub fn DomainSuffixPattern(_s: String) -> serde_json::Value {
        serde_json::json!(format!("*.{}", _s.trim().trim_start_matches("*.").to_lowercase()))
    }

    pub fn ValidDomainSuffixPattern(_s: serde_json::Value) -> serde_json::Value {
        let p = _s.as_str().unwrap_or("");
        serde_json::json!(p.starts_with("*.") && p.len() > 2)
    }

    pub fn domainSuffixDomain(_s: String) -> serde_json::Value {
        serde_json::json!(_s.trim().trim_start_matches("*.").to_lowercase())
    }

    pub fn CanonicalInterceptIP(_s: serde_json::Value) -> serde_json::Value {
        let s = _s.as_str().unwrap_or("").trim().to_string();
        if let Ok(v4) = s.parse::<std::net::Ipv4Addr>() { return serde_json::json!(v4.to_string()); }
        if let Ok(v6) = s.parse::<std::net::Ipv6Addr>() { return serde_json::json!(v6.to_string()); }
        serde_json::json!("")
    }

    pub fn AssetInterceptKindLabel(_kind: String) -> serde_json::Value {
        let label = match _kind.as_str() {
            "exact_domain" => "exact domain",
            "exact_ip" => "exact ip",
            "exact_url" => "exact url",
            "domain_suffix" => "domain suffix",
            "fuzzy_domain" => "fuzzy domain",
            "fuzzy_ip" => "fuzzy ip",
            "fuzzy_url" => "fuzzy url",
            other => other,
        };
        serde_json::json!(label)
    }

    pub fn matchOne(_r: serde_json::Value, _domains: serde_json::Value, _ips: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        let kind = jstr(&_r, "kind");
        let pattern = jstr(&_r, "pattern");
        let domains = _domains.as_array().cloned().unwrap_or_default();
        let ips = _ips.as_array().cloned().unwrap_or_default();
        let dom_strs: Vec<String> = domains.iter().filter_map(|d| d.as_str().map(|s| s.to_string())).collect();
        let ip_strs: Vec<String> = ips.iter().filter_map(|d| d.as_str().map(|s| s.to_string())).collect();
        let hit = match kind.as_str() {
            "exact_domain" => dom_strs.iter().any(|d| d.eq_ignore_ascii_case(&pattern)),
            "domain_suffix" => {
                let base = pattern.trim_start_matches("*.");
                dom_strs.iter().any(|d| d.eq_ignore_ascii_case(base) || d.to_lowercase().ends_with(&format!(".{}", base.to_lowercase())))
            }
            "fuzzy_domain" => {
                let base = pattern.trim_start_matches("*.").trim_end_matches(".*");
                dom_strs.iter().any(|d| d.to_lowercase().contains(&base.to_lowercase()))
            }
            "exact_ip" => ip_strs.iter().any(|i| i == &pattern),
            "fuzzy_ip" => {
                // prefix match on the textual ip (e.g. 10.1.*)
                let base = pattern.trim_end_matches('*').trim_end_matches('.');
                ip_strs.iter().any(|i| i.starts_with(base))
            }
            "exact_url" => dom_strs.iter().any(|d| d == &pattern),
            "fuzzy_url" => dom_strs.iter().any(|d| d.contains(pattern.as_str())),
            _ => false,
        };
        serde_json::json!(hit)
    }

    pub fn MatchAssetInterceptRules(_rules: Vec<serde_json::Value>, _domains: serde_json::Value, _ips: serde_json::Value, _string: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        for r in &_rules {
            if matchOne(r.clone(), serde_json::json!(_domains), serde_json::json!(_ips), serde_json::Value::Null).as_bool().unwrap_or(false) {
                return r.clone();
            }
        }
        serde_json::Value::Null
    }

    pub fn hasEnabledRule(_rules: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!(_rules.iter().any(|r| r.get("enabled").and_then(|v| v.as_i64()).unwrap_or(0) != 0 || r.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false)))
    }

    pub fn EvaluateAssetGate(_blockRules: Vec<serde_json::Value>, _domains: Vec<String>, _ips: Vec<String>) -> serde_json::Value {
        // Highest-priority enabled rule decides: block wins over allow.
        let mut decision = serde_json::json!({"action": "allow", "rule": null});
        for r in &_blockRules {
            let enabled = match r.get("enabled") { Some(serde_json::Value::Bool(b)) => *b, Some(v) => v.as_i64().unwrap_or(0) != 0, None => false };
            if !enabled { continue; }
            if matchOne(r.clone(), serde_json::json!(_domains), serde_json::json!(_ips), serde_json::Value::Null).as_bool().unwrap_or(false) {
                let action = jstr(r, "action");
                if action == "block" {
                    decision = serde_json::json!({"action": "block", "rule": r});
                    break;
                } else if action == "allow" {
                    decision = serde_json::json!({"action": "allow", "rule": r});
                }
            }
        }
        decision
    }

// var target string - package-level var, see Go source
// var allowRules []AssetInterceptRule - package-level var, see Go source
// var hits []AssetInterceptHit - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

