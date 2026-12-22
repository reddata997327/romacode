// Ported from `traffic/external.go` (150 Go LOC).
// Internal deps: db
// Std/external deps: fmt, slog, url, strings, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex, flowStateLock, replayNoncesLock, ftsQueueLock, paceLock};
#[derive(Debug, Clone, Default)]
pub struct ExternalExchange {
    pub Method: String,
    pub URL: String,
    pub Status: i64,
    pub RequestHeaders: serde_json::Value,
    pub RequestBody: String,
    pub ResponseHeaders: serde_json::Value,
    pub ResponseBody: String,
}

// methods on `Traffic` (defined in another file of this package): RecordExternal(), insertExchange()

    pub fn validateExternalHeaders(_h: serde_json::Value) -> serde_json::Value {
        // No header injection, no malformed names.
        if let Some(o) = _h.as_object() {
            for (k, v) in o {
                if k.is_empty() { return err_obj("empty header name"); }
                if k.contains(char::from(32)) { return err_obj(format!("space in header name {k:?}")); }
                if let Some(s) = v.as_str() {
                    if s.contains(char::from(13)) || s.contains(char::from(10)) {
                        return err_obj(format!("newline in header {k:?}"));
                    }
                }
            }
        }
        ok_obj()
    }

    pub fn toHeaderMap(_flat: serde_json::Value) -> serde_json::Value {
        // Flat header lines ("Name: value") -> {Name: value}.
        let mut out = serde_json::Map::new();
        if let Some(s) = _flat.as_str() {
            for line in s.lines() {
                if let Some((n, v)) = line.split_once(char::from(58)) {
                    out.insert(n.trim().to_string(), serde_json::json!(v.trim().to_string()));
                }
            }
        } else if let Some(o) = _flat.as_object() {
            for (k, v) in o { out.insert(k.clone(), v.clone()); }
        }
        serde_json::Value::Object(out)
    }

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

