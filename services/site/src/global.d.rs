//! Rust counterpart of the TypeScript module `romacode/services/site/src/global.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/// <reference types="@solidjs/start/env" />

// The static pages' script, from its own build (script/static-client.ts); null in development.
declare module "virtual:static-client" {
  const script: string | null
  export default script
}"#;
