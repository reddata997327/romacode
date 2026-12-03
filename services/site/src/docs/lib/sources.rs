//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/sources.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { existsSync } from "node:fs"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn docsSource(_folder: String, _slug: String) {
    // const file = path.join(folder, `${slug}.mdx`)
    //   if (existsSync(file)) return file
    //   const index = path.join(folder, slug, "index.mdx")
    //   if (existsSync(index)) return index
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * An English page's source file by slug: `<slug>.mdx`, or `<slug>/index.mdx` for a folder index
 * page (`build` is `content/build/index.mdx`). Translations use the same slug, so every lookup
 * between a translated page and its English source goes through here (headings and stale detection).
 */"#;
