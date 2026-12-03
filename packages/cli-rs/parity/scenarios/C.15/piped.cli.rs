//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/piped.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug paths --wizard` with keys from a pipe: the first prompt takes "y" and loses the rest of the chunk, as
// each Effect prompt reads from a queue of its own; the next prompt meets the end of input and the wizard is
// cancelled with exit 0. stdout keeps every cursor movement and erase, without colors.

export default defineCli({ args: ["debug", "paths", "--wizard"], stdin: "y\x1b[B\r" })"#;
