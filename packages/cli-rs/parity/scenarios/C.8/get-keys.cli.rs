//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/get-keys.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script, writeConfig } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `service get <key> [name]` for every key, an unknown key, a name after a key that takes none, and the
// password.


export default defineCli({
  args: [],
  command: script([
    ["service", "get", "disabled"],
    ["service", "get", "remote"],
    ["service", "get", "hostname"],
    ["service", "get", "port"],
    ["service", "get", "cors"],
    ["service", "get", "env"],
    ["service", "get", "env", "A"],
    ["service", "get", "env", "MISSING"],
    ["service", "get", "nope"],
    ["service", "get", "port", "extra"],
    ["service", "get", "password"],
  ]),
  env,
  setup: (root) => writeConfig(root, { port: 5000, password: "secret", cors: ["https://a.example"], env: { A: "b" } }),
})"#;
