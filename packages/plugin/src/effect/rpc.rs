//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/rpc.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RpcApi } from "@romacode/client/effect/api"
//   import type { Rpc } from "@romacode/schema/rpc"
//   import type { Effect, Scope } from "effect"
//   import type { Registration } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcCallContext {
    pub error: String /* Rpc.ErrorFactory<M> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcHandlers {
    pub input: String /* Rpc.Output<D["methods"][Name]["input"]>, */,
    pub context: String /* RpcCallContext<D["methods"][Name]>, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcRegistration {
    pub events: String /* { */,
    pub emit: String /* (...args: Rpc.EventInput<D>) => Effect.Effect<void, unknown> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcDomain {
    pub register: String /* <const D extends Rpc.Definition>( */,
    pub definition: String /* D, */,
    pub handlers: String /* RpcHandlers<NoInfer<D>>, */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { RpcClient } from "@romacode/client/effect/api""#;
