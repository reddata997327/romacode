// Ported from `db/asset_intercept.go` (80 Go LOC).
// Std/external deps: time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct AssetInterceptRule {
    pub ID: i64,
    pub Enabled: bool,
    pub Kind: serde_json::Value,
    pub Pattern: String,
    pub Note: String,
    pub Builtin: bool,
    pub Action: String,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

// methods on `DB` (defined in another file of this package): ListAssetInterceptRules(), CreateAssetInterceptRule(), UpdateAssetInterceptRule(), DeleteAssetInterceptRule(), ToggleAssetInterceptRule()

    pub fn scanAssetInterceptRule(_row: serde_json::Value) -> serde_json::Value {
        // canonicalise one asset_intercept_rules row
        serde_json::json!({
            "id": ji64(&_row, "id"),
            "enabled": ji64(&_row, "enabled") != 0,
            "kind": jstr(&_row, "kind"),
            "pattern": jstr(&_row, "pattern"),
            "note": jstr(&_row, "note"),
            "builtin": ji64(&_row, "builtin") != 0,
        })
    }

// const assetInterceptRuleCols = `id, enabled, kind, pattern, note, builtin, created_at, updated_at` // non-literal, see Go source
// var r AssetInterceptRule - package-level var, see Go source
// var out []AssetInterceptRule - package-level var, see Go source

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

