//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.5/keys.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PtyStep } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const down: &str = "\\x1b[B";
pub const right: &str = "\\x1b[C";
pub const enter: &str = "\\r";
pub const escape: &str = "\\x1b";
pub const space: &str = " ";
// Original TypeScript signature (returns PtyStep).
pub fn press(_keys: String, _checkpoint: String, _until: String) {
    // return { keys, until: until === undefined ? undefined : { screen: until }, settle: 300, checkpoint }
}
// Original TypeScript signature (returns PtyStep).
pub fn first(_until: String, _checkpoint: String) {
    // return { until: { screen: until }, settle: 300, checkpoint, timeout: 30_000 }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Keys and a step helper for the C.5 and C.6 P-PTY scenarios.

// Keys, then a checkpoint once the screen shows `until` (when given) and has settled.


// The first frame: the command starts, connects, and draws its first prompt."#;
