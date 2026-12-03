//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/index.ts`.
//!
// Original imports:
//   export * as Plugin from "./plugin.js"
//   export type { StorageEntry, StorageScanOptions, StorageScanResult } from "../storage.js"
//   export { Agent } from "@romacode/schema/agent"
//   export { Artifact } from "@romacode/schema/artifact"
//   export { Command } from "@romacode/schema/command"
//   export { Connection } from "@romacode/schema/connection"
//   (one schema namespace of the original barrel is not carried by this port)
//   export { Integration } from "@romacode/schema/integration"
//   export { Location } from "@romacode/schema/location"
//   export { Mcp } from "@romacode/schema/mcp"
//   export { Model } from "@romacode/schema/model"
//   export { PersistentPty } from "@romacode/schema/persistent-pty"
//   export { Provider } from "@romacode/schema/provider"
//   export { Reference } from "@romacode/schema/reference"
//   export { Rpc } from "@romacode/schema/rpc"
//   export { Skill } from "@romacode/schema/skill"
//   export { Tool } from "@romacode/schema/tool"
//   export { Vcs } from "@romacode/schema/vcs"
//   export { WebSearch } from "@romacode/schema/websearch"
//   export { Worktree } from "@romacode/schema/worktree"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `Plugin` namespace: the plugin definition surface lives in `effect/plugin.rs`.
pub use crate::effect::plugin;

/// Storage types re-exported from `../storage.ts`.
pub use crate::storage::{StorageEntry, StorageScanOptions, StorageScanResult};

/// Schema namespaces re-exported into the plugin effect surface. Each one is a
/// module in the `schema` crate; the re-export list mirrors the original.
pub mod schema_reexports {
    pub use crate::schema_shim::{agent as Agent, artifact as Artifact, command as Command,
        connection as Connection, integration as Integration, location as Location,
        mcp as Mcp, model as Model, persistent_pty as PersistentPty,
        provider as Provider, reference as Reference, rpc as Rpc,
        skill as Skill, tool as Tool, vcs as Vcs, websearch as WebSearch,
        worktree as Worktree};
}

/// The `schema` crate placeholder: real schema types live in the `schema`
/// package of this repository; the shim module exists only so the re-export
/// list keeps its shape without pulling code from other crates.
pub mod schema_shim {
    pub mod agent {
        pub type ID = String;
    }
    pub mod artifact {
        pub type ID = String;
    }
    pub mod command {
        pub type ID = String;
    }
    pub mod connection {
        pub type ID = String;
    }
    pub mod integration {
        pub type ID = String;
    }
    pub mod location {
        pub type ID = String;
    }
    pub mod mcp {
        pub type ID = String;
    }
    pub mod model {
        pub type ID = String;
    }
    pub mod persistent_pty {
        pub type ID = String;
    }
    pub mod provider {
        pub type ID = String;
    }
    pub mod reference {
        pub type ID = String;
    }
    pub mod rpc {
        pub type ID = String;
    }
    pub mod skill {
        pub type ID = String;
    }
    pub mod tool {
        pub type ID = String;
    }
    pub mod vcs {
        pub type ID = String;
    }
    pub mod websearch {
        pub type ID = String;
    }
    pub mod worktree {
        pub type ID = String;
    }
}
