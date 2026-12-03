//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/storage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Schema } from "effect"
//   import type { StorageScanOptions, StorageScanResult } from "../storage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageDomain {
    pub get: String /* (key: string) => Promise<Schema.Json | undefined> */,
    pub set: String /* (key: string, value: Schema.Json) => Promise<void> */,
    pub remove: String /* (key: string) => Promise<void> */,
    pub scan: String /* (options: StorageScanOptions) => Promise<StorageScanResult> */,
}
