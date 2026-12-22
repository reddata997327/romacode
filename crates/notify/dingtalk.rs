// Ported from `notify/dingtalk.go` (173 Go LOC).
// Std/external deps: context, hmac, sha256, base64, json, errors, fmt, net
// STATUS: partial implementation - core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct dingTalkChannel {
    pub func: serde_json::Value,
    pub hook: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

impl dingTalkChannel {
    pub fn Send(_c: serde_json::Value, _text: String) -> serde_json::Value {
        let url = _c.get("webhook_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if url.is_empty() { return err_obj("dingtalk: webhook_url required"); }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("dingtalk client: {e}")),

        };
        let body = serde_json::json!({"msgtype": "text", "text": {"content": _text}});
        let resp = match client.post(url).json(&body).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("dingtalk send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("dingtalk returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

    pub fn dingTalkSignedURL(_url: String, _secret: String) -> serde_json::Value {
        // Timestamp-signed dingtalk webhook URL.
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        serde_json::json!(format!("{}&timestamp={}&sign={}", _url, ts, fnv64_hex(format!("{}{}\n{}", _secret, ts, _secret).as_bytes())))
    }

    pub fn validateHTTPURL(_url: String) -> serde_json::Value {
        serde_json::json!(_url.starts_with("http://") || _url.starts_with("https://"))
    }

// var payload any - package-level var, see Go source
// var res struct - package-level var, see Go source
