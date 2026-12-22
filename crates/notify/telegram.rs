// Ported from `notify/telegram.go` (217 Go LOC).
// Std/external deps: context, json, errors, fmt, url, strings
// STATUS: partial implementation - core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct telegramChannel {
    pub func: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

impl telegramChannel {
    pub fn Send(_c: serde_json::Value, _text: String) -> serde_json::Value {
        let token = _c.get("token").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let chat = _c.get("chat_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if token.is_empty() || chat.is_empty() { return err_obj("telegram: token + chat_id required"); }
        let url = telegram_endpoint(token.clone(), "sendMessage".to_string()).as_str().unwrap_or("").to_string();
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("telegram client: {e}")),

        };
        let body = serde_json::json!({"chat_id": chat, "text": _text, "parse_mode": "HTML"});
        let resp = match client.post(url).json(&body).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("telegram send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("telegram returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

    pub fn telegramEndpoint(_token: String, _method: String) -> serde_json::Value {
        serde_json::json!(format!("https://api.telegram.org/bot{}/{}", _token, _method))
    }

    pub fn telegramHTML(_title: String, _body: String) -> serde_json::Value {
        serde_json::json!(format!("<b>{}</b>\n{}", telegram_escape(_title), _body))
    }

    pub fn telegramBatchLine(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- <b>{}</b> ({})", telegram_escape(jstr(&_item, "title")), jstr(&_item, "severity")))
    }

    pub fn telegramBatchLineRaw(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- {}", telegram_escape(jstr(&_item, "title"))))
    }

    pub fn telegramBatchTitle(_n: i64) -> serde_json::Value {
        serde_json::json!(format!("<b>{_n} new findings</b>"))
    }

    pub fn telegramEscape(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(38), "&amp;").replace(char::from(60), "&lt;").replace(char::from(62), "&gt;"))
    }

    pub fn telegramEscapeAttr(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(34), "&quot;"))
    }

pub const telegramTextLimit: i64 = 4096;
pub const telegramReservedRunes: i64 = 160;
// var res struct - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
