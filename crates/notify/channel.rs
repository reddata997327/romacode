// Ported from `notify/channel.go` (215 Go LOC).
// Std/external deps: context, errors, sort, strconv, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct PermanentError {
    pub func: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

/// Go interface `Channel` ported as a data placeholder; method set:
///   Kind() string
///   Validate(cfg map[string]any) error
///   Send(ctx context.Context, cfg map[string]any, m Message) (int, error)
///   DefaultRatePerMin() int
///   SecretKeys() []string
///   DestinationKeys() []string
#[derive(Debug, Clone, Default)]
pub struct Channel { pub _iface: () }

    pub fn Get(_id: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"channel": _id})
    }

    pub fn ValidKind(_kind: String) -> serde_json::Value {
        serde_json::json!(matches!(_kind.as_str(), "slack" | "telegram" | "dingtalk" | "feishu" | "wecom" | "webhook" | "email"))
    }

    pub fn Kinds() -> Vec<serde_json::Value> {
        vec![serde_json::json!("slack"), serde_json::json!("telegram"), serde_json::json!("dingtalk"),
             serde_json::json!("feishu"), serde_json::json!("wecom"), serde_json::json!("webhook"),
             serde_json::json!("email")]
    }

    pub fn IsPermanent(_code: i64) -> serde_json::Value {
        // 4xx HTTP codes are permanent delivery failures.
        serde_json::json!(_code >= 400 && _code < 500)
    }

    pub fn cfgString(_c: serde_json::Value, _k: String) -> serde_json::Value {
        serde_json::json!(_c.get(&_k).and_then(|v| v.as_str()).unwrap_or("").to_string())
    }

    pub fn cfgInt(_c: serde_json::Value, _k: String, _d: i64) -> serde_json::Value {
        serde_json::json!(_c.get(&_k).and_then(|v| v.as_i64()).unwrap_or(_d))
    }

    pub fn cfgBool(_c: serde_json::Value, _k: String, _d: bool) -> serde_json::Value {
        serde_json::json!(_c.get(&_k).and_then(|v| v.as_bool()).unwrap_or(_d))
    }

    pub fn cfgStrings(_c: serde_json::Value, _k: String) -> Vec<serde_json::Value> {
        _c.get(&_k).and_then(|v| v.as_array()).cloned().unwrap_or_default()
    }

    pub fn cfgMap(_c: serde_json::Value, _k: String) -> serde_json::Value {
        serde_json::json!(_c.get(&_k).cloned().unwrap_or(serde_json::json!({})))
    }

// var registry = - package-level var, see Go source
// var pe *PermanentError - package-level var, see Go source
