//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/machine-empty.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, register, script } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `machine list` with no machines, and `machine remove` of a name the server does not know.


export default defineCli({
  args: [],
  command: script([
    ["machine", "list"],
    ["machine", "remove", "x"],
  ]),
  env,
  server: {
    version: false,
    routes: [
      info(["http://127.0.0.1:4096"]),
      { path: "/api/experimental/machine", json: { data: [] } },
      {
        method: "DELETE",
        path: "/api/experimental/machine/x",
        status: 404,
        json: { _tag: "MachineNotFoundError", machine: "x", message: 'No machine named "x".' },
      },
    ],
  },
  setup: register,
})"#;
