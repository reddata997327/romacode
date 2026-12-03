//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeCreateInput {
    pub sourceDirectory: String,
    pub directory: String,
    pub branch: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeRemoveInput {
    pub directory: String,
    pub force: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeResult {
    pub directory: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeEntry {
    pub type: String /* "root" | "worktree" */,
}
