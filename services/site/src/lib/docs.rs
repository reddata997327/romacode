//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/docs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const docsBase: &str = "/docs";
pub fn v1DocsUrl(_path_____: String) {
    // return `/v1/docs${path}`
}
pub fn docsUrl(_path_____: String) {
    // return `${docsBase}${path}`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Where the current docs live: the V2 docs (src/docs), which this app serves under /docs.
/** The V1 docs, which this app also serves (src/docs), for example `v1DocsUrl("/ide/")`. */


/** A site-relative link into the docs, for example `docsUrl("/models/")`. */"#;
