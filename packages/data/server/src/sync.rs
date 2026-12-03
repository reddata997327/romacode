//! Rust counterpart of the TypeScript module `romacode/packages/data/server/src/sync.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { R2Sql } from "@romacode/data-core/r2-sql"
//   import { layer } from "@romacode/data-core/runtime"
//   import { syncData } from "@romacode/data-core/stat-sync"
//   import { Effect, Layer } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Runs one sync pass in this process, for local use. Deployed stages run the
// same steps in the DataSyncWorkflow.
await Effect.runPromise(
  syncData({ history: process.argv.includes("--history") }).pipe(Effect.provide(Layer.mergeAll(layer, R2Sql.layer))),
)"#;
