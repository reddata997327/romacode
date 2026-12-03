//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/fff.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Result = String /* { ok: true */; // original: type Result = { ok: true
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Init {
    pub basePath: String,
    pub aiMode: Option<bool>,
    pub disableMmapCache: Option<bool>,
    pub disableContentIndexing: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchOptions {
    pub currentFile: Option<String>,
    pub pageIndex: Option<f64>,
    pub pageSize: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct File {
    pub relativePath: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Directory {
    pub relativePath: String,
}
pub type Mixed = String /* { type: "file" */; // original: type Mixed = { type: "file"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Score {
    pub total: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Search {
    pub items: Vec<File>,
    pub scores: Vec<Score>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DirSearch {
    pub items: Vec<Directory>,
    pub scores: Vec<Score>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MixedSearch {
    pub items: Vec<Mixed>,
    pub scores: Vec<Score>,
}
pub type Picker = String; // original interface had only unsupported members
pub type Backend = String; // original interface had only unsupported members
pub fn bind(_backend: Backend, _unavailable____fff_unavailable_: String) {
    // return {
    //     available: () => backend?.isAvailable() ?? false,
    //     create: (options: Init): Result<Picker> =>
    //       backend?.create(options) ?? {
    //         ok: false,
    //         error: unavailable,
    //       },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"value: T } | { ok: false; error: string }









 item: File } | { type: "directory"; item: Directory }"#;
