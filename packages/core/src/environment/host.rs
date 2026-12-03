//! Rust counterpart of the TypeScript module `romacode/packages/core/src/environment/host.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, PlatformError } from "effect"
//   import { ChildProcessSpawner, make } from "effect/process/ChildProcessSpawner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub available: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const unavailableSpawner_SOURCE: &str = r#"make(() =>
  Effect.fail(
    PlatformError.systemError({
      _tag: "Unknown",
      module: "Environment",
      method: "spawn",
      description: "This location has no execution plane: no workspace is attached and the host cannot spawn processes",
    }),
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unavailableSpawnerLayer_SOURCE: &str = r#"Layer.succeed(ChildProcessSpawner, unavailableSpawner)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unavailableLayer_SOURCE: &str = r#"Layer.succeed(Service, Service.of({ available: false }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer: Layer.succeed(Service, Service.of({ available: true })),
  deps: [],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Explicit layer for hosts without a local execution plane (such as Cloudflare workerd). */"#;
