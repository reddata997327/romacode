//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/manifest.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { homedir } from "node:os"
//   import { isAbsolute, join } from "node:path"
//   import { Config, Effect, FileSystem, Schema } from "effect"
//   import { PositiveInt } from "@romacode/core/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Manifest_SOURCE: &str = r#"Schema.Struct({
  endpoints: Schema.Struct({
    ui: Endpoint,
    backend: Endpoint,
  }),
  viewport: Schema.optionalKey(
    Schema.Struct({
      cols: PositiveInt,
      rows: PositiveInt,
    }),
  ),
  recording: Schema.optionalKey(
    Schema.Struct({
      timeline: AbsolutePath,
    }),
  ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Manifest = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct ResolveError {
}

impl ResolveError {
}
pub const defaults_SOURCE: &str = r#"{
  endpoints: {
    ui: "ws://127.0.0.1:40900",
    backend: "ws://127.0.0.1:40950",
  },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resolve_SOURCE: &str = r#"Effect.fn("DriveManifest.resolve")(function* () {
  const name = yield* Config.schema(InstanceName, "ROMACODE_DRIVE").pipe(Effect.mapError(configError))
  if (name === "1") return defaults

  const state = yield* Config.String("XDG_STATE_HOME").pipe(
    Config.withDefault(join(homedir(), ".local", "state")),
    Effect.mapError(configError),
  )
  const directory = yield* Config.String("DRIVE_REGISTRY_DIR").pipe(
    Config.withDefault(join(state, "romacode-drive", "instances")),
    Effect.mapError(configError),
  )
  const file = join(directory, `${name}.json`)
  const fs = yield* FileSystem.FileSystem
  const contents = yield* fs.readFileString(file).pipe(
    Effect.mapError(
      (cause) =>
        new ResolveError({
          reason: cause.reason._tag === "NotFound" ? "not-found" : "read",
          path: file,
          message:
            cause.reason._tag === "NotFound"
              ? `Drive manifest not found: ${file}`
              : `Failed to read Drive manifest: ${file}: ${cause.message}`,
          cause,
        }),
    ),
  )
  return yield* decode(contents).pipe(
    Effect.mapError(
      (cause) =>
        new ResolveError({
          reason: "decode",
          path: file,
          message: `Invalid Drive manifest: ${file}: ${cause.message}`,
          cause,
        }),
    ),
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const InstanceName = Schema.String.check(
  Schema.makeFilter((value) =>
    /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,63}$/.test(value) ? undefined : "a valid Drive instance name",
  ),
)

const Endpoint = Schema.String.check(
  Schema.makeFilter((value) => {
    if (!URL.canParse(value)) return "a loopback WebSocket endpoint with an explicit port"
    const endpoint = new URL(value)
    const port = Number(endpoint.port)
    // An explicit 0 asks the endpoint for a port of its own; a URL with no port has none to ask about.
    return endpoint.protocol === "ws:" &&
      endpoint.hostname === "127.0.0.1" &&
      endpoint.port !== "" &&
      Number.isInteger(port) &&
      port >= 0
      ? undefined
      : "a loopback WebSocket endpoint with an explicit port"
  }),
)

const AbsolutePath = Schema.String.check(
  Schema.makeFilter((value) => (isAbsolute(value) ? undefined : "an absolute path")),
)



) {}

const decode = Schema.decodeUnknownEffect(Schema.fromJsonString(Manifest))

const configError = (cause: unknown) =>
  new ResolveError({
    reason: "config",
    message: `Invalid Drive configuration: ${String(cause)}`,
    cause,
  })"#;
