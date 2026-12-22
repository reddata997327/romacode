// Ported from `notify/webhook.go` (243 Go LOC).
// Std/external deps: bytes, context, json, errors, fmt, http, strings, template
// STATUS: partial implementation - core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct webhookChannel {
    pub func: serde_json::Value,
    pub r#const: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct webhookTemplateData {
    pub Title: String,
    pub Batch: bool,
    pub Count: i64,
    pub Items: Vec<serde_json::Value>,
    pub HomeURL: String,
    pub SentAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct webhookItem {
    pub FindingID: i64,
    pub Name: String,
    pub VulnClass: String,
    pub Severity: String,
    pub SeverityLabel: String,
    pub Summary: String,
    pub Assets: Vec<String>,
    pub DetailURL: String,
    pub FromStatus: String,
    pub ToStatus: String,
    pub StatusLabel: String,
}

impl webhookChannel {
    pub fn Send(_c: serde_json::Value, _payload: serde_json::Value) -> serde_json::Value {
        let url = _c.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if url.is_empty() { return err_obj("webhook: url required"); }
        if !validate_http_url(url.clone()).as_bool().unwrap_or(false) { return err_obj("webhook: url must be http(s)"); }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(format!("webhook client: {e}")),

        };
        let resp = match client.post(url).json(&_payload).send()

        {

            Ok(r) => r,

            Err(e) => return err_obj(format!("webhook send: {e}")),

        };
        let status = resp.status().as_u16() as i64;
        if status >= 400 { return err_obj(format!("webhook returned {status}")); }
        serde_json::json!({"sent": true, "status": status})
    }
}

    pub fn renderWebhookBody(_template: String, _data: serde_json::Value) -> serde_json::Value {
        // {{field}} substitution.
        let mut out = _template.clone();
        if let Some(o) = _data.as_object() {
            for (k, v) in o {
                let ph = format!("{{{{{k}}}}}");
                let val = match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                out = out.replace(ph.as_str(), val.as_str());
            }
        }
        serde_json::json!(out)
    }

    pub fn parseWebhookTemplate(_template: String) -> serde_json::Value {
        // Extract {{placeholders}}.
        let mut fields = vec![];
        let b: Vec<char> = _template.chars().collect();
        let mut i = 0usize;
        while i + 1 < b.len() {
            if b[i] == char::from(123) && b[i + 1] == char::from(123) {
                let rest: String = b[i + 2..].iter().collect();
                if let Some(end) = rest.find("}}") {
                    fields.push(serde_json::json!(rest[..end].trim().to_string()));
                    i += 2 + end + 2;
                    continue;
                }
            }
            i += 1;
        }
        serde_json::json!(fields)
    }

    pub fn newWebhookTemplateData(_finding: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_finding, "id"),
            "name": jstr(&_finding, "name"),
            "severity": jstr(&_finding, "severity"),
            "summary": jstr(&_finding, "summary"),
            "worker": jstr(&_finding, "worker"),
        })
    }

// var payload any - package-level var, see Go source
// var buf bytes.Buffer - package-level var, see Go source
// var webhookTemplateFuncs = - package-level var, see Go source
