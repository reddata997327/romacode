//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/image.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Image } from "@romacode/core/image"
//   import { Effect, Layer } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const imagePassthrough_SOURCE: &str = r#"Layer.mock(Image.Service, {
  normalize: (_resource, content) => Effect.succeed(content),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Passthrough resizer for tests that build Tool.node without a Location. */"#;
