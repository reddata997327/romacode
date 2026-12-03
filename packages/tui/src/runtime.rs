//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/runtime.tsx`.
//!
//! The module is a one-line re-export in the TypeScript source:
//! `export { abbreviateHome } from "./util/path-format"`.
//!
// Original imports (mapped to crate modules):
//   export { abbreviateHome } from "./util/path-format"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub use crate::util::path_format::abbreviate_home as abbreviateHome;
