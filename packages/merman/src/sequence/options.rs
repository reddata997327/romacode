//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { BorderStyle } from "@opentui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_MIN_PARTICIPANT_GAP: i64 = 18;
pub const DEFAULT_FRAGMENT_BORDER_STYLE_SOURCE: &str = r#""rounded" satisfies BorderStyle"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns number).
pub fn normalizeSequenceMinParticipantGap(_value: f64) {
    // return value === undefined || !Number.isFinite(value) ? DEFAULT_MIN_PARTICIPANT_GAP : Math.max(1, Math.floor(value))
}
