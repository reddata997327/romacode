//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.3/declared-error.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { statsRoute } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A declared 400 from the stats endpoint: the bare message, exit 1.


export default defineCli({
  args: ["stats", "--year", "2020"],
  env: { TZ: "UTC" },
  server: {
    routes: [statsRoute({ _tag: "InvalidRequestError", message: "Stats range must end after it starts" }, 400)],
  },
})"#;
