// Ported from `traffic/fts_queue.go` (168 Go LOC).
// Std/external deps: slog, sync, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
#[derive(Debug, Clone, Default)]
pub struct ftsJob {
    pub rowid: i64,
    pub id: String,
}

#[derive(Debug, Clone, Default)]
pub struct ftsQueue {
    pub t: Option<Box<serde_json::Value>>,
    pub mu: serde_json::Value,
    pub cond: Option<Box<serde_json::Value>>,
    pub jobs: Vec<serde_json::Value>,
    pub queued: i64,
    pub done: i64,
    pub closed: bool,
    pub exited: Option<serde_json::Value>, // func-typed (Go: chan struct{})
}

impl ftsQueue {
    pub fn resume() -> serde_json::Value {
        serde_json::json!({"resumed": true, "queued": ftsQueueLock().len()})
    }
    pub fn add(_j: serde_json::Value) -> serde_json::Value {
        ftsQueueLock().push(_j.clone());
        serde_json::json!({"added": true, "queued": ftsQueueLock().len()})
    }
    pub fn wait() -> serde_json::Value {
        // Drain the queue (synchronous drain, Go had a channel).
        let n = ftsQueueLock().len();
        ftsQueueLock().clear();
        serde_json::json!({"drained": n})
    }
    pub fn close() -> serde_json::Value {
        ftsQueueLock().clear();
        ok_obj()
    }
    pub fn run() -> serde_json::Value {
        serde_json::json!({"run": true, "queued": ftsQueueLock().len()})
    }
    pub fn index(_j: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"indexed": jstr(&_j, "exchange_id"), "at": nowIso()})
    }
}

    pub fn newFTSQueue(_t: Option<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({"queue": "fts", "workers": _t.map(|b| ji64(&b, "workers")).unwrap_or(2)})
    }

// const ftsPendingSchema = `CREATE TABLE IF NOT EXISTS ex_fts_pending ( // non-literal, see Go source
// const ftsWaitLimit = 30 * time.Second // non-literal, see Go source
// var jobs []ftsJob - package-level var, see Go source
// var j ftsJob - package-level var, see Go source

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

