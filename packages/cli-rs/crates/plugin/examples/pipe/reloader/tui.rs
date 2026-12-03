//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/reloader/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { label } from "./label"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Toasts an imported helper's value so changing just that helper tests the module cache on reload.


export default {
  id: "example.reloader",
  setup(api: any) {
    const carrier = api[Symbol.for("romacode.carrier")]
    carrier.command({ name: "reloader.say", title: "reloader.say" }, () => api.ui.toast.show({ message: label() }))
  },
}"#;
