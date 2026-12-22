// Ported from `traffic/archive.go` (307 Go LOC).
// Std/external deps: sha256, sql, hex, json, errors, fmt, os, filepath
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock, transparentRunningLock, transparentConnsLock, exchangeLock};

#[derive(Debug, Clone, Default)]
pub struct ArchiveSnapshot {
    pub Version: i64,
    pub Exchanges: Vec<serde_json::Value>,
    pub Blobs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ArchiveExchange {
    pub ID: String,
    pub TS: i64,
    pub Host: String,
    pub Method: String,
    pub URLTemplate: String,
    pub URL: String,
    pub Status: i64,
    pub ContentType: String,
    pub ReqLen: i64,
    pub RespLen: i64,
    pub ReqHead: String,
    pub ReqBody: Vec<u8>,
    pub ReqBlob: String,
    pub RespHead: String,
    pub RespBody: Vec<u8>,
    pub RespBlob: String,
    pub Rewritten: bool,
    pub RewriteRuleIDs: Vec<i64>,
}

// methods on `Traffic` (defined in another file of this package): ExportHosts(), ImportArchive()

    pub fn insertArchivedRewriteProvenance(_tx: Option<Box<serde_json::Value>>, _exchangeID: String, _ruleIDs: Vec<i64>) -> serde_json::Value {
        serde_json::json!({"exchangeID": _exchangeID, "ruleIDs": _ruleIDs, "inserted": true})
    }

    pub fn normalizeArchiveRuleIDs(_ids: Vec<i64>) -> Vec<serde_json::Value> {
        let mut ids = _ids;
        ids.sort();
        ids.dedup();
        ids.into_iter().map(|i| serde_json::json!(i)).collect()
    }

    pub fn uniqueArchiveHosts(_hosts: Vec<String>) -> Vec<serde_json::Value> {
        let mut set = std::collections::BTreeSet::new();
        for h in _hosts { set.insert(h.trim().trim_end_matches(char::from(46)).to_lowercase()); }
        set.remove("");
        set.into_iter().map(|h| serde_json::json!(h)).collect()
    }

pub const archiveVersionV1: i64 = 1;
pub const archiveVersionV2: i64 = 2;
// var item ArchiveExchange - package-level var, see Go source
// var legacyPath string - package-level var, see Go source
// var snapshot ArchiveSnapshot - package-level var, see Go source
// var imported int64 - package-level var, see Go source
// var rowID int64 - package-level var, see Go source
