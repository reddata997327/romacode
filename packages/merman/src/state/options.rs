//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { BorderStyle } from "@opentui/core"
//   import type { StateDiagramArrowHeadStyle } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_STATE_DIAGRAM_MIN_STATE_GAP: i64 = 5;
pub const DEFAULT_STATE_BORDER_STYLE_SOURCE: &str = r#""rounded" satisfies BorderStyle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DEFAULT_STATE_ARROW_HEAD_STYLE_SOURCE: &str = r#""filled" satisfies StateDiagramArrowHeadStyle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns number).
pub fn normalizeStateMinStateGap(_value: f64) {
    // if (value === undefined || !Number.isFinite(value)) return DEFAULT_STATE_DIAGRAM_MIN_STATE_GAP
    //   return Math.max(1, Math.trunc(value))
}
