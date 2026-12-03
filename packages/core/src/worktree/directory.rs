//! Rust counterpart of the TypeScript module `romacode/packages/core/src/worktree/directory.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { AbsolutePath } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct DirectoryUnavailableError {
}

impl DirectoryUnavailableError {
}
pub const canonical_SOURCE: &str = r#"Effect.fnUntraced(function* (fs: FSUtil.Interface, input: AbsolutePath) {
  const resolved = AbsolutePath.make(yield* fs.resolve(input))
  if (!(yield* fs.isDir(resolved))) return yield* new DirectoryUnavailableError({ directory: input })
  return resolved
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
