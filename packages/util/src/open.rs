//! Rust counterpart of the TypeScript module `romacode/packages/util/src/open.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import open from "open"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn openUrl(_input: String) {
    // const url = URL.canParse(input) ? new URL(input) : undefined
    //   if (!url || (url.protocol !== "http:" && url.protocol !== "https:"))
    //     return Promise.reject(new Error(`Only http and https links can be opened in the browser: ${input}`))
    //   return open(url.href)
}
pub fn openPath(_path: String) {
    // return open(path)
}
