//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/og/modules.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Modules the OG Worker imports that script/build-og-worker.ts writes next to its bundle: compiled Wasm and binary
// font data.
declare module "*.wasm" {
  const module: WebAssembly.Module
  export default module
}

declare module "*.bin" {
  const data: ArrayBuffer
  export default data
}"#;
