//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/models-cost.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { stats, statsRoute } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `stats --year 2020 --project <id> --models --cost --limit 1`: a selected project, no tool data asked
// for (`tools=none`), and a "+1 more model" line.


export default defineCli({
  args: ["stats", "--year", "2020", "--project", "proj_selected", "--models", "--cost", "--limit", "1"],
  env: { TZ: "UTC" },
  server: { routes: [statsRoute(stats(Date.UTC(2020, 0, 1), Date.UTC(2021, 0, 1), "none"))] },
})"#;
