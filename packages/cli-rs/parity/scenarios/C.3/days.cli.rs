//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/days.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --days 7`: the label, and a range from local midnight six days ago to now. Both ends move with
// the clock, so they are masked; the Rust unit test `ranges_follow_stats_range` checks the values.


export default defineCli({
  args: ["stats", "--days", "7"],
  env: { TZ: "UTC" },
  masks: [
    // Local midnight six days ago.
    { pattern: /from=\d+/, replacement: "from=<masked>" },
    // The range ends at the current time.
    { pattern: /to=\d+/, replacement: "to=<masked>" },
  ],
  server: { routes: [statsRoute(year2020)] },
})"#;
