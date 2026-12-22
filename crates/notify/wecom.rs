// Ported from `notify/wecom.go` (81 Go LOC).
// Std/external deps: context, json, errors, fmt
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct weComChannel {
    pub func: serde_json::Value,
    pub hook: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

impl weComChannel {
    pub fn Send(_c: serde_json::Value, _text: String) -> serde_json::Value {
        let url = _c.get("webhook_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if url.is_empty() { return err_obj("wecom: webhook_url required"); }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("wecom client: {e}")),

        };
        let body = serde_json::json!({"msgtype": "text", "text": {"content": _text}});
        let resp = match client.post(url).json(&body).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("wecom send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("wecom returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

pub const weComMarkdownLimit: i64 = 4096;
// var res struct - package-level var, see Go source
