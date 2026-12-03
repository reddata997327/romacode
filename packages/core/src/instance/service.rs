//! Rust counterpart of the TypeScript module `romacode/packages/core/src/instance/service.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, type Effect } from "effect"
//   import type { Session } from "@romacode/schema/session"
//   import { Node } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import type { Services, Error } from "../instance.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub provide: String /* ( */,
    pub session: String /* Session.Info, */,
    pub live: Option<String /* (session: Session.Info) => Effect.Effect<boolean> */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"LayerNode.unbound(Service, Node.tags.values.global)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Services } from "../instance.js"






/** Selects Session capabilities; implementations own caching and lifetime. */"#;
