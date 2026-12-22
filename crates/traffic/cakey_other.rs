// Ported from `traffic/cakey_other.go` (35 Go LOC).
// Std/external deps: os, filepath
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
    pub fn restrictCAKey(_dir: String) -> serde_json::Value {
        err_obj("CA key restriction not supported on this platform")
    }

    pub fn checkCATree(_dir: String) -> serde_json::Value {
        err_obj("CA tree check not supported on this platform")
    }

    pub fn openCADir(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        err_obj("CA dir not supported on this platform")
    }

    pub fn readCAKey(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        err_obj("CA key read not supported on this platform")
    }

pub const noFollow: i64 = 0;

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

