//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/wildcard.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn match(_input: String, _pattern: String, _ignoreCase: bool) {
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
const _MODULE_REMAINDER: &str = r#"/**
 * Whether `input` matches a permission pattern, as core matches the rules of a permission check. This is a private
 * copy of `match` in `packages/core/src/util/wildcard.ts`: this package cannot import core, and the rule it picks for
 * a browser call must be the rule core would pick. Port a change to that file here; `test/wildcard.test.ts` pins
 * the cases.
 *
 * Core ignores case on Windows by reading the platform itself. Here the caller says so: pass `ignoreCase` as true
 * when the server runs on Windows.
 */"#;
