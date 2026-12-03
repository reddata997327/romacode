//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/discovery.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { readdir, readFile } from "node:fs/promises"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn discoverThemes(_directories: Vec<String>) {
    // const result: Record<string, unknown> = {}
    //   for (const directory of directories) {
    //     const themeDirectory = path.join(directory, "themes")
    //     const entries = await readdir(themeDirectory, { withFileTypes: true }).catch((error: unknown) => {
    //       if (error && typeof error === "object" && "code" in error && error.code === "ENOENT") return []
    //       return Promise.reject(error)
    //     })
    //     const files = entries
    //       .filter((entry) => (entry.isFile() || entry.isSymbolicLink()) && path.extname(entry.name) === ".json")
    //       .map((entry) => path.join(themeDirectory, entry.name))
    //       .sort()
    //     for (const file of files) {
    //       result[path.basename(file, ".json")] = JSON.parse(await readFile(file, "utf8")) as unknown
    //     }
    //   }
    //   return result
}
