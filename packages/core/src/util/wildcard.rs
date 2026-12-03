//! Rust counterpart of the TypeScript module `romacode/packages/core/src/util/wildcard.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn match(_input: String, _pattern: String, _ignoreCase___process_platform______win32_: String) {
    // const normalized = input.replaceAll("\\", "/")
    //   let escaped = pattern
    //     .replaceAll("\\", "/")
    //     .replace(/[.+^${}()|[\]\\]/g, "\\$&")
    //     .replace(/\* /g, ".*")
    //     .replace(/\?/g, ".")
    //
    //   if (escaped.endsWith(" .*")) escaped = escaped.slice(0, -3) + "( .*)?"
    //
    //   return new RegExp("^" + escaped + "$", ignoreCase ? "si" : "s").test(normalized)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Windows matches without case by default; `ignoreCase` overrides that per call (e.g. macOS file rules, or Linux sandboxes on Windows). */"#;
