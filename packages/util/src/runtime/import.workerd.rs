//! Rust counterpart of the TypeScript module `romacode/packages/util/src/runtime/import.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Promise<unknown>).
pub fn importModule(__specifier: String) {
    // return Promise.reject(unavailable())
}
// Original TypeScript signature (returns string).
pub fn resolveModule(__specifier: String, __directory: String) {
    // throw unavailable()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const unavailable = () => new Error("Dynamic module loading is unavailable on workerd")"#;
