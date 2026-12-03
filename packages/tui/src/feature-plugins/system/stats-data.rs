//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/stats-data.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionStatsInfo } from "@romacode/client"
//   import { TokenUsage } from "@romacode/schema/token-usage"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn statsMetrics(_stats: SessionStatsInfo) {
    // return [
    //     {
    //       label: "tokens",
    //       value: TokenUsage.total(stats.tokens),
    //     },
    //     { label: "best streak", value: stats.streak },
    //     { label: "active days", value: stats.activeDays },
    //     { label: "sessions", value: stats.sessions },
    //   ]
}
pub fn statsNumber(_value: f64) {
    // return new Intl.NumberFormat("en-US", { notation: "compact", maximumFractionDigits: 1 }).format(value)
}
