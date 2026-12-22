// Ported from `db/intercept.go` (408 Go LOC).
// Std/external deps: sql, json, fmt, strings, time
// STATUS: partial implementation - core bodies ported; 26 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct InterceptRule {
    pub ID: i64,
    pub Name: String,
    pub Enabled: bool,
    pub Priority: i64,
    pub MatchTarget: String,
    pub MatchType: String,
    pub Pattern: String,
    pub Action: String,
    pub Message: String,
    pub TimeoutEnabled: bool,
    pub TimeoutSeconds: i64,
    pub TimeoutAction: String,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptPending {
    pub ID: i64,
    pub RuleID: Option<Box<i64>>,
    pub ConversationID: Option<Box<i64>>,
    pub TaskID: Option<Box<String>>,
    pub AgentName: String,
    pub ToolName: String,
    pub ToolInput: serde_json::Value,
    pub Status: String,
    pub DecisionSource: String,
    pub DecidedBy: String,
    pub Reason: serde_json::Value,
    pub DecidedAt: Option<Box<String>>,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptApprovalRow {
    pub ConvTitle: String,
    pub ConvAgentKey: String,
    pub RuleName: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptApprovalFilter {
    pub Status: String,
    pub DecisionSource: String,
    pub DecidedBy: String,
}

// methods on `DB` (defined in another file of this package): ListInterceptRules(), CreateInterceptRule(), UpdateInterceptRule(), DeleteInterceptRule(), ToggleInterceptRule(), CreateInterceptPending(), DecideInterceptPending(), CreateDecidedIntercept(), ListPendingIntercepts(), GetInterceptPending(), ListAllIntercepts(), ListAllInterceptsPage(), ListTaskIntercepts(), ListTaskInterceptsPage(), listInterceptsPage()

    pub fn scanInterceptRule(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "name": jstr(&_row, "name"),
            "enabled": ji64(&_row, "enabled") != 0, "priority": ji64(&_row, "priority"),
            "match_target": jstr(&_row, "match_target"), "match_type": jstr(&_row, "match_type"),
            "pattern": jstr(&_row, "pattern"), "action": jstr(&_row, "action"),
            "message": jstr(&_row, "message"),
            "timeout_enabled": ji64(&_row, "timeout_enabled") != 0,
            "timeout_seconds": ji64(&_row, "timeout_seconds"),
            "timeout_action": jstr(&_row, "timeout_action"),
        })
    }

    pub fn scanInterceptPending(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "rule_id": ji64(&_row, "rule_id"),
            "conversation_id": ji64(&_row, "conversation_id"), "task_id": jstr(&_row, "task_id"),
            "agent_name": jstr(&_row, "agent_name"), "tool_name": jstr(&_row, "tool_name"),
            "tool_input": jstr(&_row, "tool_input"), "status": jstr(&_row, "status"),
            "reason": jstr(&_row, "reason"), "decided_at": jstr(&_row, "decided_at"),
            "created_at": jstr(&_row, "created_at"),
        })
    }

    pub fn scanInterceptApprovalRow(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "pending_id": ji64(&_row, "pending_id"),
            "decision": jstr(&_row, "decision"),
            "decided_by": jstr(&_row, "decided_by"),
            "note": jstr(&_row, "note"),
        })
    }

    pub fn isModelReason(_reason: String) -> serde_json::Value {
        // Model-authored reasons are free text; structural reasons use prefixes.
        serde_json::json!(!_reason.starts_with("rule:") && !_reason.starts_with("policy:") && !_reason.is_empty())
    }

    pub fn interceptSource(_ruleID: i64, _reason: String) -> serde_json::Value {
        if _ruleID > 0 {
            serde_json::json!(format!("rule:{_ruleID}"))
        } else {
            serde_json::json!(format!("reason:{}", _reason))
        }
    }

    pub fn firstAudit(_audits: Vec<serde_json::Value>) -> serde_json::Value {
        _audits.into_iter().next().unwrap_or(serde_json::Value::Null)
    }

// const interceptRuleCols = `id, name, enabled, priority, match_target, match_type, pattern, action, message, timeout_enabled, timeout_seconds, time // non-literal, see Go source
// const interceptPendingCols = `id, rule_id, conversation_id, task_id, agent_name, tool_name, tool_input, status, reason, decided_at, created_at, decis // non-literal, see Go source
pub const ModelReasonPrefix: &str = "[model]";
pub const legacyModelReasonPrefix: &str = "[模型]";
// const approvalDecisionSource = `COALESCE(NULLIF(ip.decision_source,''), CASE // non-literal, see Go source
// const approvalRowColumns = `ip.id, ip.rule_id, ip.conversation_id, ip.task_id, ip.agent_name, // non-literal, see Go source
// const approvalRowJoins = ` // non-literal, see Go source
// const approvalRowSelect = `SELECT ` + approvalRowColumns + approvalRowJoins // non-literal, see Go source
// const approvalRowSelectWithAudit = `SELECT ` + approvalRowColumns + `, ip.audit` + approvalRowJoins // non-literal, see Go source
// var r InterceptRule - package-level var, see Go source
// var out []InterceptRule - package-level var, see Go source
// var convIDPtr *int64 - package-level var, see Go source
// var taskIDPtr *string - package-level var, see Go source
// var ruleIDPtr *int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var convIDPtr *int64 - package-level var, see Go source
// var taskIDPtr *string - package-level var, see Go source
// var ruleIDPtr *int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []InterceptPending - package-level var, see Go source
// var p InterceptPending - package-level var, see Go source
// var p InterceptPending - package-level var, see Go source
// var out []InterceptApprovalRow - package-level var, see Go source
// var r InterceptApprovalRow - package-level var, see Go source
// var out []InterceptApprovalRow - package-level var, see Go source
// var r InterceptApprovalRow - package-level var, see Go source
// var total int - package-level var, see Go source
// var r InterceptApprovalRow - package-level var, see Go source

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

