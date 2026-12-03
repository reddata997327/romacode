//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Permission } from "../permission.js"
//   import { optional, PositiveInt } from "../schema.js"
//   import { ConfigModel } from "./model.js"
//   import { ConfigProvider } from "./provider.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Color_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^#[0-9a-fA-F]{6}$/u))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}
