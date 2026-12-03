//! Rust counterpart of the TypeScript module `romacode/packages/core/src/file-access.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Array, Context, Effect, Layer, Schema } from "effect"
//   import path from "path"
//   import { Environments } from "./environment/environments.js"
//   import { Environment } from "./environment/index.js"
//   import { EnvironmentPath } from "./environment/path.js"
//   import { Flag } from "./flag.js"
//   import { Location } from "./location.js"
//   import { Permission } from "./permission.js"
//   import { Project } from "./project.js"
//   import { AbsolutePath } from "./schema.js"
//   import type { SessionErrors } from "./session/error.js"
//   import type { Tool } from "./tool.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Kind_SOURCE: &str = r#"Schema.Literals(["file", "directory"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Kind = String /* typeof Kind.Type */; // original: type Kind = typeof Kind.Type
pub const ResolveInput_SOURCE: &str = r#"Schema.Struct({
  path: Schema.String,
  /** Selects the external approval boundary"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ResolveInput = String /* typeof ResolveInput.Type */; // original: type ResolveInput = typeof ResolveInput.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExternalDirectoryAuthorization {
    pub action: String /* "external_directory" */,
    pub directory: AbsolutePath,
    pub resource: String,
    pub save: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Target {
    pub absolute: AbsolutePath,
    pub resource: String,
    pub externalDirectory: Option<ExternalDirectoryAuthorization>,
    pub environment: String /* Environment.Interface */,
    pub machine: Option<String /* Environment.ID */>,
}
pub fn externalDirectoryRequest(_targets: Vec<String /* readonly Target */>) {
    // const external = Array.dedupeWith(
    //     targets.flatMap((target) => (target.externalDirectory ? [target.externalDirectory] : [])),
    //     (left, right) => left.resource === right.resource,
    //   )
    //   if (external.length === 0) return
    //   return {
    //     action: "external_directory",
    //     resources: external.map((item) => item.resource),
    //     save: external.every(hasSave) ? external.map((item) => item.save) : undefined,
    //   }
}
pub const key_SOURCE: &str = r#"(target: { readonly absolute: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const always_SOURCE: &str = r#"(target: Target) => (target.machine ? EnvironmentPath.format(target.machine, "*") : "*")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const parent_SOURCE: &str = r#"(target: {
  readonly absolute: string
  readonly environment: { readonly id: Environment.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Invocation = String /* Pick<Tool.Context, "sessionID" | "agent" | "messageID" | "id"> */; // original: type Invocation = Pick<Tool.Context, "sessionID" | "agent" | "messageID" | "id">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReadOptions {
    pub siblingOf: Target,
}
pub type Interface = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const resolvePath_SOURCE: &str = r#"(directory: string, input: string, home = Global.Path.home) => {
  const normalized = FSUtil.windowsPath(input)
  return path.resolve(
    directory,
    normalized === "~"
      ? home
      : normalized.startsWith("~/") || (process.platform === "win32" && normalized.startsWith("~\"))
        ? path.join(home, normalized.slice(2))
        : normalized,
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Environment.node, Environments.node, Flag.node, Location.node, Permission.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it does not validate the target type. */
  kind: Kind.pipe(Schema.optional),
  /** The directory and machine the text was written in, for a path derived from an existing target. */
  base: Environment.Place.pipe(Schema.optional),
})




const hasSave = (
  item: ExternalDirectoryAuthorization,
): item is ExternalDirectoryAuthorization & { readonly save: string } => item.save !== undefined



/**
 * Identifies a target's file: the same path in two environments is two files. The id's length comes first so no
 * id and path can read as another pair's key, and the keys of one environment sort as its paths do.
 */
 readonly environment: { readonly id: Environment.ID } }) =>
  `${target.environment.id.length}:${target.environment.id}:${target.absolute}`

/** The rule "always" saves for a file action: every file on the target's machine. */
/** The parent directory of a resolved target, as a `Place` for resolving sibling paths in the same environment. */
 readonly path: path.PlatformPath }
}): Environment.Place => ({
  absolute: AbsolutePath.make(target.environment.path.dirname(target.absolute)),
  environment: { id: target.environment.id },
})



nly locate: (path: string, base?: Environment.Place) => Effect.Effect<Environment.Place, Environment.Failed>
  /** Resolve a lexical path and its permission resources, without requesting approval. */
  readonly resolve: (input: ResolveInput) => Effect.Effect<Target, Environment.Failed>
  /** Approve external directories in one batch, preserving first-seen resource order. */
  readonly authorizeExternal: (
    targets: readonly Target[],
    context: Invocation,
    metadata?: Permission.AssertInput["metadata"],
  ) => Effect.Effect<void, Environment.Failed | Permission.Error | SessionErrors.NotFoundError>
  /** Resolve a read target and obtain external-directory approval before read approval. */
  readonly authorizeRead: (
    file: string,
    context: Invocation,
    options?: ReadOptions,
  ) => Effect.Effect<Target, Environment.Failed | Permission.Error | SessionErrors.NotFoundError>
}



/** Expand a leading ~ and normalize Windows shell paths before lexical resolution. */
interface Placed {
  readonly place: Environment.Place
  readonly target?: Environment.Interface
  readonly ready?: boolean
}

const slash = (value: string) => value.replaceAll("\\", "/")

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const environment = yield* Environment.Service
    const exists = (file: string) => Environment.exists(environment.files, file)
    const location = yield* Location.Service
    const currentWorkingDirectory = yield* Environment.workingDirectoryResolver
    const permission = yield* Permission.Service
    const flags = yield* Flag.Service
    const environments = yield* Environments.Service
    // Checks `id === Environment.localID` rather than `environment.local` so bare server Locations on runtimes without
    // a host OS (such as workerd) can still address remote workspaces and paired machines, while sandboxed workspace
    // Locations (`wrk_...`) stay confined to their own environment.
    const isServerLocation = environment.id === Environment.localID

    // Nothing on an offline machine is resolved or asked for: its files wait on its worker, and its path rules on the
    // worker's next hello. A cold workspace sandbox is not offline, it wakes on its first operation.
    const reachable = Effect.fnUntraced(function* (id: Environment.ID, text: string) {
      const availability = yield* environments.availability(id)
      if (availability._tag === "Unavailable")
        return yield* new Environment.Failed({ path: text, cause: availability.error })
      return availability._tag === "Ready"
    })

    // The flag and the working directory are read once per operation by `locate` and `resolve`, which both call this.
    const place = Effect.fnUntraced(function* (
      text: string,
      base: Environment.Place | undefined,
      enabled: boolean,
      workingDirectory: Environment.Place,
    ) {
      // Only text the model typed on the server's own Location can address another environment: a sandboxed workspace
      // Location stays confined to its own environment and cannot escape to `local:/...`, paired machines, or other
      // sandboxes. Text derived from a target is always a plain path in that target's environment.
      const crossEnvironment = enabled && isServerLocation
      const parsed =
        !base && crossEnvironment
          ? yield* EnvironmentPath.typed(text, environments.has).pipe(
              Effect.catchTag("Machine.NotAbsolute", (cause) =>
                Effect.flatMap(environments.get(cause.machine), (known) =>
                  Effect.fail(
                    known.path === path.win32
                      ? new EnvironmentPath.NotAbsolute({ machine: cause.machine, windows: true })
                      : cause,
                  ),
                ),
              ),
              Effect.mapError((cause) => new Environment.Failed({ path: text, cause })),
            )
          : undefined
      const from = base ?? workingDirectory
      const id = parsed?.environment ?? from.environment.id
      const sameEnvironment = id === environment.id
      const written = parsed?.path ?? text
      const origin = sameEnvironment && parsed ? location.directory : from.absolute
      if (sameEnvironment && environment.local) {
        return {
          place: {
            absolute: AbsolutePath.make(resolvePath(origin, written)),
            environment: { id },
          },
          target: environment,
        } satisfies Placed
      }
      // Non-local Locations (e.g. a workspace sandbox or bare workerd) and other environments follow their own path
      // rules (falling back to POSIX when unknown), never host Global.Path.home or host node:path. Only `~` and `~/`,
      // and `~\` on Windows, are expanded when the target environment exposes `home` (e.g. a paired machine's hello or
"#;
