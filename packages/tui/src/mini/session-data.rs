//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/session-data.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FooterView, MiniFormRequest, MiniPermissionRequest } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns FooterView).
pub fn pickBlockerView(_input: String /* { permission?: MiniPermissionRequest; form?: MiniFormRequest } */) {
    // if (input.permission) return { type: "permission", request: input.permission }
    //   if (input.form) return { type: "form", request: input.form }
    //   return { type: "prompt" }
}
pub fn blockerStatus(_view: FooterView) {
    // if (view.type === "permission") return "awaiting permission"
    //   if (view.type === "form") return "awaiting form"
    //   return ""
}
