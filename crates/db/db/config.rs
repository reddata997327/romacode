// Ported from `db/config.go` (1202 Go LOC).
// Std/external deps: context, sql, json, errors, fmt, strings, time
// STATUS: partial implementation - core bodies ported; 47 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct LLMProfile {
    pub ID: i64,
    pub Name: String,
    pub Format: String,
    pub BaseURL: String,
    pub Proxy: serde_json::Value,
    pub Model: String,
    pub APIKey: serde_json::Value,
    pub CustomHeaders: serde_json::Value,
    pub ClearCustomHeaders: bool,
    pub APIKeyHint: String,
    pub RatePerSecond: f64,
    pub RatePerMinute: f64,
    pub ContextWindowK: i64,
    pub ThinkingType: String,
    pub ReasoningEffort: String,
    pub IsDefault: bool,
    pub Priority: i64,
    pub PoolExclude: bool,
    pub Streaming: bool,
    pub MaxTokens: i64,
    pub MaxTokensField: String,
    pub SessionHeaderKey: String,
    pub UserAgent: String,
    pub PriceInputPerM: f64,
    pub PriceOutputPerM: f64,
    pub PriceCacheReadPerM: f64,
    pub PriceCacheWritePerM: f64,
    pub Retry: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct RetryOverride {
    pub Connect: serde_json::Value,
    pub Empty: serde_json::Value,
    pub Stream: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct affectedTask {
    pub id: i64,
    pub position: i64,
    pub wasActive: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Agent {
    pub ID: i64,
    pub Key: String,
    pub Name: String,
    pub Description: String,
    pub Role: String,
    pub Builtin: bool,
    pub Enabled: bool,
    pub LLMProfileID: Option<Box<serde_json::Value>>,
    pub MaxTurns: serde_json::Value,
    pub RunSecs: serde_json::Value,
    pub WebSearch: serde_json::Value,
    pub InteractiveShell: serde_json::Value,
    pub WrapupPrompt: serde_json::Value,
    pub WrapupMaxTurns: serde_json::Value,
    pub TaskTimeoutWrapupPrompt: String,
    pub TaskTimeoutWrapupMaxTurns: i64,
    pub TriggerRunMode: String,
    pub TriggerMergeMode: String,
    pub TriggerMaxParallel: i64,
}

#[derive(Debug, Clone, Default)]
pub struct PromptVar {
    pub Name: String,
    pub Description: String,
    pub Example: String,
    pub Source: String,
}

#[derive(Debug, Clone, Default)]
pub struct PromptVersion {
    pub Version: i64,
    pub Template: String,
    pub Note: String,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct MCPServer {
    pub ID: i64,
    pub Name: String,
    pub Transport: String,
    pub Command: String,
    pub Args: serde_json::Value,
    pub Env: serde_json::Value,
    pub URL: String,
    pub Enabled: bool,
    pub Insecure: serde_json::Value,
    pub TimeoutSeconds: serde_json::Value,
    pub LastConnectAt: Option<Box<String>>,
    pub LastConnectOK: Option<Box<bool>>,
    pub LastConnectErr: Option<Box<String>>,
    pub Tools: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct MCPTool {
    pub Name: String,
    pub Description: String,
}

// methods on `DB` (defined in another file of this package): ListProfiles(), ActiveProfile(), ProfileByID(), PoolProfiles(), SaveProfile(), saveProfilePrices(), DeleteProfile(), DeleteProfileContext(), deleteProfile(), SetActiveProfile(), ListAgents(), GetAgentByKey(), AgentBindingCounts(), CreateAgent(), UpdateAgentMeta(), DeleteAgent(), SetAgentMaxTurns(), SetAgentLLMProfile(), SetAgentWebSearch(), SetAgentInteractiveShell(), SetAgentWrapupPrompt(), SetAgentWrapupMaxTurns(), SetAgentTaskTimeoutWrapup(), SetAgentRunSeconds(), SetAgentTriggerBehavior(), PromptVars(), CurrentPrompt(), SeedPromptIfEmpty(), ResetPromptToDefault(), SavePrompt(), ListPromptVersions(), ListMCP(), MCPToolNames(), MCPToolsDetailed(), SaveMCPTools(), UpdateMCPHealth(), SaveMCP(), DeleteMCP(), AgentSkillNames(), SkillAgents(), SetAgentSkillVisibility(), ToggleSkillVisibility(), DeleteSkillVisibility(), AgentVisible(), ResourceAgents(), SetAgentVisibilityKind(), ToggleVisibility()

    pub fn scanProfile(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "name": jstr(&_row, "name"), "format": jstr(&_row, "format"),
            "base_url": jstr(&_row, "base_url"), "proxy": jstr(&_row, "proxy"), "model": jstr(&_row, "model"),
            "api_key_hint": jstr(&_row, "api_key_hint"), "is_default": ji64(&_row, "is_default") != 0,
            "priority": ji64(&_row, "priority"), "streaming": ji64(&_row, "streaming") != 0,
            "context_window_k": ji64(&_row, "context_window_k"),
        })
    }

    pub fn lockProfileReferenceRows(_query: String) -> serde_json::Value {
        // Lock the llm_profiles rows referenced by a query (SQLite: run it).
        with_store2(|s| query_rows_json(s, _query.as_str(), &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn scanAgent(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "key": jstr(&_row, "key"), "name": jstr(&_row, "name"),
            "role": jstr(&_row, "role"), "enabled": ji64(&_row, "enabled") != 0,
            "llm_profile_id": ji64(&_row, "llm_profile_id"), "max_turns": ji64(&_row, "max_turns"),
            "run_seconds": ji64(&_row, "run_seconds"), "web_search": ji64(&_row, "web_search") != 0,
            "interactive_shell": ji64(&_row, "interactive_shell") != 0,
        })
    }

    pub fn lockLLMProfileForReference(_profileID: Option<i64>) -> serde_json::Value {
        match _profileID {
            Some(pid) if pid > 0 => with_store2(|s| query_one_json(s, "SELECT id FROM llm_profiles WHERE id = ?1", &[serde_json::json!(pid)]))
                .map(|v| v.unwrap_or(serde_json::Value::Null)).unwrap_or(serde_json::Value::Null),
            _ => serde_json::Value::Null,
        }
    }

// const profileRetryCols = `COALESCE(retry_connect_attempts,0),COALESCE(retry_connect_interval_ms,0),COALESCE(retry_empty_attempts,0),COALESCE(retr // non-literal, see Go source
// const profileCols = `id,name,format,COALESCE(base_url,''),COALESCE(proxy,''),model,COALESCE(api_key_hint,''),rate_per_second,rate_per_minute // non-literal, see Go source
// const profileColsKey = `id,name,format,COALESCE(base_url,''),COALESCE(proxy,''),model,COALESCE(api_key,''),rate_per_second,rate_per_minute,cont // non-literal, see Go source
pub const maxAttempts: i64 = 8;
// const maxDuration = 15 * time.Second // non-literal, see Go source
// const agentCols = `id,key,name,COALESCE(description,''),role,builtin,enabled,COALESCE(max_turns,0),COALESCE(run_seconds,600),COALESCE(web_ // non-literal, see Go source
// var out []*LLMProfile - package-level var, see Go source
// var p LLMProfile - package-level var, see Go source
// var p LLMProfile - package-level var, see Go source
// var p LLMProfile - package-level var, see Go source
// var out []*LLMProfile - package-level var, see Go source
// var p LLMProfile - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var isDefault bool - package-level var, see Go source
// var affected []affectedTask - package-level var, see Go source
// var task affectedTask - package-level var, see Go source
// var next int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var a Agent - package-level var, see Go source
// var prof sql.NullInt64 - package-level var, see Go source
// var out []*Agent - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var n int - package-level var, see Go source
// var k string - package-level var, see Go source
// var n int - package-level var, see Go source
// var agentID int64 - package-level var, see Go source
// var lockedID int64 - package-level var, see Go source
// var v PromptVar - package-level var, see Go source
// var tmpl sql.NullString - package-level var, see Go source
// var cur sql.NullInt64 - package-level var, see Go source
// var ver int - package-level var, see Go source
// var pid int64 - package-level var, see Go source
// var v PromptVersion - package-level var, see Go source
// var out []*MCPServer - package-level var, see Go source
// var m MCPServer - package-level var, see Go source
// var out []string - package-level var, see Go source
// var n string - package-level var, see Go source
// var out []MCPTool - package-level var, see Go source
// var t MCPTool - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []string - package-level var, see Go source
// var name string - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source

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


pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}
