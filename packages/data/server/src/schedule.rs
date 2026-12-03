//! Rust counterpart of the TypeScript module `romacode/packages/data/server/src/schedule.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const HOURLY_SCHEDULE: &str = "5 * * * *";
pub const HISTORY_SCHEDULE: &str = "20 3 * * *";
pub type DataSyncParams = String /* { history?: boolean */; // original: type DataSyncParams = { history?: boolean
pub fn instanceId(_scheduledAt: String, _history: bool) {
    // if (history) return `data-history-${scheduledAt.toISOString().slice(0, 10)}`
    //   return `data-hourly-${scheduledAt.toISOString().slice(0, 13)}`
}
pub fn recentInstanceIds(_scheduledAt: String, _history: bool) {
    // return Array.from({ length: history ? HISTORY_LOOKBACK : HOURLY_LOOKBACK }, (_, index) =>
    //     instanceId(new Date(scheduledAt.getTime() - index * (history ? DAY_MS : HOUR_MS)), history),
    //   )
}
pub fn skipReason(_id: String, _instances: Vec<String /* { id: string; status: string | undefined } */>) {
    // const own = instances.find((instance) => instance.id === id && instance.status !== undefined)
    //   if (own) return { reason: "already created", instance: own.id, status: own.status }
    //   const active = instances.find((instance) => instance.status !== undefined && ACTIVE.has(instance.status))
    //   if (active) return { reason: "previous run active", instance: active.id, status: active.status }
}
pub fn isWorkflowError(_error: String, _code: String /* "instance.not_found" | "instance.already_exists" */) {
    // return error instanceof Error && error.message.includes(code)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Keep in sync with the schedules in services/data/sync.config.ts.
const HOUR_MS = 3_600_000
const DAY_MS = 24 * HOUR_MS
// How far back a run can still be active: hourly runs finish within hours, history
// runs within days.
const HOURLY_LOOKBACK = 6
const HISTORY_LOOKBACK = 3
const ACTIVE = new Set(["queued", "running", "waiting", "paused", "waitingForPause"])

 startedAt?: string }

// One ID per schedule slot, so a repeated trigger cannot start a second run.


// The newest IDs of the same kind a run may still be using, starting with this
// slot's own. Hourly and history runs cover different periods and their writes
// are idempotent, so one kind never waits for the other.


// Runs of one kind never overlap: two would repeat R2 SQL spend for the same
// periods. `undefined` means the instance does not exist.


// Workflow bindings reject with plain Errors whose message carries the code, as
// "instance.not_found" or "(instance.already_exists) Instance already exists"."#;
