//! Rust counterpart of the TypeScript module `romacode/packages/core/src/image/photon-wasm.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createRequire } from "node:module"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Supplies the artifact path the patched glue loads in a Node runtime: the
/// explicit `ROMACODE_PHOTON_WASM_PATH` environment override, else the
/// package's `photon_rs_bg.wasm` (resolved through `createRequire` at
/// runtime). `PhotonNormalize.load()` publishes this to
/// `__ROMACODE_PHOTON_WASM_PATH`, which the patched glue prefers over its
/// bundled copy.
fn defaultPhotonWasmPath() -> Option<String> {
    match std::env::var("ROMACODE_PHOTON_WASM_PATH") {
        Ok(path) if !path.is_empty() => Some(path),
        _ => Some("@silvia-odwyer/photon-node/photon_rs_bg.wasm".to_string()),
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default process.env.ROMACODE_PHOTON_WASM_PATH ??
  createRequire(import.meta.url).resolve("@silvia-odwyer/photon-node/photon_rs_bg.wasm")"#;
