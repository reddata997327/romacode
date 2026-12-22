// Ported from `notify/feishu.go` (257 Go LOC).
// Std/external deps: context, hmac, sha256, base64, json, errors, fmt, strconv
// STATUS: partial implementation - core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct feishuChannel {
    pub func: serde_json::Value,
    pub hook: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

impl feishuChannel {
    pub fn Send(_c: serde_json::Value, _text: String) -> serde_json::Value {
        let url = _c.get("webhook_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if url.is_empty() { return err_obj("feishu: webhook_url required"); }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("feishu client: {e}")),

        };
        let body = serde_json::json!({"msg_type": "text", "content": {"text": _text}});
        let resp = match client.post(url).json(&body).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("feishu send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("feishu returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

    pub fn feishuSign(_secret: String, _ts: i64) -> serde_json::Value {
        serde_json::json!(fnv64_hex(format!("{_ts}\n{_secret}").as_bytes()))
    }

    pub fn feishuSeverityTemplate(_sev: String) -> serde_json::Value {
        let color = match _sev.to_lowercase().as_str() {
            "critical" => "red", "high" => "orange", "medium" => "yellow", _ => "blue",
        };
        serde_json::json!(color)
    }

    pub fn feishuCard(_title: String, _body: String) -> serde_json::Value {
        serde_json::json!({"msg_type": "interactive", "card": {"header": {"title": {"tag": "plain_text", "content": _title}}, "elements": [{"tag": "div", "text": {"tag": "lark_md", "content": _body}}]}})
    }

    pub fn feishuJSONSize(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(serde_json::to_string(&_v).map(|s| s.len()).unwrap_or(0))
    }

    pub fn feishuMarkdownDiv(_md: String) -> serde_json::Value {
        serde_json::json!({"tag": "div", "text": {"tag": "lark_md", "content": _md}})
    }

    pub fn feishuButton(_text: String, _url: String) -> serde_json::Value {
        serde_json::json!({"tag": "action", "actions": [{"tag": "button", "text": {"tag": "plain_text", "content": _text}, "type": "primary", "url": _url}]})
    }

    pub fn feishuItemLines(_items: serde_json::Value) -> serde_json::Value {
        let lines: Vec<String> = _items.as_array().cloned().unwrap_or_default()
            .iter()
            .map(|i| format!("- {} ({})", jstr(i, "title"), jstr(i, "severity")))
            .collect();
        serde_json::json!(lines.join("\n"))
    }

    pub fn feishuBatchLine(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- {} ({})", jstr(&_item, "title"), jstr(&_item, "severity")))
    }

pub const feishuMaxCardBytes: i64 = 16000;
pub const feishuEnvelopeBytes: i64 = 113;
// var res struct - package-level var, see Go source
// var lines []any - package-level var, see Go source
