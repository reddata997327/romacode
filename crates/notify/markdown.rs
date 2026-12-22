// Ported from `notify/markdown.go` (231 Go LOC).
// Std/external deps: fmt, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
    pub fn markdownEscape(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(42), "\\*").replace(char::from(95), "\\_").replace(char::from(91), "\\[").replace(char::from(96), "\\`"))
    }

    pub fn markdownText(_title: String, _body: String) -> serde_json::Value {
        serde_json::json!(format!("**{}**\n{}", markdown_escape(_title), _body))
    }

    pub fn markdownTitle(_t: String, _sev: String) -> serde_json::Value {
        let _ = _sev;
        serde_json::json!(format!("**{}**", markdown_escape(_t)))
    }

    pub fn markdownBody(_b: String) -> serde_json::Value {
        serde_json::json!(_b)
    }

    pub fn markdownBatchIntro(_n: i64) -> serde_json::Value {
        serde_json::json!(format!("**{_n} new findings**\n"))
    }

    pub fn writeItem(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- {} ({})", markdown_escape(jstr(&_item, "title")), jstr(&_item, "severity")))
    }

pub const DefaultMaxAssetsShown: i64 = 3;
pub const DefaultMaxSummaryRunes: i64 = 120;
pub const markdownReservedBytes: i64 = 320;
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var parts []string - package-level var, see Go source
// var extras []string - package-level var, see Go source
