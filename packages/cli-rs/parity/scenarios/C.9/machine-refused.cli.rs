//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/machine-refused.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, register, script } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The server's refusals, each with what to do: machines turned off (403) and a machine that is already paired (409).


export default defineCli({
  args: [],
  command: script([
    ["machine", "list"],
    ["machine", "add", "gpu"],
  ]),
  env,
  server: {
    version: false,
    routes: [
      info([]),
      {
        path: "/api/experimental/machine",
        status: 403,
        json: { _tag: "ForbiddenError", message: "Machines are disabled" },
      },
      {
        method: "POST",
        path: "/api/experimental/machine",
        status: 409,
        json: { _tag: "ConflictError", resource: "gpu", message: "Machine gpu is already paired" },
      },
    ],
  },
  setup: register,
})"#;
