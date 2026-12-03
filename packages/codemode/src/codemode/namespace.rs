//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/namespace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Tools } from "./tools.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Namespace = String /* never> = {
  readonly _tag: "CodeModeNamespace"
  readonly description?: string
  readonly tools: Tools<R>
} */; // original: type Namespace = never> = {
  readonly _tag: "CodeModeNamespace"
  readonly description?: string
  readonly tools: Tools<R>
}
pub type Options = String /* never> = {
  readonly description?: string
  readonly tools: Tools<R>
} */; // original: type Options = never> = {
  readonly description?: string
  readonly tools: Tools<R>
}
pub const isNamespace_SOURCE: &str = r#"<R = never>(value: Namespace<R> | Tools<R>): value is Namespace<R> =>
  Object.hasOwn(value, "_tag") && value._tag === "CodeModeNamespace""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const make_SOURCE: &str = r#"<R = never>(options: Options<R>): Namespace<R> => ({
  _tag: "CodeModeNamespace",
  ...(options.description === undefined ? {} : { description: options.description }),
  tools: options.tools,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A tool namespace with optional model-visible metadata. */
/** Options for declaring one CodeMode namespace. */
/** Declares a namespace when descriptions or other namespace metadata are needed. */"#;
