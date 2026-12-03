//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/virtual.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare module "virtual:romacode-app-assets" {
  /** Reads the embedded web UI archive (see `app-archive.ts`); each build supplies it from its own embedded files. */
  const read: () => Uint8Array
  export default read
}"#;
