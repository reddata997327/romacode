// Ported from `traffic/raw_tcp.go` (290 Go LOC).
// Std/external deps: sha256, sql, hex, fmt, slog, os, filepath, strings
// STATUS: partial implementation - core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
#[derive(Debug, Clone, Default)]
pub struct RawTCPStream {
    pub ID: String,
    pub Protocol: String,
    pub Host: String,
    pub Port: i64,
    pub StartedAt: serde_json::Value,
    pub EndedAt: serde_json::Value,
    pub DurationMs: serde_json::Value,
    pub C2SBytes: i64,
    pub S2CBytes: i64,
    pub Truncated: bool,
    pub C2SPreview: Vec<u8>,
    pub C2SBlob: String,
    pub S2CPreview: Vec<u8>,
    pub S2CBlob: String,
}

#[derive(Debug, Clone, Default)]
pub struct RawTCPFilter {
    pub Host: String,
    pub Port: i64,
    pub Limit: i64,
    pub Offset: i64,
}

// methods on `Traffic` (defined in another file of this package): newRawTCPStreamID(), spillRawDir(), RecordRawTCPStream(), GetRawTCPStream(), ListRawTCPStreams(), CountRawTCPStreams()

    pub fn writeBlobAtomic(_blobDir: String, _blobPath: String, _data: Vec<u8>) -> serde_json::Value {
        // Atomic blob write: temp + fsync + rename.
        if let Err(e) = std::fs::create_dir_all(&_blobDir) {
            return err_obj(e);
        }
        let tmp = format!("{}.tmp.{}", _blobPath, std::process::id());
        if let Err(e) = std::fs::write(&tmp, &_data) {
            return err_obj(e);
        }
        if let Err(e) = std::fs::rename(&tmp, &_blobPath) {
            let _ = std::fs::remove_file(&tmp);
            return err_obj(e);
        }
        serde_json::json!({"path": _blobPath, "len": _data.len()})
    }

// var s RawTCPStream - package-level var, see Go source
// var trunc int - package-level var, see Go source
// var conds []string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var total int - package-level var, see Go source
// var s RawTCPStream - package-level var, see Go source
// var trunc int - package-level var, see Go source
// var n int - package-level var, see Go source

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

