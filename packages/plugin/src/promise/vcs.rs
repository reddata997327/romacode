//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/vcs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { VcsApi } from "@romacode/client/promise/api"
//   import type { FileDiff } from "@romacode/schema/file-diff"
//   import type { Vcs } from "@romacode/schema/vcs"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsScope {
    pub directory: String,
    pub worktree: String,
    pub canonical: String,
    pub store: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsBranchesInput {
    pub search: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsDiffInput {
    pub mode: String /* Vcs.Mode */,
    pub base: Option<String>,
    pub context: f64,
    pub maxOutputBytes: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsDefinition {
    pub id: String,
    pub name: String,
    pub init: Option<String /* (input: VcsScope, context: { readonly signal: AbortSignal }) => Promise<void> */>,
    pub info: String /* (input: VcsScope, context: { readonly signal: AbortSignal }) => Promise<Vcs.Info> */,
    pub base: Option<String /* (input: VcsScope, context: { readonly signal: AbortSignal }) => Promise<Vcs.Base | null> */>,
    pub branches: String /* (input: VcsBranchesInput, context: { readonly signal: AbortSignal }) => Promise<Vcs.BranchList> */,
    pub status: String /* (input: VcsScope, context: { readonly signal: AbortSignal }) => Promise<readonly Vcs.FileStatus[]> */,
    pub diff: String /* (input: VcsDiffInput, context: { readonly signal: AbortSignal }) => Promise<readonly FileDiff.Info[]> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsDomain {
    pub transform: String /* Transform<VcsEditor> */,
    pub reload: String /* () => Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsEditor {
    pub default: String /* { */,
}
