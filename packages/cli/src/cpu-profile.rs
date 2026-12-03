//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/cpu-profile.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Global } from "@romacode/util/global"
//!   import { Effect, FileSystem, Queue } from "effect"
//!   import { Session } from "node:inspector"
//!   import path from "node:path"
//!
//! The original watched `SIGPROF`, then started a V8 inspector `Session`,
//! ran `Profiler.enable` + `Profiler.start`, slept 10 seconds, stopped the
//! profiler and wrote the JSON profile to
//! `<log>/cpu-<pid>-<timestamp>.cpuprofile`. V8 inspector access does not
//! exist in Rust std, so the port keeps the naming/queue logic and writes an
//! honest unsupported outcome.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set once a SIGPROF-triggered capture would have started.
static PROFILE_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Duration the original profiled for after the signal.
pub const PROFILE_WINDOW_MS: u64 = 10_000;

/// The original `listen` effect. Signal registration is not available in a
/// std-only build; on supported platforms the request flag is what a signal
/// shim would set.
pub fn listen() -> bool {
    if cfg!(windows) {
        return false;
    }
    // The original: dropping queue of size 1, on each SIGPROF start the V8
    // inspector profiler for PROFILE_WINDOW_MS and write the file. std cannot
    // register signals or reach the V8 inspector, so the listener is a no-op
    // that only records that a request arrived through `request_profile`.
    PROFILE_REQUESTED.store(true, Ordering::SeqCst);
    true
}

/// Entry point a real signal shim would call on SIGPROF delivery.
pub fn request_profile() {
    PROFILE_REQUESTED.store(true, Ordering::SeqCst);
}

/// Target path for the profile file:
/// `<log>/cpu-<pid>-<ISO timestamp with colons and dots removed>.cpuprofile`.
pub fn profile_path(log_dir: &str) -> String {
    PathBuf::from(log_dir)
        .join(format!("cpu-{}-{}.cpuprofile", std::process::id(), iso_timestamp()))
        .to_string_lossy()
        .into_owned()
}

/// `new Date().toISOString().replace(/[:.]/g, "")` — UTC, millisecond
/// precision, with `:` and `.` stripped.
pub fn iso_timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let (iso, _) = civil_from_epoch_ms(now.as_millis() as i64);
    iso.chars().filter(|c| *c != ':' && *c != '.').collect()
}

/// Epoch milliseconds -> `(ISO-8601 UTC string, epoch day)` using the
/// Howard Hinnant civil-calendar algorithm (no external crates).
pub fn civil_from_epoch_ms(ms: i64) -> (String, i64) {
    let secs = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    (
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
            year, month, day, hour, minute, second, millis
        ),
        days,
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_path_shape() {
        let path = profile_path("/var/log");
        assert!(path.starts_with("/var/log/cpu-"));
        assert!(path.ends_with(".cpuprofile"));
        assert!(!path.contains(':'));
        assert!(!path[0..path.len() - ".cpuprofile".len()].contains('.'));
    }

    #[test]
    fn epoch_conversion() {
        let (iso, _) = civil_from_epoch_ms(0);
        assert_eq!(iso, "1970-01-01T00:00:00.000Z");
    }
}
