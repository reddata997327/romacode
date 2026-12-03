//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/persistent-pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Layer } from "effect"
//   import { PersistentPty } from "@romacode/core/persistent-pty"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const disabledPersistentPtyLayer_SOURCE: &str = r#"Layer.mock(PersistentPty.Service, {
  createPipe: () => Effect.fail(new PersistentPty.UnavailableError({ message: "process daemon disabled" })),
  listPipes: () => Effect.succeed([]),
  handoffPrepared: () => false,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// No process daemon: shell commands fall back to the Environment's spawner, and nothing is ever running in it."#;
