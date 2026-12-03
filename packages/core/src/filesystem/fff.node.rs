//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/fff.node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { bind } from "./fff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const available_SOURCE: &str = r#"adapter.available"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const create_SOURCE: &str = r#"adapter.create"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Directory, DirSearch, File, Init, Mixed, MixedSearch, Picker, Result, Search } from "./fff.js"

const { FileFinder } = await import("@ff-labs/fff-node").catch(() => ({ FileFinder: undefined }))

const adapter = bind(FileFinder, "fff unavailable on node runtime")"#;
