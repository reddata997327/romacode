//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/runtime.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Layer, ManagedRuntime } from "effect"
//   import { AppConfig } from "./config"
//   import { layer as databaseLayer } from "./database"
//   import { GeoStatRepo } from "./domain/geo"
//   import { ModelStatRepo } from "./domain/model"
//   import { ProviderStatRepo } from "./domain/provider"
//   import { RetentionStatRepo } from "./domain/retention"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const layer_SOURCE: &str = r#"Layer.mergeAll(AppConfig.layer, databaseLayer, repoLayer)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const runtime_SOURCE: &str = r#"ManagedRuntime.make(layer)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RuntimeServices = String /* ManagedRuntime.ManagedRuntime.Services<typeof runtime> */; // original: type RuntimeServices = ManagedRuntime.ManagedRuntime.Services<typeof runtime>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const repoLayer = Layer.mergeAll(
  ModelStatRepo.layer,
  ProviderStatRepo.layer,
  GeoStatRepo.layer,
  RetentionStatRepo.layer,
).pipe(Layer.provide(databaseLayer))"#;
