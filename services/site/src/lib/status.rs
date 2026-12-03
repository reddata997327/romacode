//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/status.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { query } from "@solidjs/router"
//   import { staleValue } from "~/lib/edge-cache"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum ServiceStatus {
    Operational,
    Degraded,
    Outage,
    Unknown,
}
impl ServiceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ServiceStatus::Operational => "operational",
            ServiceStatus::Degraded => "degraded",
            ServiceStatus::Outage => "outage",
            ServiceStatus::Unknown => "unknown",
        }
    }
}
pub const bars_SOURCE: &str = r#"staleValue<ServiceStatus[]>({
  key: "status/bars",
  freshFor: 60_000,
  wait: 300,
  load: async () => {
    const response = await fetch("https://status.github.com/reddata997327/romacode/api/status", {
      signal: AbortSignal.timeout(8000),
    }).catch(() => undefined)
    if (!response?.ok) return
    const data = (await response.json()) as {
      status: ServiceStatus
      history: { start: number"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const status_SOURCE: &str = r#"query(async () => {
  "use server"
  return (await bars()).value
}, "status")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const rank: Record<ServiceStatus, number> = { unknown: 0, operational: 1, degraded: 2, outage: 3 }

// The public status page API. It sends no CORS headers, so this runs on the server. Every page's
// footer shows it, so it is reused for a minute and refreshed in the background (lib/edge-cache.ts):
// a render waits at most 300 ms, else the footer shows its usual placeholder bars. The docs' static
// pages read the same bars from /status.json (routes/status.json.ts).
 services: Record<string, ServiceStatus> }[]
    }
    // The first five bars are the latest 3-hour history windows, colored by their worst service;
    // the last bar is the live overall status. The footer shows the most recent 3 to 6.
    return [...data.history.slice(-5).map((entry) => worst(Object.values(entry.services))), data.status]
  },
  fallback: () => undefined,
  marksStandIn: false,
})

function worst(statuses: ServiceStatus[]) {
  return statuses.reduce<ServiceStatus>((result, item) => (rank[item] > rank[result] ? item : result), "unknown")
}"#;
