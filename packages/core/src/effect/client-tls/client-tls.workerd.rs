//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/client-tls/client-tls.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Sender, Tls } from "./client-tls.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Sender | undefined).
pub fn sender(__tls: Tls) {
    // return undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Workers' fetch can't present a client certificate. Embedders use an mTLS certificate binding's fetch instead."#;
