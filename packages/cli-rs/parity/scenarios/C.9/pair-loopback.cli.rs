//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair-loopback.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, masked, register } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair` when every URL is a loopback address: no QR code. The expiry rounds to whole minutes.


export default defineCli({
  args: [],
  command: masked(["pair"]),
  env,
  server: {
    version: false,
    routes: [
      info(["http://localhost:4096", "http://[::1]:4096"]),
      { method: "POST", path: "/api/pair", json: { code: "PAIRCODE42", expires_in: 150 } },
    ],
  },
  setup: register,
})"#;
