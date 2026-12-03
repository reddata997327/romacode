//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/storage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageEntry {
    pub key: String,
    pub value: String /* Schema.Json */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageScanOptions {
    pub prefix: String,
    pub after: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageScanResult {
    pub entries: Vec<String /* readonly StorageEntry */>,
    pub next: Option<String>,
}
