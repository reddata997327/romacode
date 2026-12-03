//! Rust counterpart of the TypeScript module `romacode/packages/core/src/pty/pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Disp = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Exit {
    pub exitCode: f64,
    pub signal: Option<String /* number | string */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Opts {
    pub name: String,
    pub cols: Option<f64>,
    pub rows: Option<f64>,
    pub cwd: Option<String>,
    pub env: Option<String /* Record<string, string> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Proc {
    pub pid: f64,
}
