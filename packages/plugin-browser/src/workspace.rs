//! Rust counterpart of the TypeScript module `romacode/packages/plugin-browser/src/workspace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { realpath } from "node:fs/promises"
//   import { isAbsolute, relative, sep } from "node:path"
//   import { pathToFileURL } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn workspaceTarget(_file: String, _roots: Vec<String /* readonly string */>) {
    // const candidates = roots.filter((root) => {
    //     const child = relative(root, file)
    //     return child !== ".." && !child.startsWith(`..${sep}`) && !isAbsolute(child)
    //   })
    //   if (!candidates.length) return
    //   const [target, directories] = await Promise.all([realpath(file), Promise.all(candidates.map((root) => realpath(root)))])
    //   const href = pathToFileURL(target).href
    //   return directories.some((root) => {
    //     const base = pathToFileURL(root).href
    //     return href === base || href.startsWith(`${base.replace(/\/$/, "")}/`)
    //   }) ? target : undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Both the name and its resolved target must be within the same workspace. Compare physical names exactly,
 * even on Windows: individual NTFS directories can be case sensitive. */"#;
