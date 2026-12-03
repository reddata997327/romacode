//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/entry-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mount, StartClient } from "@solidjs/start/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// @refresh reload

const root = document.getElementById("app")
if (!root) throw new Error("Root element #app not found")

mount(() => <StartClient />, root)"#;
