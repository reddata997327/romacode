//! Rust counterpart of the TypeScript module `romacode/packages/client/src/service-version.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DiscoverOptions } from "./service.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn matchesVersion(_version: String, _options: DiscoverOptions) {
    // if (options.version === undefined) return true
    //   if (version === undefined) return false
    //   if (typeof options.version === "function") return options.version(version)
    //   return version === options.version
}
