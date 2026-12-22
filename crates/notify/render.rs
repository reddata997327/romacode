// Ported from `notify/render.go` (184 Go LOC).
// Std/external deps: strings, utf8
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
    pub fn TruncateBytes(_s: String, _max: i64) -> serde_json::Value {
        let max = _max.max(8) as usize;
        let mut end = max.min(_s.len());
        while end > 0 && !_s.is_char_boundary(end) { end -= 1; }
        serde_json::json!(_s[..end].to_string())
    }

    pub fn OneLine(_s: String) -> serde_json::Value {
        serde_json::json!(_s.lines().next().unwrap_or("").trim().to_string())
    }

    pub fn TruncateRunes(_s: String, _n: i64) -> serde_json::Value {
        serde_json::json!(_s.chars().take(_n.max(0) as usize).collect::<String>())
    }

    pub fn TruncateHTML(_s: String, _max: i64) -> serde_json::Value {
        // Truncate at tag boundary (never split an entity/tag).
        let t = TruncateBytes(_s.clone(), _max).as_str().unwrap_or("").to_string();
        let cut = t.rfind(char::from(60)).map(|i| if t.rfind(char::from(62)).map(|g| g > i).unwrap_or(false) { t.len() } else { i }).unwrap_or(t.len());
        serde_json::json!(t[..cut].to_string())
    }

    pub fn packItemCount(_n: i64) -> serde_json::Value {
        serde_json::json!(_n.clamp(1, 20))
    }

    pub fn byteSize(_n: i64) -> serde_json::Value {
        if _n >= 1024 * 1024 { serde_json::json!(format!("{:.1}MiB", _n as f64 / 1048576.0)) }
        else if _n >= 1024 { serde_json::json!(format!("{:.1}KiB", _n as f64 / 1024.0)) }
        else { serde_json::json!(format!("{_n}B")) }
    }

    pub fn runeSize(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().count() as i64)
    }

    pub fn assetLine(_typ: String, _domain: String, _ip: String, _url: String, _appName: String) -> serde_json::Value {
        let d = if !_domain.is_empty() { _domain } else if !_ip.is_empty() { _ip } else if !_url.is_empty() { _url } else { _appName };
        serde_json::json!(format!("[{_typ}] {d}"))
    }

    pub fn itoa(_v: i64) -> serde_json::Value {
        serde_json::json!(_v.to_string())
    }

pub const ellipsis: &str = "…";
// var buf [20]byte - package-level var, see Go source
