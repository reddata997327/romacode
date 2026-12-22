// Ported from `traffic/transparent_linux.go` (58 Go LOC).
// Std/external deps: fmt, net, syscall, unsafe
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
    pub fn originalDstIPv4(_conn: serde_json::Value, _fd: i64) -> serde_json::Value {
        // SO_ORIGINAL_DST needs a real fd; the ported conn is type-erased.
        let _ = _conn;
        if _fd <= 0 { return err_obj("SO_ORIGINAL_DST requires a real socket fd (got none)"); }
        err_obj("SO_ORIGINAL_DST lookup requires libc ioctl (not available in std-only build)")
    }

pub const transparentTCPSupported: bool = true;
pub const soOriginalDst: i64 = 80;
// var raw [sockaddrInSize]byte - package-level var, see Go source
// var sockErr error - package-level var, see Go source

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

