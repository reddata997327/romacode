//! Rust counterpart of the TypeScript module `romacode/packages/cli/dev/host.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Effect, Fiber, FileSystem } from "effect"
//   import type { TuiInput } from "@romacode/tui"
//   import type { Global } from "@romacode/util/global"
//   import type { Route } from "../../tui/src/context/route"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Run = String /* (input: TuiInput) => Effect.Effect<void, unknown, Global.Service | FileSystem.FileSystem> */; // original: type Run = (input: TuiInput) => Effect.Effect<void, unknown, Global.Service | FileSystem.FileSystem>
pub const host_SOURCE: &str = r#"> Promise<void>
  stop?: () => Promise<void>
  reset?: () => void
  recover?: () => boolean
  settle?: () => void
  route?: Route
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
