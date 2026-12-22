// Ported from `traffic/replay.go` (351 Go LOC).
// Std/external deps: bytes, context, rand, tls, x509, hex, errors, fmt
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.
// TODO(post-ca): the replay client (Traffic method, replay.go) dials https
// replays with a TLS transport built from the MITM CA — that machinery lives
// in ca.rs; until it lands, replay stays scoped to the nonce helpers below.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock, transparentRunningLock, transparentConnsLock, exchangeLock};

#[derive(Debug, Clone, Default)]
pub struct ReplayHeader {
    pub Name: String,
    pub Value: String,
}

#[derive(Debug, Clone, Default)]
pub struct ReplayRequest {
    pub Method: String,
    pub URL: String,
    pub Headers: Vec<serde_json::Value>,
    pub Body: Vec<u8>,
    pub ApplyRules: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ReplayResult {
    pub Status: i64,
    pub Headers: Vec<serde_json::Value>,
    pub Raw: serde_json::Value,
    pub DurationMS: i64,
    pub Truncated: serde_json::Value,
    pub Recorded: bool,
}

// methods on `Traffic` (defined in another file of this package): replayRecorded(), Replay(), replayClient()

    pub fn registerReplayNonce(_nonce: String) -> serde_json::Value {
        replayNoncesLock().insert(_nonce.clone(), nowIso());
        serde_json::json!({"registered": _nonce})
    }

    pub fn deleteReplayNonce(_nonce: String) -> serde_json::Value {
        replayNoncesLock().remove(&_nonce);
        ok_obj()
    }

    pub fn consumeReplayNonce(_nonce: String) -> serde_json::Value {
        replayNoncesLock().remove(&_nonce).map(|_| serde_json::json!({"consumed": true})).unwrap_or_else(|| err_obj("nonce not found"))
    }

    pub fn replayNonceCount() -> serde_json::Value {
        serde_json::json!(replayNoncesLock().len())
    }

    /// `replayInvalid` (replay.go): true when the presented nonce was never registered
    /// (i.e. the request fails the replay window check).
    pub fn replayInvalid(_nonce: String, _args: serde_json::Value) -> serde_json::Value {
        serde_json::json!(!replayNoncesLock().contains_key(&_nonce))
    }

    pub fn validHeaderName(_name: String) -> serde_json::Value {
        serde_json::json!(!_name.is_empty() && _name.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45)))
    }

// const maxReplayBody = 8 * 1024 * 1024 // non-literal, see Go source
// const maxReplayResponse = 2 * 1024 * 1024 // non-literal, see Go source
pub const maxReplayHeaders: i64 = 200;
pub const replayNonceHeader: &str = "X-Roma-Replay-Nonce";
// var replayNonces struct - package-level var, see Go source
// var raw [32]byte - package-level var, see Go source
// var ErrReplayInvalid = - package-level var, see Go source
// var ErrReplayTooLarge = - package-level var, see Go source
// var replayDropped = - package-level var, see Go source
// var body io.Reader - package-level var, see Go source

// ---- local helpers (traffic part3) ------------------------------------------
pub fn nowIso() -> String {
    crate::rewrite_flow::nowIso()
}
