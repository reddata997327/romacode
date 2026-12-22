// Ported from `db/company_scope.go` (286 Go LOC).
// Std/external deps: fmt, net, url, strings, unicode, idna, publicsuffix
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{jstr};
#[derive(Debug, Clone, Default)]
pub struct ParsedScope {
    pub Kind: serde_json::Value,
    pub Domain: serde_json::Value,
    pub Net: serde_json::Value,
    pub Value: serde_json::Value,
    pub Raw: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct ScopeInput {
    pub Kind: String,
    pub Value: String,
}

    pub fn NormalizeICP(_value: String) -> serde_json::Value {
        // Uppercase alphanumerics only (ICP filing numbers).
        let cleaned: String = _value.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        serde_json::json!(cleaned.to_uppercase())
    }

    pub fn normalizeKeyword(_value: String) -> serde_json::Value {
        serde_json::json!(_value.trim().to_lowercase())
    }

    pub fn looksLikeIPAddress(_value: String) -> serde_json::Value {
        serde_json::json!(_value.trim().parse::<std::net::Ipv4Addr>().is_ok() || _value.trim().parse::<std::net::Ipv6Addr>().is_ok())
    }

    pub fn ParseScopeInput(_input: serde_json::Value) -> serde_json::Value {
        // Accept a bare string, {"input": ...}, or an already-structured object.
        let raw = match &_input {
            serde_json::Value::String(s) => s.clone(),
            other => other.get("input").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_else(|| other.to_string()),
        };
        crate::db::company_scope::ParseScopeLine(raw)
    }

    pub fn ParseAutoScopeLine(_line: String) -> serde_json::Value {
        // Auto-discovery entries: "domain:example.com", "cidr:10.0.0.0/8", "icp:BE123".
        let line = _line.trim().to_string();
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim().to_string();
            match k.to_lowercase().as_str() {
                "domain" | "root" | "rootdomain" => return serde_json::json!({"kind": "domain", "domain": v.to_lowercase(), "raw": line}),
                "cidr" | "net" => { if looksLikeIPAddress(v.split('/').next().unwrap_or("").to_string()).as_bool().unwrap_or(false) { return serde_json::json!({"kind": "cidr", "net": v, "raw": line}); } },
                "ip" => { if looksLikeIPAddress(v.to_string()).as_bool().unwrap_or(false) { return serde_json::json!({"kind": "ip", "net": v, "raw": line}); } },
                "icp" => return serde_json::json!({"kind": "icp", "value": crate::db::company_scope::NormalizeICP(v.clone()), "raw": line}),
                "keyword" => return serde_json::json!({"kind": "keyword", "value": crate::db::company_scope::normalizeKeyword(v.clone()), "raw": line}),
                _ => {}
            }
        }
        crate::db::company_scope::ParseScopeLine(line)
    }

    pub fn scopeHostname(_h: String) -> serde_json::Value {
        // Strip scheme/port/path from a hostname-ish string.
        let s = _h.trim();
        let s = s.split("://").last().unwrap_or(s);
        let s = s.split('/').next().unwrap_or(s);
        let s = s.split('@').last().unwrap_or(s);
        let host = s.rsplit_once(':').map(|(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h } else { s }).unwrap_or(s);
        serde_json::json!(host.trim().trim_end_matches('.').to_lowercase())
    }

    pub fn ParseScopeLine(_line: String) -> serde_json::Value {
        // Bare scope line: a domain, an IP, a CIDR, or free text treated as a keyword.
        let line = _line.trim().to_string();
        if line.is_empty() { return serde_json::json!({"kind": "", "error": "empty scope line"}); }
        if let Some((k, v)) = line.split_once(':') {
            let mapped = crate::db::company_scope::ParseAutoScopeLine(line.clone());
            if !jstr(&mapped, "kind").is_empty() { return mapped; }
            let _ = (k, v);
        }
        let host = crate::db::company_scope::scopeHostname(line.clone()).as_str().unwrap_or("").to_string();
        if host.contains('/') {
            let (net, bits) = host.split_once('/').unwrap_or((host.as_str(), ""));
            if looksLikeIPAddress(net.to_string()).as_bool().unwrap_or(false) {
                let bits_n: u8 = bits.parse().unwrap_or(255);
                let ok_v4 = net.parse::<std::net::Ipv4Addr>().is_ok() && bits_n <= 32;
                let ok_v6 = net.parse::<std::net::Ipv6Addr>().is_ok() && bits_n <= 128;
                if ok_v4 || ok_v6 { return serde_json::json!({"kind": "cidr", "net": host, "raw": line}); }
            }
        }
        if looksLikeIPAddress(host.to_string()).as_bool().unwrap_or(false) {
            return serde_json::json!({"kind": "ip", "net": host, "raw": line});
        }
        if host.contains('.') && !host.contains(' ') {
            let labels: Vec<&str> = host.split('.').collect();
            if labels.iter().all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')) {
                return serde_json::json!({"kind": "domain", "domain": host, "raw": line});
            }
        }
        // fallback: treat as an ICP/keyword search term
        if line.chars().all(|c| c.is_ascii_alphanumeric()) && line.len() >= 4 && line.chars().any(|c| c.is_ascii_digit()) {
            return serde_json::json!({"kind": "icp", "value": crate::db::company_scope::NormalizeICP(line.clone()), "raw": line});
        }
        serde_json::json!({"kind": "keyword", "value": crate::db::company_scope::normalizeKeyword(line.clone()), "raw": line})
    }

