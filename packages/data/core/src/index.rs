//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/index.ts`.
//!
// Original imports:
//   export * as AppConfig from "./config"
//   export * as Database from "./database"
//   export * as GeoStat from "./domain/geo"
//   export * as StatsHome from "./domain/home"
//   export * as Inference from "./domain/inference"
//   export * as ModelStat from "./domain/model"
//   export * as ProviderStat from "./domain/provider"
//   export * as RetentionStat from "./domain/retention"
//   export * as Stat from "./domain/stat"
//   export * as Runtime from "./runtime"
//   export * as StatSync from "./stat-sync"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `AppConfig` namespace: stage and public URL settings.
pub use crate::config as AppConfig;

/// `Database` namespace: connection settings and the client layer.
pub use crate::database as Database;

/// `StatSync` namespace: sync window computation.
pub use crate::sync_range as StatSync;

/// Domain namespaces re-exported by the barrel. Each is a module of this
/// crate (`domain/geo.rs`, `domain/home.rs`, ...); the aliases keep the
/// original export names.
pub mod domain_aliases {
    pub use crate::domain::geo as GeoStat;
    pub use crate::domain::home as StatsHome;
    pub use crate::domain::inference as Inference;
    pub use crate::domain::model as ModelStat;
    pub use crate::domain::provider as ProviderStat;
    pub use crate::domain::retention as RetentionStat;
    pub use crate::domain::stat as Stat;
    pub use crate::runtime as Runtime;
}
