//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/narrow-full.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020 --full --limit 2` on a 60-column terminal: the compact detail layouts and the
// "+N more" lines.


export default definePty({
  args: ["stats", "--year", "2020", "--full", "--limit", "2"],
  cols: 60,
  rows: 40,
  env: { TZ: "UTC" },
  server: { routes: [statsRoute(year2020)] },
  steps: [{ until: { screen: "more tools" }, settle: 300, checkpoint: "details", timeout: 30_000 }],
  osc: [],
  exits: true,
  requests: true,
})"#;
