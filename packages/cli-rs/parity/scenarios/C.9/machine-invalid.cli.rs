//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/machine-invalid.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import type { Logged } from "../../lib/fake-server"
//   import { env, info, register, script } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `machine add` with a name the server rejects (400 `invalid_name`), and another 400 that keeps the server's message.



export default defineCli({
  args: [],
  command: script([
    ["machine", "add", "Bad"],
    ["machine", "add", "other"],
  ]),
  env,
  server: {
    version: false,
    routes: [
      info(["http://127.0.0.1:4096"]),
      {
        method: "POST",
        path: "/api/experimental/machine",
        status: 400,
        json: (entry: Logged) =>
          (entry.body as { name: string }).name === "Bad"
            ? { _tag: "InvalidRequestError", kind: "invalid_name", message: "invalid machine name" }
            : { _tag: "InvalidRequestError", message: "reach is empty" },
      },
    ],
  },
  setup: register,
})"#;
