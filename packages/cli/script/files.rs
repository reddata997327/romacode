//! Rust counterpart of the TypeScript module `romacode/packages/cli/script/files.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { readdir } from "node:fs/promises"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original, returns Promise<string[]>).
pub fn collectFiles(_root: String, _current___root: String) {
    // return (
    //     await Promise.all(
    //       (await readdir(current, { withFileTypes: true })).map(async (entry) => {
    //         const target = path.join(current, entry.name)
    //         return entry.isDirectory() ? collectFiles(root, target) : [path.relative(root, target)]
    //       }),
    //     )
    //   ).flat()
}
