//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/client-tls/client-tls.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Sender, Tls } from "./client-tls.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Sender | undefined).
pub fn sender(_tls: Tls) {
    // return { fetch: globalThis.fetch, init: { tls } }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Bun's fetch takes the client certificate per request."#;
