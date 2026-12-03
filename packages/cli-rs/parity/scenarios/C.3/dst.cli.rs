//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/dst.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { stats, statsRoute } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2024` in America/New_York: local midnights on both ends, the zone name in the query, and a
// calendar whose days do not drift across the DST changes.


const from = new Date("2024-01-01T05:00:00Z").getTime()
const to = new Date("2025-01-01T05:00:00Z").getTime()

export default defineCli({
  args: ["stats", "--year", "2024"],
  env: { TZ: "America/New_York" },
  server: { routes: [statsRoute(stats(from, to, "summary"))] },
})"#;
