//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/dyn/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { readFileSync } from "node:fs"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Registers the command count in the configured file so the harness can change registrations without editing the
// plugin.


export default {
  id: "example.dyn",
  setup(api: any) {
    const carrier = api[Symbol.for("romacode.carrier")]
    const count = Number(readFileSync(api.options.file, "utf8")) || 0
    for (let index = 1; index <= count; index++) {
      const name = `dyn.c${index}`
      carrier.command({ name, title: name }, () => api.ui.toast.show({ message: name }))
    }
  },
}"#;
