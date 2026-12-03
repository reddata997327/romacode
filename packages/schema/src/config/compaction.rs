//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/compaction.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { NonNegativeInt, optional } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Keep {
}

impl Keep {
}
pub const Percent_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^([1-9]\d?(\.\d+)?)%$/u)).annotate({
  identifier: "Config.Compaction.Percent",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Percent = String /* typeof Percent.Type */; // original: type Percent = typeof Percent.Type
#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

/** A share of the model's window such as "20%" or "12.5%", from 1% up to but not including 100%. */
) {}"#;
