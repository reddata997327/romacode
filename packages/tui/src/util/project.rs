//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/project.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn projectName(_project: String /* { canonical: string; name?: string } */, _fallback_____: String) {
    // const canonical = project?.canonical ?? fallback
    //   if (canonical === "/") return fallback ? path.basename(fallback) : undefined
    //   return project?.name || path.basename(canonical)
}
