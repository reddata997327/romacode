//! Rust counterpart of the TypeScript module `romacode/packages/util/src/runtime/import.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { pathToFileURL } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn importModule(_specifier: String) {
    // return import(specifier) as Promise<unknown>
}
pub fn resolveModule(_specifier: String, _directory: String) {
    // const resolved = Bun.resolveSync(specifier, directory)
    //   return resolved.startsWith("node:") ? resolved : pathToFileURL(resolved).href
}
