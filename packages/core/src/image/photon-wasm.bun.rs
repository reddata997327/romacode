//! Rust counterpart of the TypeScript module `romacode/packages/core/src/image/photon-wasm.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import photonWasm from "@silvia-odwyer/photon-node/photon_rs_bg.wasm" with { type: "file" }

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// vendored from @silvia-odwyer/photon-node@0.3.4 patch
/// Bun embeds this static file import when compiling the CLI; the embedded
/// path is what `PhotonNormalize.load()` publishes to
/// `__ROMACODE_PHOTON_WASM_PATH`, which the patched glue then prefers over
/// its package-bundled artifact.
fn embeddedPhotonWasmPath() -> &'static str {
    "@silvia-odwyer/photon-node/photon_rs_bg.wasm"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// @ts-ignore Bun embeds static file imports when compiling the CLI.
import photonWasm from "@silvia-odwyer/photon-node/photon_rs_bg.wasm" with { type: "file" }

export default photonWasm"#;
