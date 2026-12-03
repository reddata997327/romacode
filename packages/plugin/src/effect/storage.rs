//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/storage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Effect, Schema } from "effect"
//   import type { StorageScanOptions, StorageScanResult } from "../storage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageDomain {
    pub get: String /* (key: string) => Effect.Effect<Schema.Json | undefined> */,
    pub set: String /* (key: string, value: Schema.Json) => Effect.Effect<void> */,
    pub remove: String /* (key: string) => Effect.Effect<void> */,
    pub scan: String /* (options: StorageScanOptions) => Effect.Effect<StorageScanResult> */,
}
