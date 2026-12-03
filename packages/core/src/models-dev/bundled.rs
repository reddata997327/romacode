//! Rust counterpart of the TypeScript module `romacode/packages/core/src/models-dev/bundled.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import snapshotText from "./snapshot.txt" with { type: "text" }
//   import type { CompiledSnapshot } from "../models-dev.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const bundled_SOURCE: &str = r#"snapshotText"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Development and tests decode the committed raw snapshot directly. Production
// builds replace this module with a pre-normalized, gzipped payload so
// `snapshot.txt` is omitted from the bundle and boot skips normalization."#;
