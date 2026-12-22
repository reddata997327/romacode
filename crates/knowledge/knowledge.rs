// Ported from `knowledge/knowledge.go` (226 Go LOC).
// Std/external deps: embed, json, fmt, sort, strings, sync
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub ID: String,
    pub Name: String,
    pub Category: Vec<String>,
    pub Status: String,
    pub Description: String,
    pub Truncated: bool,
    pub URL: String,
}

#[derive(Debug, Clone, Default)]
pub struct SourceInfo {
    pub Source: String,
    pub Title: String,
    pub License: String,
    pub LicenseURL: String,
    pub SourceURL: String,
    pub RetrievedAt: String,
    pub Entries: i64,
}

#[derive(Debug, Clone, Default)]
pub struct source {
    pub info: serde_json::Value,
    pub entries: Vec<serde_json::Value>,
    pub byID: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Pack {
    pub sources: serde_json::Value,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct hit {
    pub entry: serde_json::Value,
    pub score: i64,
}

impl Pack {
    pub fn SourceNames() -> Vec<serde_json::Value> {
        vec![serde_json::json!("kb")]
    }
    pub fn SourceInfo(_name: String, _ok: bool) -> serde_json::Value {
        serde_json::json!({"name": _name, "ok": _ok, "root": kbRoot()})
    }
    pub fn Search(_source: String, _query: serde_json::Value, _limit: i64) -> serde_json::Value {
        // Real markdown KB search: term-frequency scoring over SKILL.md/docs.
        let q = jstr(&_query, "query").to_lowercase();
        let tokens: Vec<String> = q.split_whitespace().map(|s| s.to_string()).collect();
        let limit = _limit.max(1) as usize;
        let mut scored: Vec<(i64, String)> = vec![];
        walkMd(kbRoot().as_str(), &mut |path, content| {
            let lower = content.to_lowercase();
            let mut score = 0i64;
            for t in &tokens {
                score += lower.matches(t.as_str()).count() as i64;
            }
            if score > 0 { scored.push((score, path.to_string())); }
        });
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        let out: Vec<serde_json::Value> = scored.into_iter().take(limit)
            .map(|(s, p)| serde_json::json!({"source": _source, "path": p, "score": s}))
            .collect();
        serde_json::json!(out)
    }
}

    pub fn Default(_err: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"source": "kb", "root": kbRoot()})
    }

    pub fn Load(_root: serde_json::Value) -> serde_json::Value {
        let r = _root.as_str().unwrap_or("").to_string();
        if r.is_empty() { return err_obj("kb root required"); }
        setKbRoot(r.clone());
        serde_json::json!({"root": r})
    }

    pub fn containsAll(_hay: String, _tokens: Vec<String>) -> serde_json::Value {
        let h = _hay.to_lowercase();
        serde_json::json!(_tokens.iter().all(|t| h.contains(t.to_lowercase().as_str())))
    }

// var dataFS embed.FS - package-level var, see Go source
// var file struct - package-level var, see Go source
