//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/cwd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option } from "effect"
//   import { Database } from "../database/database.js"
//   import { Environments } from "../environment/environments.js"
//   import { Environment } from "../environment/index.js"
//   import { EnvironmentPath } from "../environment/path.js"
//   import { Flag } from "../flag.js"
//   import type { AbsolutePath } from "../schema.js"
//   import { read, readStored, write, writeStored } from "./cwd-store.js"
//   import type { SessionSchema } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resolved {
    pub absolute: AbsolutePath,
    pub environment: String /* Environment.Interface */,
}
pub const format_SOURCE: &str = r#"(cwd: Resolved, path: string, locationEnvironmentID: Environment.ID) =>
  cwd.environment.id === locationEnvironmentID ? path : EnvironmentPath.format(cwd.environment.id, path)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const describe_SOURCE: &str = r#"(cwd: Resolved, locationEnvironmentID: Environment.ID) => ({
  path: format(cwd, cwd.absolute, locationEnvironmentID),
  machine: cwd.environment.id === locationEnvironmentID ? undefined : cwd.environment.id,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const make_SOURCE: &str = r#"Effect.gen(function* () {
  const database = Option.getOrUndefined(yield* Effect.serviceOption(Database.Service))
  const flags = Option.getOrUndefined(yield* Effect.serviceOption(Flag.Service))
  const environment = Option.getOrUndefined(yield* Effect.serviceOption(Environment.Service))
  const environments = Option.getOrUndefined(yield* Effect.serviceOption(Environments.Service))

  const resolve = Effect.fn("SessionCwd.current")(function* (sessionID: SessionSchema.ID) {
    if (!database || !flags || !environment) return undefined
    if (!(yield* flags.enabled("machines"))) return undefined
    const cwd = yield* read(database.db, sessionID)
    if (!cwd) return undefined
    if (cwd.environment.id === environment.id) return { absolute: cwd.absolute, environment }
    // Only the server's own Location may honor a cwd stored for another environment"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const current_SOURCE: &str = r#"Effect.fn("SessionCwd.current")(function* (sessionID: SessionSchema.ID) {
  const resolver = yield* make
  return yield* resolver.current(sessionID)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { read, readStored, write, writeStored }

/** A session cwd bound to its environment: where it is, and the files and commands it resolves against. */


/** A path in a cwd's environment as the model writes it: plain on the Location's own environment, `machine:/path` elsewhere. */
/** The cwd as the model writes it, naming the machine when the directory is on a paired machine. */
/**
 * Build once in a Location layer (or call `SessionCwd.current` directly where Location services are in context).
 * Resolves a session's stored cwd to its bound environment when the `machines` flag is on.
 */
 a sandbox
    // Location stays inside its own environment rather than borrowing a local or paired-machine path.
    if (environment.id !== Environment.localID || !environments) return undefined
    return { absolute: cwd.absolute, environment: yield* environments.get(cwd.environment.id) }
  })

  return { current: resolve }
})"#;
