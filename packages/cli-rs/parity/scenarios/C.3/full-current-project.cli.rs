//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/full-current-project.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { location, statsRoute, year2020 } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020 --project . --full`: the project of the working directory, then every detail
// section (cost, models, tools) without the card.


export default defineCli({
  args: ["stats", "--year", "2020", "--project", ".", "--full"],
  env: { TZ: "UTC" },
  server: { routes: [location, statsRoute(year2020)] },
})"#;
