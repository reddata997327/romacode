//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    pub name: String,
    pub version: String,
    pub channel: String,
}
