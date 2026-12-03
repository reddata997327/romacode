//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/target-environment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Location } from "@romacode/core/location"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Effect, Layer } from "effect"
//   import { posix } from "node:path"
//   import { permissionLayer } from "../lib/permission"
//   import { hostEnvironmentLayer } from "./environment"
//   import { location } from "./location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const machineOptions_SOURCE: &str = r#"{ local: false, available: true, path: posix, shell: "sh" }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const elsewhere_SOURCE: &str = r#"(
  directory: string,
  environment = Environment.make(Environment.ID.make("elsewhere"), Environment.makeMemoryDriver(), machineOptions),
) => {
  const assertions: Permission.AssertInput[] = []
  const checked: Permission.AssertInput[] = []
  const replacements = [
    Environment.node.replace(hostEnvironmentLayer),
    Permission.node.replace(
      permissionLayer({
        assert: (input) => Effect.sync(() => void assertions.push(input)),
        assertNotDenied: (input) => Effect.sync(() => void checked.push(input)),
      }),
    ),
    Location.node.replace(
      Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make(directory) }))),
    ),
  ]
  // Resolves and authorizes exactly as the session does, then places each target in the other environment, on that
  // machine as a resolved machine path is.
  const placed = (target: FileAccess.Target) =>
    environment.id === Environment.localID
      ? { ...target, environment }
      : { ...target, environment, machine: environment.id }
  const access = Layer.effect(
    FileAccess.Service,
    Effect.gen(function* () {
      const session = yield* FileAccess.Service
      return FileAccess.Service.of({
        ...session,
        resolve: (input) =>
          session
            .resolve(
              input.base?.environment.id === environment.id
                ? { ...input, base: { ...input.base, environment: { id: Environment.localID } } }
                : input,
            )
 ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Options for a paired machine's environment in tests. */
/**
 * A session on the host at `directory` whose resolved targets all live in another environment, in memory
 * unless one is given. A tool that still acts through the session's environment touches the host instead.
 * An environment given here needs an id other than the session's, or it names the same machine.
 */"#;
