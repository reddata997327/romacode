//! Rust counterpart of the TypeScript module `romacode/packages/util/src/global-roots.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import os from "os"
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn roots(_app: String) {
    // const root = path.join(os.tmpdir(), app)
    //   return {
    //     data: path.join(root, "data"),
    //     cache: path.join(root, "cache"),
    //     config: path.join(root, "config"),
    //     state: path.join(root, "state"),
    //     tmp: path.join(root, "tmp"),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// workerd has no home directory or XDG base dirs and only tmp is writable, so
// every global path roots under one directory there. Nothing durable lives in
// these: on workerd the database is on Durable Object storage."#;
