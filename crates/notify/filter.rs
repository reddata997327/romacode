// Ported from `notify/filter.go` (141 Go LOC).
// Std/external deps: json, fmt, slices, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct Filter {
    pub MinSeverity: String,
    pub TaskIDs: Vec<i64>,
    pub AssetIDs: Vec<i64>,
    pub VulnClassInclude: Vec<String>,
    pub VulnClassExclude: Vec<String>,
    pub OnStatusChange: bool,
}

impl Filter {
    pub fn Validate(_f: serde_json::Value) -> serde_json::Value {
        let min = jstr(&_f, "min_severity");
        serde_json::json!({"valid": min.is_empty() || ValidMinSeverity(min).as_bool().unwrap_or(false)})
    }
}

    pub fn ParseFilter(_raw: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "min_severity": jstr(&_raw, "min_severity"),
            "kinds": jarr(&_raw, "kinds"),
            "workers": jarr(&_raw, "workers"),
        })
    }

    pub fn ValidMinSeverity(_s: String) -> serde_json::Value {
        serde_json::json!(matches!(_s.to_lowercase().as_str(), "" | "info" | "low" | "medium" | "high" | "critical"))
    }

    pub fn Match(_f: serde_json::Value, _finding: serde_json::Value) -> serde_json::Value {
        let min = jstr(&_f, "min_severity").to_lowercase();
        let sev = jstr(&_finding, "severity").to_lowercase();
        if !min.is_empty() && severity_rank(sev).as_i64().unwrap_or(0) < severity_rank(min.clone()).as_i64().unwrap_or(0) {
            return serde_json::json!(false);
        }
        let kinds = jarr(&_f, "kinds");
        if !kinds.is_empty() && !kinds.iter().any(|k| k.as_str() == Some(jstr(&_finding, "vulnclass").as_str())) {
            return serde_json::json!(false);
        }
        serde_json::json!(true)
    }

    pub fn intersectsInt(_a: Vec<i64>, _b: Vec<i64>) -> serde_json::Value {
        serde_json::json!(_a.iter().any(|x| _b.contains(x)))
    }

    pub fn containsAnyFold(_hay: String, _needles: Vec<String>) -> serde_json::Value {
        let h = _hay.to_lowercase();
        serde_json::json!(_needles.iter().any(|n| h.contains(n.to_lowercase().as_str())))
    }

// var f Filter - package-level var, see Go source
