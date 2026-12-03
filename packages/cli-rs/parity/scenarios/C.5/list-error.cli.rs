//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.5/list-error.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { sink } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `auth list` when the server fails: the bare message, exit 1.
export default defineCli({
  args: ["auth", "list"],
  env: sink,
  server: {
    routes: [
      {
        path: "/api/model/default",
        status: 503,
        json: { _tag: "ServiceUnavailableError", message: "The location is restarting" },
      },
    ],
  },
})"#;
