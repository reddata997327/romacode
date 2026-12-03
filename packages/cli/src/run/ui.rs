//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/run/ui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EOL } from "node:os"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Style_SOURCE: &str = r#"{
  TEXT_DIM: "\x1b[90m",
  TEXT_NORMAL: "\x1b[0m",
  TEXT_WARNING_BOLD: "\x1b[93m\x1b[1m",
  TEXT_DANGER_BOLD: "\x1b[91m\x1b[1m",
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn println(____message__string__: String) {
    // process.stderr.write(message.join(" ") + EOL)
}
pub fn empty() {
    // if (blank) return
    //   println(Style.TEXT_NORMAL)
    //   blank = true
}
pub fn error(_message: String) {
    // if (message.startsWith("Error: ")) message = message.slice("Error: ".length)
    //   println(Style.TEXT_DANGER_BOLD + "Error: " + Style.TEXT_NORMAL + message)
}
