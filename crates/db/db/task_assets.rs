// Ported from `db/task_assets.go` (425 Go LOC).
// Std/external deps: sql, errors, fmt, net, strings, utf8
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskAssetMutation {
    pub Requested: i64,
    pub Attached: i64,
    pub Existing: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskAssetScopeMutation {
    pub Requested: i64,
    pub AssetsLinked: i64,
    pub AssetsExisting: i64,
    pub ScopesAdded: i64,
    pub ScopesExisting: i64,
}

#[derive(Debug, Clone, Default)]
pub struct IntentAsset {
    pub IntentID: i64,
    pub AssetID: i64,
    pub Type: String,
    pub Label: String,
    pub Source: String,
    pub SourceSummary: String,
    pub SourceNodeID: Option<Box<i64>>,
    pub SourceTaskID: i64,
    pub Inherited: bool,
}

// methods on `AssetStore` (defined in another file of this package): SetTaskAssetSource(), RegisterTaskAssetScopes(), AttachAssetsToTask(), DetachAssetFromTask(), hydrateTaskAssetSources(), IntentAssets()

    pub fn normalizeTaskAssetIDs(_ids: serde_json::Value) -> serde_json::Value {
        let mut out: Vec<i64> = _ids.as_array()
            .map(|a| a.iter().filter_map(|v| v.as_i64()).filter(|i| *i > 0).collect())
            .unwrap_or_default();
        out.sort();
        out.dedup();
        serde_json::json!(out)
    }

    pub fn normalizeTaskAssetSource(_source: serde_json::Value) -> serde_json::Value {
        let s = _source.as_str().unwrap_or("").trim().to_lowercase();
        let norm = if s.is_empty() { "manual".to_string() } else { s };
        serde_json::json!(norm)
    }

pub const MaxTaskAssetMutationCount: i64 = 100;
pub const MaxTaskAssetSummaryRunes: i64 = 500;
pub const defaultTaskAssetSource: &str = "system";
pub const manualTaskScopeSummary: &str = "manually added on the test assets page";
// var result sql.Result - package-level var, see Go source
// var taskExists bool - package-level var, see Go source
// var assetID int64 - package-level var, see Go source
// var alreadyLinked bool - package-level var, see Go source
// var alreadyLinked bool - package-level var, see Go source
// var mutation TaskAssetMutation - package-level var, see Go source
// var taskExists bool - package-level var, see Go source
// var detachedID int64 - package-level var, see Go source
// var assetID int64 - package-level var, see Go source
// var sourceNodeID sql.NullInt64 - package-level var, see Go source
// var asset IntentAsset - package-level var, see Go source
// var sourceNodeID sql.NullInt64 - package-level var, see Go source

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

