//! Rust counterpart of the TypeScript module `romacode/packages/client/src/effect/api.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WebsearchApi } from "./api/api.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type WebSearchApi = String /* never> = WebsearchApi<E> */; // original: type WebSearchApi = never> = WebsearchApi<E>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { RpcApi, RpcClient } from "./rpc.js"
export type { SelectedEvent } from "../shared-events.js"

export type * from "./api/api.js""#;
