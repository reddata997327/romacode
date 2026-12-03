//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/rpc.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RpcApi, RpcCallOptions } from "@romacode/client/promise/api"
//   import type { Rpc } from "@romacode/schema/rpc"
//   import type { Registration } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcCallContext {
    pub signal: AbortSignal,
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
    pub emit: String /* (...args: Rpc.EventInput<D>) => Promise<void> */,
}
pub type RpcDomain = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { RpcEventPayload } from "@romacode/client/promise/api"





> {
  readonly register: <const D extends Rpc.PortableDefinition>(
    definition: D,
    handlers: RpcHandlers<NoInfer<D>>,
  ) => Promise<RpcRegistration<D>>
}"#;
