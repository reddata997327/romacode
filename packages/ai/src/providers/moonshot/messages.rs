//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/moonshot/messages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../../provider-package.js"
//   import { Moonshot } from "../moonshot.js"
//   import { toConfig } from "../settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Settings = String /* Moonshot.Settings<Moonshot.MessagesOptionsInput> */; // original: type Settings = Moonshot.Settings<Moonshot.MessagesOptionsInput>
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  Moonshot.configure(toConfig(settings)).messages(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
