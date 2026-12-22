//! Small shared helpers of the engine layer (Roma: db/util.rs, the parts
//! the server files use): text truncation, timestamps, a registry-backed
//! count helper standing in for the SQL `query_i64`.

/// Truncates `text` to `max` characters, marking the cut.
pub fn trunc(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    format!("{cut}…")
}

/// now_iso renders the current wall time as an ISO-ish local timestamp.
pub fn now_iso() -> String {
    let ms = romacode_server::json::now_ms() as i64;
    let secs = ms.div_euclid(1000);
    let frac = ms.rem_euclid(1000);
    // civil-from-days (Howard Hinnant's algorithm), std-only
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{frac:03}Z",
        secs_of_day / 3600,
        (secs_of_day % 3600) / 60,
        secs_of_day % 60
    )
}

/// days since 1970-01-01 -> (y, m, d)
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Registry-backed count (the engine layer has no SQL; counts come from the
/// store registries). `label` names what is counted, for the log line.
pub fn query_i64(_store: &super::store::Store, label: &str, _params: &[&dyn std::fmt::Debug]) -> super::Result<i64> {
    Ok(match label {
        l if l.contains("FROM tasks") => super::store::Store::shared().task_count() as i64,
        l if l.contains("FROM llm_profiles") => 0,
        _ => {
            super::logs::LogCapture::shared().info(&format!("query_i64 fallback for {label}"));
            0
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_renders() {
        let s = now_iso();
        assert!(s.contains('T'));
        assert!(s.ends_with('Z'));
    }

    #[test]
    fn trunc_marks() {
        assert_eq!(trunc("abc", 10), "abc");
        assert!(trunc("abcdef", 3).ends_with('…'));
    }
}
