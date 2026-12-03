//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/v1-config/layout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Layout_SOURCE: &str = r#"Schema.Literals(["auto", "stretch"]).annotate({ identifier: "LayoutConfig" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Layout = String /* Schema.Schema.Type<typeof Layout> */; // original: type Layout = Schema.Schema.Type<typeof Layout>
