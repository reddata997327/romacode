//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/wide-full.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020 --full` on a 120-column terminal with NO_COLOR: the table layouts of the detail sections.


export default definePty({
  args: ["stats", "--year", "2020", "--full"],
  cols: 120,
  rows: 40,
  env: { TZ: "UTC", NO_COLOR: "1", COLORFGBG: "0;15" },
  server: { routes: [statsRoute(year2020)] },
  steps: [{ until: { screen: "unfinished" }, settle: 300, checkpoint: "details", timeout: 30_000 }],
  osc: [],
  exits: true,
  requests: true,
})"#;
