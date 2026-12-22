// Rust-only structural module (see AUDIT-RUST-PORT.md - the Go tree keeps
// these helpers inside db.go; the port splits them for reuse).
// STATUS: real implementation.
//! Small db helpers shared across the store modules.

use crate::db::db::Store;

/// now_iso is the UTC RFC3339 timestamp the schema defaults use.
pub fn now_iso() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let ms = now.subsec_millis();
    let (y, mo, d, h, mi, s) = civil_from_unix(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms:03}Z")
}

/// civil_from_unix converts a unix timestamp to (Y, M, D, h, m, s) in UTC.
/// Days-from-civil algorithm (Howard Hinnant), no external chrono dep.
pub fn civil_from_unix(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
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
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, h, mi, s)
}

/// rand_id is a short lowercase random token (Go: names like `task-a1b2c3`).
pub fn rand_id(prefix: &str, len: usize) -> String {
    const ALPHA: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::with_capacity(len);
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ (std::process::id() as u64) << 32;
    let mut x = seed | 1;
    for _ in 0..len {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        out.push(ALPHA[(x % 36) as usize] as char);
    }
    format!("{prefix}-{out}")
}

/// json_or_null renders a serde_json value into TEXT for the store.
pub fn json_or_null(v: &serde_json::Value) -> String {
    if v.is_null() { "null".into() } else { v.to_string() }
}

/// trunc bounds a string to n chars with an ellipsis marker.
pub fn trunc(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() }
    else { s.chars().take(n).collect::<String>() + "…" }
}

/// scalar queries used across store modules.
pub fn query_i64(store: &Store, sql: &str, params: &[&dyn rusqlite::ToSql]) -> crate::Result<i64> {
    store.with_conn(|c| c.query_row(sql, params, |r| r.get(0)))
}

pub fn query_string(store: &Store, sql: &str, params: &[&dyn rusqlite::ToSql]) -> crate::Result<String> {
    store.with_conn(|c| c.query_row(sql, params, |r| r.get(0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn civil_roundtrip() {
        assert_eq!(civil_from_unix(0), (1970, 1, 1, 0, 0, 0));
        assert_eq!(civil_from_unix(1765151378), (2025, 12, 7, 23, 49, 38));
        assert_eq!(civil_from_unix(1765160978), (2025, 12, 8, 2, 29, 38));
    }
    #[test]
    fn rand_ids() {
        let a = rand_id("task", 6);
        let b = rand_id("task", 6);
        assert!(a.starts_with("task-") && b.starts_with("task-"));
        assert_ne!(a, b);
    }
}
