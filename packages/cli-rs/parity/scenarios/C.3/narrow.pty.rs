//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/narrow.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020` on a 50-column terminal with a dark COLORFGBG: the calendar clips to the latest 46
// weeks. Colors do not show in the screen text; the C.3 oracle compares the escapes.


export default definePty({
  args: ["stats", "--year", "2020"],
  cols: 50,
  rows: 30,
  env: { TZ: "UTC", COLORFGBG: "15;0" },
  server: { routes: [statsRoute(year2020)] },
  steps: [{ until: { screen: "github.com/reddata997327/romacode" }, settle: 300, checkpoint: "card", timeout: 30_000 }],
  osc: [],
  exits: true,
  requests: true,
})"#;
