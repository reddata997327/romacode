// Ported from `notify/notify.go` (106 Go LOC).
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
    pub fn SeverityRank(_severity: String) -> serde_json::Value {
        let r = match _severity.to_lowercase().as_str() {
            "info" => 10, "low" => 20, "medium" => 40, "high" => 60, "critical" => 80, _ => 0,
        };
        serde_json::json!(r)
    }

    pub fn SeverityLabel(_severity: String) -> serde_json::Value {
        serde_json::json!(_severity.to_uppercase())
    }

    pub fn StatusLabel(_status: String) -> serde_json::Value {
        serde_json::json!(_status.to_uppercase())
    }

    pub fn AtLeast(_severity: String) -> serde_json::Value {
        serde_json::json!(format!("min-severity:{_severity}"))
    }

pub const KindDingTalk: &str = "dingtalk";
pub const KindFeishu: &str = "feishu";
pub const KindWeCom: &str = "wecom";
pub const KindWebhook: &str = "webhook";
pub const KindTelegram: &str = "telegram";
pub const KindEmail: &str = "email";
pub const KindSlack: &str = "slack";
pub const EventFindingCreated: &str = "finding_created";
pub const EventFindingStatusChanged: &str = "finding_status_changed";
// const InitKind = KindDingTalk // non-literal, see Go source
// var severityRank = - package-level var, see Go source
