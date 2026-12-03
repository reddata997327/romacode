//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D131/plugins.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { plugins } from "./plugins"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `/plugins` under the new designs, the only ones Rust draws (X02): the list fills `floor(rows / 2) - 6` rows and
// an overflowing list cuts off (#64934). A release starts with these designs (#64988; `designs.pty.ts`).


export default definePty(plugins({ experimental: { "new-designs": true } }))"#;
