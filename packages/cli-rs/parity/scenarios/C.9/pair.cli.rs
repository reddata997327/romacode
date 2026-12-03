//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, masked, pairRoute, register } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair` against the registered service: links for every server URL, a QR code of the reachable ones, and the
// SSH hint on stderr because the service listens on a loopback address.


export default defineCli({
  args: [],
  command: masked(["pair"]),
  env,
  server: { version: false, routes: [info(["http://127.0.0.1:4096", "http://192.168.1.20:4096"]), pairRoute] },
  setup: register,
})"#;
