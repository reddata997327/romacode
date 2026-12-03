//! Rust counterpart of the TypeScript module `romacode/packages/core/src/environment/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Workspace } from "@romacode/schema/workspace"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Global } from "@romacode/util/global"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { ChildProcessSpawner } from "effect/process"
//   import path from "node:path"
//   import { Location } from "../location.js"
//   import { AbsolutePath } from "../schema.js"
//   import { type Driver, EnvironmentDriver, type SpawnedFileExit } from "./driver.js"
//   import { execDefaults, makeFiles } from "./exec-defaults.js"
//   import {
//   import { EnvironmentHost } from "./host.js"
//   import { makeLocalDriver } from "./local.js"
//   import { makeMemoryDriver, type MemoryDriver } from "./memory.js"
//   import { WorkspaceConnector } from "./workspace-connector.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Schema.String.pipe(Schema.brand("Environment.ID"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const localID_SOURCE: &str = r#"ID.make("local")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Place_SOURCE: &str = r#"Schema.Struct({
  absolute: AbsolutePath,
  environment: Schema.Struct({ id: ID }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Place = String /* typeof Place.Type */; // original: type Place = typeof Place.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub local: Option<bool>,
    pub available: Option<bool>,
    pub path: Option<String /* path.PlatformPath */>,
    pub shell: Option<String>,
    pub home: Option<String /* Effect.Effect<string | undefined, unknown> */>,
    pub rg: Option<String /* Effect.Effect<string, unknown> */>,
    pub id: ID,
    pub files: Files,
    pub spawner: String /* ChildProcessSpawner.ChildProcessSpawner["Service"] */,
    pub spawnToFile: Option<String /* Driver["spawnToFile"] */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub id: ID,
    pub local: bool,
    pub available: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"(id: ID, driver: Driver, options?: Options): Interface => ({
  ...driver.options,
  ...options,
  id,
  // `local` and `available` are owned exclusively by the explicit `options` argument so a remote driver can never claim host privileges.
  local: options?.local === true,
  available: options?.available !== false,
  path: options?.path ?? driver.options?.path ?? path,
  files: makeFiles(driver),
  spawner: driver.spawner,
  ...(driver.spawnToFile ? { spawnToFile: driver.spawnToFile } : {}),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bare_SOURCE: &str = r#"(
  spawner: ChildProcessSpawner.ChildProcessSpawner["Service"] = EnvironmentHost.unavailableSpawner,
) => make(localID, { spawner }, { path: path.posix, available: false })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const local_SOURCE: &str = r#"(spawner: ChildProcessSpawner.ChildProcessSpawner["Service"]) =>
  make(localID, makeLocalDriver(spawner), {
    local: true,
    home: Effect.sync(() => Global.Path.home),
    rg: Effect.succeed("rg"),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const workspace_SOURCE: &str = r#"(id: Workspace.ID, driver: Driver) =>
  make(ID.make(id), driver, {
    shell: "sh",
    rg: Effect.succeed("rg"),
    ...driver.options,
    path: driver.options?.path ?? path.posix,
    local: false,
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unavailable_SOURCE: &str = r#"(id: ID, cause: Error): Interface =>
  make(
    id,
    EnvironmentDriver.lazy(Effect.fail(cause), {
      module: "Environment",
      spawnDescription: cause.message,
    }),
    { path: path.posix, shell: "sh", available: false },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CurrentWorkingDirectory_SOURCE: &str = r#"Context.Reference<
  { readonly absolute: AbsolutePath"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const workingDirectoryResolver_SOURCE: &str = r#"Effect.gen(function* () {
  const location = yield* Location.Service
  const environment = yield* Service
  const fallback = { absolute: location.directory, environment }
  return Effect.map(CurrentWorkingDirectory, (cwd) => cwd ?? fallback)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [EnvironmentHost.node, CrossSpawnSpawner.node, Location.node, WorkspaceConnector.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export {
  type DirEntry,
  type Driver,
  EnvironmentDriver,
  execDefaults,
  exists,
  Failed,
  type FileInfo,
  type Files,
  type FilesImpl,
  type FileType,
  makeFiles,
  makeLocalDriver,
  makeMemoryDriver,
  type MemoryDriver,
  NotFound,
  type SpawnedFileExit,
  stream,
  typeFollowing,
  WrongKind,
}

// An environment's name: what a path will later use to say where it lives.
/**
 * The server's own Location/environment name. Unlike `environment.local`, this still matches on runtimes without a
 * local host OS (such as workerd) so bare server Locations remain distinct from sandboxed workspace Locations.
 */
/** Where a file or a directory is: an absolute path in an environment. */
/** Target properties supplied by whoever constructs an Environment. */
ion loudly with `cause` instead of
 * silently falling back to the server host.
 */
/**
 * A session's own working directory, bound to its environment, provided by the runner around a step.
 * Absent unless the session sets one, so bare paths and commands stay on the Location's directory.
 */
 readonly environment: Interface } | undefined
>("@romacode/Environment/CurrentWorkingDirectory", { defaultValue: () => undefined })

/** Build once inside a Location layer; resolves CurrentWorkingDirectory per call, falling back to the Location's default. */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const host = yield* EnvironmentHost.Service
    const spawner = yield* ChildProcessSpawner.ChildProcessSpawner
    const location = yield* Location.Service
    const connector = yield* WorkspaceConnector.Service
    if (!location.workspaceID) return Service.of(host.available ? local(spawner) : bare(spawner))
    // An unknown or destroyed placement surfaces on each operation, not here.
    return Service.of(workspace(location.workspaceID, yield* connector.connect(location.workspaceID)))
  }),
)"#;
