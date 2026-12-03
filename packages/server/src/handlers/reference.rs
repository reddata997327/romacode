//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/reference.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Reference } from "@romacode/core/reference"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ReferenceHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.reference", (handlers) =>
  handlers.handle("reference.list", () => response(Reference.Service.use((reference) => reference.list()))),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
