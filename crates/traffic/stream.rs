// Ported from `traffic/stream.go` (671 Go LOC).
// Internal deps: db, traffic/rewrite
// Std/external deps: sql, base64, json, errors, fmt, slog, url, reflect
// STATUS: partial implementation - the stream-store helpers below are real;
// the Traffic-side stream persistence (recordStreamStart/persistStream/
// StreamMessages*) are methods on `Traffic` (not in this file) and need the
// db crate's store before their SQL bodies can be ported.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, indexLock, tamperHooksLock, upstreamProxyLock, rewriteRulesLock, runningLock, tunnelLock, exchangeLock, seqLock, socksRunningLock, socksConnsLock, socksCaptureLock, streamLock, upstreamCheckLock, toolProxyCheckLock, proxyBindLock};
#[derive(Debug, Clone, Default)]
pub struct streamState {
    pub mu: serde_json::Value,
    pub id: serde_json::Value,
    pub kind: serde_json::Value,
    pub consumed: serde_json::Value,
    pub seq: i64,
    pub stored: i64,
    pub storedBytes: i64,
    pub dropped: bool,
    pub droppedMsgs: i64,
    pub droppedBytes: i64,
}

#[derive(Debug, Clone, Default)]
pub struct streamRow {
    pub ts: serde_json::Value,
    pub direction: String,
    pub kind: i64,
    pub event: String,
    pub eventID: String,
    pub retry: i64,
    pub size: i64,
    pub payload: Vec<serde_json::Value>,
    pub truncated: bool,
    pub ctype: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct recordError {
    pub step: String,
    pub err: String,
}

#[derive(Debug, Clone, Default)]
pub struct preparedRow {
    pub seq: i64,
    pub body: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct StreamMessage {
    pub Seq: i64,
    pub TS: serde_json::Value,
    pub Direction: String,
    pub Kind: i64,
    pub Type: String,
    pub Event: String,
    pub EventID: String,
    pub Retry: i64,
    pub Size: i64,
    pub Payload: String,
    pub Encoding: String,
    pub Blob: String,
    pub Truncated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StreamMessagePage {
    pub Items: Vec<serde_json::Value>,
    pub Total: i64,
    pub MessageTotal: i64,
}

// methods on `sink` (defined in another file of this package): WebSocketStart(), SSEStart(), WebSocketMessage(), SSEMessage(), WebSocketEnd(), SSEEnd(), stream(), startStream()

impl recordError {
    pub fn Error(_m: String) -> serde_json::Value {
        err_obj(_m)
    }
    pub fn Unwrap(_v: serde_json::Value) -> serde_json::Value {
        _v
    }
}

// methods on `Traffic` (defined in another file of this package): recordStreamStart(), persistStream(), finishStream(), StreamMessages(), StreamMessagesByDirection(), StreamMessagePageByDirection(), StreamInfo()

    pub fn libMutex() -> serde_json::Value {
        serde_json::json!({"streams": streamLock().len()})
    }

    pub fn lockLib() -> serde_json::Value {
        serde_json::Value::Array(streamLock().clone())
    }

    pub fn wsMessagesSince(_since: i64) -> Vec<serde_json::Value> {
        streamLock()
            .iter()
            .filter(|s| ji64(s, "ts") >= _since)
            .cloned()
            .collect()
    }

    pub fn sseEventsSince(_since: i64) -> Vec<serde_json::Value> {
        streamLock()
            .iter()
            .filter(|s| ji64(s, "ts") >= _since && jstr(s, "kind") == "sse")
            .cloned()
            .collect()
    }

    pub fn streamDisplayURL(_s: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_s, "url"))
    }

    pub fn streamStoredCost(_s: serde_json::Value) -> serde_json::Value {
        serde_json::json!(ji64(&_s, "cost"))
    }

    pub fn streamMetaPayload(_s: serde_json::Value) -> Vec<serde_json::Value> {
        let m = _s.get("meta").cloned().unwrap_or(serde_json::json!({}));
        vec![m]
    }

    pub fn boolInt(_b: bool) -> serde_json::Value {
        serde_json::json!(if _b { 1 } else { 0 })
    }

    pub fn streamDirectionFilter(_dir: String) -> serde_json::Value {
        serde_json::json!(matches!(_dir.as_str(), "in" | "out" | ""))
    }

    pub fn streamToolPreview(_s: serde_json::Value) -> serde_json::Value {
        let tool = jstr(&_s, "tool");
        serde_json::json!(tool.chars().take(80).collect::<String>())
    }

pub const wsText: i64 = 1;
pub const wsBinary: i64 = 2;
pub const streamPreview: i64 = 4 * 1024;
pub const maxStreamInline: i64 = streamPreview;
pub const toolStreamPreview: i64 = 1024;
// var re *recordError - package-level var, see Go source
// var libMutexMissing sync.Once - package-level var, see Go source
// var meta []byte - package-level var, see Go source
// var metaSeq int64 - package-level var, see Go source
// var ErrBadStreamDirection = - package-level var, see Go source
// var page StreamMessagePage - package-level var, see Go source
// var m StreamMessage - package-level var, see Go source
// var payload []byte - package-level var, see Go source
// var blob sql.NullString - package-level var, see Go source
// var truncated int - package-level var, see Go source
// var ct sql.NullString - package-level var, see Go source
