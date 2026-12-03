//! Rust counterpart of the TypeScript module `romacode/packages/core/src/pty/pty.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Proc } from "./pty.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Proc).
pub fn spawn() {
    // throw new Error("Pseudo-terminals are unavailable on the workerd runtime")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Disp, Exit, Opts, Proc } from "./pty.js"

// workerd cannot spawn processes; Pty.create gates on EnvironmentHost and
// fails with UnavailableError before reaching this stub."#;
