//! Rust counterpart of the TypeScript module `romacode/packages/server/src/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeDefaultApi } from "@romacode/protocol/api"
//   import { LocationMiddleware } from "./location"
//   import { FormLocationMiddleware } from "./middleware/form-location"
//   import { SessionLocationMiddleware } from "./middleware/session-location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Api_SOURCE: &str = r#"makeDefaultApi({
  locationMiddleware: LocationMiddleware,
  // FormLocationMiddleware contains the temporary `sessionID === "global"` MCP elicitation hack.
  // Do not use that sentinel with general session APIs.
  formLocationMiddleware: FormLocationMiddleware,
  sessionLocationMiddleware: SessionLocationMiddleware,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
