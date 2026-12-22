// Ported from `notify/html.go` (146 Go LOC).
// Std/external deps: fmt, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
    pub fn htmlSeverityColor(_sev: String) -> serde_json::Value {
        let c = match _sev.to_lowercase().as_str() {
            "critical" => "#d0342c", "high" => "#e07b00", "medium" => "#c9a300", "low" => "#3b82f6", _ => "#6b7280",
        };
        serde_json::json!(c)
    }

    pub fn htmlTitle(_t: String, _sev: String) -> serde_json::Value {
        serde_json::json!(format!("<h2 style=\"color:{}\">{}</h2>", html_severity_color(_sev), html_escape(_t)))
    }

    pub fn htmlBody(_b: String) -> serde_json::Value {
        serde_json::json!(format!("<div class=\"body\">{}</div>", html_escape(_b)))
    }

    pub fn htmlBatchIntro(_n: i64) -> serde_json::Value {
        serde_json::json!(format!("<p>{_n} new findings:</p>"))
    }

    pub fn htmlItem(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("<li><b>{}</b> <span style=\"color:{}\">{}</span></li>",
            html_escape(jstr(&_item, "title")), html_severity_color(jstr(&_item, "severity")), html_escape(jstr(&_item, "severity"))))
    }

    pub fn htmlEscape(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(38), "&amp;").replace(char::from(60), "&lt;").replace(char::from(62), "&gt;").replace(char::from(34), "&quot;"))
    }

    pub fn htmlEscapeAttr(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(34), "&quot;").replace(char::from(39), "&#39;"))
    }

// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var parts []string - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var extras []string - package-level var, see Go source
