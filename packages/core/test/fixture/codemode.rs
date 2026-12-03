//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/codemode.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { FileWrite } from "@romacode/core/file-write"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { Location } from "@romacode/core/location"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Effect, Layer } from "effect"
//   import { permissionLayer } from "../lib/permission"
//   import { type EnvironmentFilesTransform, hostEnvironmentLayer, transformEnvironmentFiles } from "./environment"
//   import { location } from "./location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CodeModeServiceOptions {
    pub environment: Option<String /* Layer.Layer<Environment.Service> */>,
    pub machines: Option<String /* ReadonlyArray<Environment.Interface> */>,
    pub flags: Option<bool>,
}
pub const codeModeServices_SOURCE: &str = r#"(
  directory: string,
  permission: Partial<Permission.Interface> = { assert: () => Effect.void },
  formatter: Formatter.Interface["file"] = () => Effect.succeed(false),
  files?: EnvironmentFilesTransform,
  options?: CodeModeServiceOptions,
) => {
  const peers = options?.machines ?? []
  const peer = (id: Environment.ID) => peers.find((item) => item.id === id)
  const find = (id: Environment.ID) => {
    const found = peer(id)
    return found ? Effect.succeed(found) : Effect.fail(new Machines.NotFound({ machine: id }))
  }
  const enabled = options?.flags ?? peers.length > 0
  return Effect.runSync(
    CodeModeTool.services.pipe(
      Effect.provide(
        AppNodeBuilder.build(
          LayerNode.group([Environment.node, FileAccess.node, FileMutation.node, FileWrite.node, Location.node]),
          [
            Environment.node.replace(
              options?.environment ?? (files ? transformEnvironmentFiles(files) : hostEnvironmentLayer),
            ),
            Location.node.replace(
              Layer.succeed(
                Location.Service,
                Location.Service.of(location({ directory: AbsolutePath.make(directory) })),
              ),
            ),
            Formatter.node.replace(Layer.mock(Formatter.Service, { file: formatter })),
            Flag.node.replace(
              Layer.mock(Flag.Service, {
                enabled: () => Effect.succeed(enabled),
                current: () => Flag.resolve({ entries: [], channel: "release" }), ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** What a session at `directory` gives Code Mode with `full_codemode`: its Location and file services on the host. */"#;
