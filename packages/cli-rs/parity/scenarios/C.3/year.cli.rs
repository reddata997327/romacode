//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/year.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020`: a past calendar year, so the range is fixed (TZ=UTC). Not a terminal: no color and
// the 80-column default. The summary asks for tool totals only.


export default defineCli({
  args: ["stats", "--year", "2020"],
  env: { TZ: "UTC", COLORFGBG: "15;0" },
  server: { routes: [statsRoute(year2020)] },
})"#;
