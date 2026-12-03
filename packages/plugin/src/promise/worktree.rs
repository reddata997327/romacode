//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WorktreeApi } from "@romacode/client/promise/api"
//   import type { WorktreeCreateInput, WorktreeEntry, WorktreeRemoveInput, WorktreeResult } from "../worktree.js"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeDefinition {
    pub id: String,
    pub create: String /* (input: WorktreeCreateInput, context: { readonly signal: AbortSignal }) => Promise<WorktreeResult> */,
    pub remove: String /* (input: WorktreeRemoveInput, context: { readonly signal: AbortSignal }) => Promise<void> */,
    pub list: String /* ( */,
    pub sourceDirectory: String /* string, */,
    pub context: String /* { readonly signal: AbortSignal }, */,
}
pub type WorktreeEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeDomain {
    pub transform: String /* Transform<WorktreeEditor> */,
    pub reload: String /* () => Promise<void> */,
}
