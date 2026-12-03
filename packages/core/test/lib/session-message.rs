//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/session-message.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const user_SOURCE: &str = r#"<Text>(text: Text) => ({ type: "user" as const, text })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const text_SOURCE: &str = r#"<Text>(text: Text) => ({ type: "text" as const, text })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reasoning_SOURCE: &str = r#"<Text>(text: Text) => ({ type: "reasoning" as const, text })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const assistant_SOURCE: &str = r#"<const Fields extends object, Content>(fields: Fields, content: Content) => ({
  ...fields,
  type: "assistant" as const,
  content,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const completedTool_SOURCE: &str = r#"<Identity extends object, Fields extends object>(identity: Identity, fields: Fields) => ({
  ...identity,
  type: "tool" as const,
  state: { ...fields, status: "completed" as const },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const failedTool_SOURCE: &str = r#"<Identity extends object, Fields extends object>(identity: Identity, fields: Fields) => ({
  ...identity,
  type: "tool" as const,
  state: { ...fields, status: "error" as const },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Partial expected values, not input fixtures. Keep each assertion's matcher and fields explicit."#;
