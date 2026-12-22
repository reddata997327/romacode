// Ported from `db/chat_mentions.go` (113 Go LOC).
// Std/external deps: context, base64, json, errors, fmt, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct ChatMention {
    pub Kind: String,
    pub ID: i64,
    pub Label: String,
    pub Description: String,
}

#[derive(Debug, Clone, Default)]
pub struct ChatMentionPage {
    pub Items: Vec<serde_json::Value>,
    pub NextCursor: String,
}

#[derive(Debug, Clone, Default)]
pub struct chatMentionCursor {
    pub ID: i64,
    pub Kind: String,
    pub Exact: bool,
    pub Scope: String,
    pub Query: String,
}

// methods on `DB` (defined in another file of this package): SearchChatMentions(), SearchChatMentionsPage()

    pub fn ValidChatMentionKind(_kind: String) -> serde_json::Value {
        serde_json::json!(matches!(_kind.as_str(), "telegram" | "slack" | "dingtalk" | "feishu" | "wecom" | "webhook" | "email"))
    }

// var ErrInvalidChatMentionCursor = - package-level var, see Go source
// var after chatMentionCursor - package-level var, see Go source
// var item ChatMention - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

