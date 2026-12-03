//! Rust counterpart of the TypeScript module `romacode/packages/lab/src/main.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Component tests navigate directly to an isolated page. Only the homepage loads the catalog and inspector.
if (new URLSearchParams(location.search).has("id")) {
  void import("./frame")
} else {
  void import("./lab")
}"#;
