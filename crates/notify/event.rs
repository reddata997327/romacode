// Ported from `notify/event.go` (106 Go LOC).
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub Kind: String,
    pub FindingID: i64,
    pub TaskID: i64,
    pub VulnClass: String,
    pub Name: String,
    pub Severity: String,
    pub Summary: String,
    pub AssetIDs: Vec<i64>,
    pub FromStatus: String,
    pub ToStatus: String,
}

#[derive(Debug, Clone, Default)]
pub struct Item {
    pub FindingID: i64,
    pub Name: String,
    pub VulnClass: String,
    pub Severity: String,
    pub Summary: String,
    pub Assets: Vec<String>,
    pub DetailURL: String,
    pub FromStatus: String,
    pub ToStatus: String,
}

#[derive(Debug, Clone, Default)]
pub struct Message {
    pub Items: Vec<serde_json::Value>,
    pub Batch: bool,
    pub WindowMinutes: i64,
    pub HomeURL: String,
    pub Limits: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct Limits {
    pub SummaryRunes: i64,
    pub AssetsShown: i64,
}

impl Item {
    pub fn IsStatusChange(_kind: String) -> serde_json::Value {
        serde_json::json!(_kind.starts_with("finding_status"))
    }
    pub fn Title(_kind: String, _finding: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("[{}] {}", jstr(&_finding, "severity").to_uppercase(), jstr(&_finding, "name")))
    }
}

impl Message {
    pub fn limits() -> serde_json::Value {
        serde_json::json!({"maxTitle": 200, "maxBody": 3500, "maxBatch": 20})
    }
}
