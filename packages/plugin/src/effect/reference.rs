//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/reference.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ReferenceGitSource, ReferenceLocalSource } from "@romacode/client"
//   import type { ReferenceApi } from "@romacode/client/effect/api"
//   import type { Effect } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ReferenceEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReferenceDomain {
    pub transform: String /* Transform<ReferenceEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
