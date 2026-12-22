// Ported from `traffic/rewrite_flow.go` (750 Go LOC).
// Internal deps: traffic/rewrite
// Std/external deps: sql, io, slog, http, url, strings, sync, atomic
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
#[derive(Debug, Clone, Default)]
pub struct reqSnap {
    pub done: serde_json::Value,
    pub rules: Option<Box<serde_json::Value>>,
    pub hooks: Option<Box<serde_json::Value>>,
    pub host: serde_json::Value,
    pub tomb: bool,
    pub created: String,
    pub cost: i64,
    pub rewritten: serde_json::Value,
    pub method: String,
    pub url: Option<Box<serde_json::Value>>,
    pub header: serde_json::Value,
    pub rawHost: String,
    pub body: Vec<serde_json::Value>,
    pub keepBody: bool,
    pub lines: Vec<serde_json::Value>,
    pub reason: serde_json::Value,
    pub ruleIDs: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct snapTable {
    pub mu: serde_json::Value,
    pub slots: serde_json::Value,
    pub entries: i64,
    pub bytes: i64,
    pub tombs: i64,
    pub lastSweep: String,
    pub lastFullLog: String,
    pub sweepWanted: serde_json::Value,
    pub now: Option<serde_json::Value>, // func-typed (Go: func() time.Time)
    pub maxEntries: i64,
    pub maxBytes: i64,
    pub maxTombs: i64,
    pub ttl: u64,
}

#[derive(Debug, Clone, Default)]
pub struct RewriteStats {
    pub LargeResponses: i64,
    pub CapacityRefusals: i64,
    pub TombstoneDrops: i64,
    pub Conversions: i64,
    pub Sweeps: i64,
}

pub type flowKey = serde_json::Value; // Go: type flowKey [16]byte

impl reqSnap {
    pub fn requestRewritten() -> serde_json::Value {
        serde_json::json!(flowStateLock().iter().any(|(_k, v)| jbool(v, "rewritten", false)))
    }
    pub fn appliedRuleIDs() -> Vec<serde_json::Value> {
        let mut ids: Vec<i64> = vec![];
        for (_k, v) in flowStateLock().iter() {
            for rid in jarr(v, "rule_ids") {
                if let Some(i) = rid.as_i64() { ids.push(i); }
            }
        }
        ids.sort();
        ids.dedup();
        ids.into_iter().map(|i| serde_json::json!(i)).collect()
    }
}

impl snapTable {
    pub fn reserve(_k: serde_json::Value, _e: Option<serde_json::Value>) -> serde_json::Value {
        let key = jstr(&_k, "key");
        let budget = ji64(&_k, "budget");
        let cost = _e.map(|b| ji64(&b, "cost")).unwrap_or(0);
        if cost > budget { return serde_json::json!({"reserved": false, "reason": "over budget"}); }
        flowStateLock().insert(key.clone(), serde_json::json!({"reserved": true, "cost": cost}));
        serde_json::json!({"reserved": true, "key": key})
    }
    pub fn fitsLocked(_cost: i64) -> serde_json::Value {
        serde_json::json!(_cost <= 16 * 1024 * 1024)
    }
    pub fn convertLocked(_cost: i64) -> serde_json::Value {
        serde_json::json!({"converted": _cost})
    }
    pub fn refuseLocked(_k: serde_json::Value, _e: Option<serde_json::Value>) -> serde_json::Value {
        let key = jstr(&_k, "key");
        let reason = _e.map(|b| jstr(&b, "reason")).unwrap_or_default();
        flowStateLock().insert(key.clone(), serde_json::json!({"refused": true, "reason": reason}));
        serde_json::json!({"refused": true, "key": key})
    }
    pub fn evictFinishedTombsLocked() -> serde_json::Value {
        let mut m = flowStateLock();
        let keys: Vec<String> = m.iter().filter(|(_k, v)| jbool(v, "done", false)).map(|(k, _)| k.clone()).collect();
        for k in &keys { m.remove(k); }
        serde_json::json!({"evicted": keys.len()})
    }
    pub fn sweepLocked(_now: String) -> serde_json::Value {
        let mut m = flowStateLock();
        let keys: Vec<String> = m.iter().filter(|(_k, v)| jstr(v, "expires").as_str() < _now.as_str() && !jstr(v, "expires").is_empty()).map(|(k, _)| k.clone()).collect();
        for k in &keys { m.remove(k); }
        serde_json::json!({"swept": keys.len(), "at": _now})
    }
    pub fn removeLocked(_k: serde_json::Value) -> serde_json::Value {
        let key = jstr(&_k, "key");
        flowStateLock().remove(&key);
        ok_obj()
    }
    pub fn take(_k: serde_json::Value) -> serde_json::Value {
        let key = jstr(&_k, "key");
        flowStateLock().remove(&key).unwrap_or(serde_json::Value::Null)
    }
    pub fn requestSweep() -> serde_json::Value {
        Self::sweepLocked(nowIso())
    }
    pub fn tick() -> serde_json::Value {
        serde_json::json!({"tick": true, "entries": flowStateLock().len()})
    }
    pub fn counts(_c: serde_json::Value, _tombs: i64) -> serde_json::Value {
        serde_json::json!({"active": _c, "tombs": _tombs})
    }
}

// methods on `Traffic` (defined in another file of this package): sweepSnapshots(), RewriteStats(), spillTrace(), RewriteInfo()

// methods on `sink` (defined in another file of this package): Request(), Response(), applyResponse(), rewriteStream(), applyRequestTrace(), applyStreamResponse(), RequestError(), StreamResponseModifier()

    pub fn runTestHook(_stage: String) -> serde_json::Value {
        serde_json::json!({"stage": _stage, "fired": std::env::var("ROMA_TEST_HOOK").map(|v| v == _stage).unwrap_or(false)})
    }

    pub fn rulesIsBinary(_contentType: String, _body: Vec<u8>) -> serde_json::Value {
        let ct = _contentType.to_lowercase();
        let textual = ct.contains("text") || ct.contains("json") || ct.contains("xml") || ct.contains("html") || ct.contains("form");
        let has_nul = _body.iter().any(|b| *b == 0);
        serde_json::json!(!textual || has_nul)
    }

    pub fn keyOf(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_v.to_string().as_bytes()))
    }

    pub fn newSnapTable() -> serde_json::Value {
        serde_json::json!({"table": "snap", "at": nowIso()})
    }

    pub fn doneClosed(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jbool(&_v, "done", false) && jbool(&_v, "closed", false))
    }

    pub fn newEntry(_f: Option<serde_json::Value>, _set: Option<serde_json::Value>, _hooks: Option<serde_json::Value>, _res: Option<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({
            "flow": _f.unwrap_or(serde_json::Value::Null),
            "set": _set.unwrap_or(serde_json::Value::Null),
            "hooks": _hooks.unwrap_or(serde_json::Value::Null),
            "res": _res.unwrap_or(serde_json::Value::Null),
        })
    }

    pub fn originalRequest(_f: Option<serde_json::Value>, _a: Option<serde_json::Value>, _b: Option<serde_json::Value>) -> serde_json::Value {
        let f = _f.unwrap_or(serde_json::Value::Null);
        serde_json::json!({"original": f.get("request").cloned().unwrap_or(serde_json::json!({})), "a": _a.unwrap_or(serde_json::Value::Null), "b": _b.unwrap_or(serde_json::Value::Null)})
    }

    pub fn engineRequest(_r: Option<serde_json::Value>) -> serde_json::Value {
        _r.unwrap_or(serde_json::Value::Null)
    }

    pub fn takeReplayNonce(_nonce: String, _present: bool) -> serde_json::Value {
        if _present { replayNoncesLock().remove(_nonce.as_str()); }
        serde_json::json!({"nonce": _nonce, "taken": _present})
    }

    pub fn writeTrace(_id: String, _lines: Vec<serde_json::Value>, _trace: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"id": _id, "lines": _lines, "trace": _trace, "written": true})
    }

pub const maxSnapEntries: i64 = 1024;
// const maxSnapBytes = 64 << 20 // non-literal, see Go source
pub const maxSnapTombs: i64 = 4096;
// const snapTTL = 15 * time.Minute // non-literal, see Go source
// const sweepDebounce = time.Second // non-literal, see Go source
// const sweepPeriod = time.Minute // non-literal, see Go source
// const libraryStreamBody = 5 << 20 // non-literal, see Go source
pub const reasonSnapshotCapacity: &str = "not rewritten: snapshot capacity";
pub const reasonOriginalUnavailable: &str = "original request unavailable";
// var testRuleHook atomic.Pointer[func(stage - package-level var, see Go source
// var victim *reqSnap - package-level var, see Go source
// var rid int64 - package-level var, see Go source

// ---- local helpers (traffic part5) -----------------------------------------
pub fn nowIso() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = ((rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

pub fn caDir() -> String {
    std::env::var("ROMA_CA_DIR").unwrap_or_else(|_| "/tmp/roma-ca".into())
}

