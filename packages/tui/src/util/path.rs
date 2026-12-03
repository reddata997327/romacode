//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/path.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { realpathSync } from "node:fs"
//   import { win32 } from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn normalizePath(_input: String, _platform: String) {
    // if (platform !== "win32") return input
    //   const resolved = win32.normalize(win32.resolve(input.replaceAll("/", "\\")))
    //   try {
    //     return realpathSync.native(resolved)
    //   } catch {
    //     return resolved
    //   }
}
