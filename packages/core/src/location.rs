//! Rust counterpart of the TypeScript module `romacode/packages/core/src/location.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer } from "effect"
//   import { Info, Ref, response } from "@romacode/schema/location"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { EnvironmentHost } from "./environment/host.js"
//   import { Project } from "./project.js"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeLocationNode, tags } from "@romacode/util/effect/app-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub vcs: Option<String /* Project.Vcs */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"LayerNode.unbound(Service, tags.values.location)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dependencies_SOURCE: &str = r#"[EnvironmentHost.node, FSUtil.node, Project.node]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const boundNode_SOURCE: &str = r#"(ref: Ref) =>
  makeLocationNode({
    service: Service,
    layer: layer(ref),
    deps: dependencies,
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { Info, Ref, response }





const layer = (ref: Ref) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const fs = yield* FSUtil.Service
      const project = yield* Project.Service
      const host = yield* EnvironmentHost.Service
      const local = ref.workspaceID === undefined && host.available
      // Location.node builds alongside FileSystem.node, so avoid creating or unarchiving
      // a Project row for a local path that FileSystem.node is about to reject.
      const persist = ref.workspaceID !== undefined || (local && (yield* fs.isDir(ref.directory)))
      const resolved = yield* project.resolve(ref.directory, { persist, local })
      return Service.of({
        directory: ref.directory,
        workspaceID: ref.workspaceID,
        project: { id: resolved.id, directory: resolved.directory, canonical: resolved.canonical },
        vcs: resolved.vcs,
      })
    }),
  )

// What every bound Location stands on, whatever its directory."#;
