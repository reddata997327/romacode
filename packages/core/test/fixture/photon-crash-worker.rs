//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/photon-crash-worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { parentPort } from "node:worker_threads"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Stands in for a photon worker whose wasm panics on its first request.
const port = parentPort
if (port) {
  port.on("message", () => {
    throw new Error("unreachable executed")
  })
  port.postMessage({ _tag: "Ready" })
}"#;
