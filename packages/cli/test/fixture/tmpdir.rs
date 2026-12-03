//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/fixture/tmpdir.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mkdtemp, rm } from "node:fs/promises"
//   import os from "node:os"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn tmpdir() {
    // const directory = await mkdtemp(path.join(os.tmpdir(), "romacode-cli-test-"))
    //   return {
    //     path: directory,
    //     async [Symbol.asyncDispose]() {
    //       await rm(directory, { recursive: true, force: true })
    //     },
    //   }
}
