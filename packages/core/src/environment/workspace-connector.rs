//! Rust counterpart of the TypeScript module `romacode/packages/core/src/environment/workspace-connector.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Workspace } from "@romacode/schema/workspace"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer } from "effect"
//   import { type Driver, EnvironmentDriver } from "./driver.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub connect: String /* (workspaceID: Workspace.ID) => Effect.Effect<Driver> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer: Layer.succeed(
    Service,
    Service.of({
      connect: (workspaceID) => {
        const message = `This host has no workspaces to connect ${workspaceID}`
        return Effect.succeed(
          EnvironmentDriver.lazy(Effect.fail(new Error(message)), {
            module: "WorkspaceConnector",
            spawnDescription: message,
          }),
        )
      },
    }),
  ),
  deps: [],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Default fail-closed connector for hosts and tests without workspaces: every operation in a workspace
 * placement fails instead of reaching the server host. Hosts with workspaces replace this node with
 * `Workspace.connectorNode`.
 */"#;
