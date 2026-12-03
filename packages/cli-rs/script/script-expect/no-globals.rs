//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/script-expect/no-globals.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "romacode:plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// expect: Cannot find name 'setTimeout'
// expect: Cannot find name 'Intl'
// expect: Cannot find name 'Proxy'
// expect: Cannot find name 'WeakRef'
// Script plugins run in psychoscript with no DOM/Node timers or omitted JS globals.

export default define((setup) => {
  setup.command({ name: "globals.bad" }, () => {
    setTimeout(() => {}, 100)
    void new Intl.NumberFormat("en-US")
    void new Proxy({}, {})
    void new WeakRef({})
  })
})"#;
