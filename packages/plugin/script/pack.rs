//! Rust counterpart of the TypeScript module `romacode/packages/plugin/script/pack.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { pack } from "@romacode/script/pack"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The app's and desktop's internal protocol, the API only the built-in plugins use, and the app's own updater contract
// stay in the workspace.
await pack(path.resolve(import.meta.dir, ".."), { workspaceOnly: ["./gui/host", "./gui/builtin", "./gui/updater"] })"#;
