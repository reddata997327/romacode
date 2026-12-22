// Ported from `notify/slack.go` (226 Go LOC).
// Std/external deps: context, errors, fmt, url, regexp, strings, unicode, utf8
// STATUS: partial implementation - core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct slackChannel {
    pub var: serde_json::Value,
}

impl slackChannel {
    pub fn Send(_c: serde_json::Value, _text: String) -> serde_json::Value {
        // POST to Slack webhook (real HTTP).
        let url = _c.get("webhook_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if url.is_empty() { return err_obj("slack: webhook_url required"); }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("slack client: {e}")),

        };
        let body = serde_json::json!({"text": _text});
        let resp = match client.post(url).json(&body).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("slack send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("slack returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

    pub fn slackText(_title: String, _body: String, _color: String) -> serde_json::Value {
        serde_json::json!(format!("{}\n{}", markdown_title(_title, _color), _body))
    }

    pub fn slackFit(_text: String, _max: i64) -> serde_json::Value {
        let max = _max.max(64) as usize;
        serde_json::json!(if _text.len() > max { format!("{}…", _text.chars().take(max - 1).collect::<String>()) } else { _text })
    }

    pub fn slackBatchLine(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- {} ({})", jstr(&_item, "title"), jstr(&_item, "severity")))
    }

    pub fn slackBatchLineRaw(_item: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("- {}", jstr(&_item, "title")))
    }

    pub fn slackBatchTitle(_n: i64) -> serde_json::Value {
        serde_json::json!(format!("{_n} new findings"))
    }

    pub fn slackEscape(_s: String) -> serde_json::Value {
        serde_json::json!(_s.replace(char::from(38), "&amp;").replace(char::from(60), "&lt;").replace(char::from(62), "&gt;"))
    }

    pub fn slackLink(_text: String, _url: String) -> serde_json::Value {
        serde_json::json!(format!("<{}|{}>", _url, _text))
    }

pub const slackTextLimit: i64 = 3900;
pub const slackReservedRunes: i64 = 160;
// var slackInsecureHosts = - package-level var, see Go source
// var slackWebhookPath = - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
