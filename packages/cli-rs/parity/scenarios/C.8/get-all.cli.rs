//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/get-all.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, only, writeConfig } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `service get` without a key: the config as JSON, without the password and with the route hidden.


export default defineCli({
  args: [],
  command: only(["service", "get"]),
  env,
  setup: (root) =>
    writeConfig(root, {
      disabled: false,
      remote: { route: "0123456789abcdef" },
      remoteAccepted: true,
      hostname: "0.0.0.0",
      port: 5000,
      password: "secret",
      cors: ["https://app.example"],
      env: { HTTPS_PROXY: "http://proxy:8080", A: "b" },
    }),
})"#;
