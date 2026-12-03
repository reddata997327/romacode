//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/sync-range.ts`.
//!
// Original imports:
//   import { startOfIsoWeek, startOfUtcDay } from "./domain/stat"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Ingestion lag before the datalake has all events for a period.
pub const DATALAKE_INGESTION_LAG_MS: i64 = 5 * 60_000;
/// Stats begin at the first complete day; May 27 was partial.
pub const STATS_DATA_START_MS: i64 = 1_779_926_400_000; // 2026-05-28T00:00:00.000Z
pub const WEEK_MS: i64 = 7 * 86_400_000;
pub const DISPLAY_WINDOW_MS: i64 = 56 * 86_400_000;
// A retention result needs one complete activity week plus its complete return
// week. Keep another partial week of slack around the ISO-week boundary.
pub const RETENTION_INCREMENTAL_LOOKBACK_MS: i64 = 16 * 86_400_000;
// Anchor incremental passes to the ISO week containing this lookback, so the pass
// after a week boundary still recomputes the previous week's final aggregates even
// if the boundary pass itself failed.
pub const INCREMENTAL_LOOKBACK_MS: i64 = 2 * 3_600_000;

/// The computed windows for one sync pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncRange {
    pub period_start_ms: i64,
    pub period_end_ms: i64,
    pub retention_start_ms: i64,
    pub retention_end_ms: i64,
}

/// Events are append-only, so completed periods never change once synced.
/// Hourly incremental passes recompute only the periods the current ISO week
/// can still touch and the latest retention cohorts. The daily history pass
/// recomputes the rest of the display window (normalization changes, retired
/// dimension cleanup). The two never share a period or cohort, so the slow
/// history pass can run beside them.
pub fn syncRange(started_at_ms: i64, history: bool) -> SyncRange {
    let period_end = (started_at_ms - DATALAKE_INGESTION_LAG_MS) / 60_000 * 60_000;
    let incremental_start = incrementalPeriodStart(period_end);
    let retention_end = startOfUtcDay(period_end);
    let retention_start = (retention_end - RETENTION_INCREMENTAL_LOOKBACK_MS).max(STATS_DATA_START_MS);
    if !history {
        return SyncRange {
            period_start_ms: incremental_start,
            period_end_ms: period_end,
            retention_start_ms: retention_start,
            retention_end_ms: retention_end,
        };
    }
    let window_start = displayWindowStart(period_end);
    SyncRange {
        period_start_ms: window_start,
        period_end_ms: incremental_start,
        retention_start_ms: window_start,
        // A cohort is computed only once its return week ends by this bound, so
        // history stops one cohort before the first one the incremental pass
        // recomputes.
        retention_end_ms: startOfIsoWeek(retention_start) + WEEK_MS,
    }
}

// May 27 was partial, so keep stats anchored at the first complete day.
fn displayWindowStart(period_end: i64) -> i64 {
    (startOfIsoWeek(period_end) - WEEK_MS).min(period_end - DISPLAY_WINDOW_MS).max(STATS_DATA_START_MS)
}

fn incrementalPeriodStart(period_end: i64) -> i64 {
    startOfIsoWeek(period_end - INCREMENTAL_LOOKBACK_MS).max(STATS_DATA_START_MS)
}

/// `startOfUtcDay` from `domain/stat`: midnight UTC of the day containing
/// `epoch_ms`.
pub fn startOfUtcDay(epoch_ms: i64) -> i64 {
    epoch_ms.div_euclid(86_400_000) * 86_400_000
}

/// `startOfIsoWeek` from `domain/stat`: Monday 00:00 UTC of the ISO week
/// containing `epoch_ms`.
pub fn startOfIsoWeek(epoch_ms: i64) -> i64 {
    let day_start = startOfUtcDay(epoch_ms);
    // Days since 1970-01-01 (a Thursday): ISO weekday 1 = Monday.
    let days = day_start.div_euclid(86_400_000);
    // 1970-01-01 was ISO weekday 4.
    let iso_weekday = (days.rem_euclid(7) + 4 - 1) % 7 + 1;
    day_start - (iso_weekday - 1) * 86_400_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_week_starts_on_monday() {
        // 2026-06-01 is a Monday.
        let monday = 1_780_272_000_000; // 2026-06-01, a Monday
        assert_eq!(startOfIsoWeek(monday), monday);
        // Wednesday of the same week snaps back to Monday.
        assert_eq!(startOfIsoWeek(monday + 2 * 86_400_000), monday);
    }
}
