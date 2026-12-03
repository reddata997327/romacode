//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/artifact.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Artifact } from "@romacode/schema/artifact"
//   import type { Session } from "@romacode/schema/session"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtifactProviderCreateInput {
    pub id: String /* Artifact.ID */,
    pub title: String,
    pub entry: String,
    pub files: String /* Readonly<Record<string, Uint8Array>> */,
    pub sessionID: Option<String /* Session.ID */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtifactProviderUpdateInput {
    pub title: String,
    pub entry: String,
    pub files: String /* Readonly<Record<string, Uint8Array>> */,
    pub sessionID: Option<String /* Session.ID */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtifactProviderResult {
    pub url: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtifactProviderDefinition {
    pub id: String,
    pub name: String,
    pub capabilities: Vec<String /* readonly Artifact.Capability */>,
    pub prompt: String,
    pub create: String /* ( */,
    pub input: String /* ArtifactProviderCreateInput, */,
    pub context: String /* { readonly signal: AbortSignal }, */,
    pub read: String /* ( */,
    pub update: String /* ( */,
    pub delete: String /* (id: Artifact.ID, context: { readonly signal: AbortSignal }) => Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArtifactEditor {
    pub default: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactDomain {
    pub transform: String /* Transform<ArtifactEditor> */,
    pub reload: String /* () => Promise<void> */,
}
