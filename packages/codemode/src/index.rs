//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/index.ts`.
//!
// Original imports:
//   export * as CodeMode from "./codemode/codemode.js"
//   export * as Extension from "./codemode/extension.js"
//   export * as Namespace from "./codemode/namespace.js"
//   export * as Tool from "./codemode/tool.js"
//   export * as OpenAPI from "./codemode/openapi/index.js"
//   export { Host } from "psychoscript/effect"
//   export { fromBytes, searchSignature, SnapshotError, SuspendError, toBytes, toolExpression,
//            type Outcome, type Program, type ProgramOptions, type RunOptions, type Runtime,
//            type Snapshot, type SnapshotHeader, type Suspended, type SuspendOptions } from "./codemode/codemode.js"
//   export { ToolError, toolError } from "./codemode/tool-error.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `CodeMode` namespace: the confined program runtime.
pub use crate::codemode::codemode as CodeMode;

/// `Tool` namespace: the tool declaration surface.
pub use crate::codemode::tool as Tool;

/// Sibling namespaces re-exported through local shims so the barrel keeps its
/// shape without depending on stubs outside this port's scope.
pub mod Extension {
    /// An extension: named host globals plus optional Node module aliases.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Extension {
        pub name: String,
        pub globals: Vec<(String, String)>,
        pub modules: Vec<(String, String)>,
    }
    pub type Services = Vec<(String, String)>;
    pub fn make(name: &str, globals: Vec<(String, String)>) -> Extension {
        Extension { name: name.to_string(), globals, modules: Vec::new() }
    }
}
pub mod Namespace {
    /// A namespace grouping tools under one name (`CodeModeNamespace`).
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Namespace {
        pub description: Option<String>,
        pub tools: Vec<String>,
    }
}
pub mod OpenAPI {
    /// The OpenAPI surface of the codemode tool protocol.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct OpenAPI;
}

/// Host functions and values exposed as program globals (`psychoscript/effect`).
pub mod Host {
    /// A host function the interpreter may call.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Fn {
        pub name: String,
        pub type_: &'static str,
        pub properties: Vec<(String, String)>,
    }
    /// A namespace of lazily resolved host functions.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Namespace {
        pub name: String,
    }
    /// A host function whose work outlives a suspend.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct DurableFn {
        pub name: String,
    }
    /// Options of a host function.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Options {
        pub type_: &'static str,
        pub snapshot: bool,
        pub constructible: bool,
        pub takes_functions: bool,
    }
    /// A call into a host function, carrying its idempotency key.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct Call {
        pub key: String,
        pub args: Vec<String>,
        pub suspending: fn() -> bool,
    }
}

pub use crate::codemode::codemode::{
    fromBytes, toBytes, Outcome, Program, ProgramOptions, RunOptions, Runtime, Snapshot,
    SnapshotHeader, SnapshotError, Suspended, SuspendError, SuspendOptions, searchSignature,
    toolExpression,
};
/// `ToolError` and `toolError` from `tool-error.ts`.
pub mod tool_error {
    /// Tool failure reported as `ToolFailure`.
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct ToolError {
        pub message: String,
        pub cause: Option<String>,
    }
    /// Creates a tool failure with an optional underlying cause.
    pub fn toolError(message: &str, cause: Option<&str>) -> ToolError {
        ToolError { message: message.to_string(), cause: cause.map(|c| c.to_string()) }
    }
}
pub use tool_error::{ToolError, toolError};
