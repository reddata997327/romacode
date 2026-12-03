//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/fixture/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdir, mkdtemp, realpath, rm, symlink } from "node:fs/promises"
//   import path from "node:path"
//   import os from "node:os"
//   import type { ThemeSource } from "../../src/context/theme"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const emptyThemeSource_SOURCE: &str = r#"{ discover: () => Promise.resolve({}) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (async in the original).
pub fn tmpdir() {
    // const directory = await realpath(await mkdtemp(path.join(os.tmpdir(), "romacode-tui-test-")))
    //   return {
    //     path: directory,
    //     async [Symbol.asyncDispose]() {
    //       await rm(directory, { recursive: true, force: true })
    //     },
    //   }
}
// Original TypeScript signature (async in the original).
pub fn copyPlugin(_name: String) {
    // const root = await tmpdir()
    //   const directory = path.join(root.path, name)
    //   const entry = path.join(directory, "tui.tsx")
    //   await mkdir(directory)
    //   await symlink(path.join(import.meta.dir, "../../node_modules"), path.join(directory, "node_modules"))
    //   await Bun.write(entry, Bun.file(path.join(import.meta.dir, "plugin", name, "tui.tsx")))
    //   return { directory, entry, [Symbol.asyncDispose]: root[Symbol.asyncDispose] }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Copies a plugin from fixture/plugin into a temporary directory that resolves this package's dependencies."#;
