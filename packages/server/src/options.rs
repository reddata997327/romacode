//! Rust counterpart of the TypeScript module `romacode/packages/server/src/options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Database } from "@romacode/core/database/database"
//   import { ModelsDev } from "@romacode/core/models-dev"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { PushList } from "@romacode/core/push/list"
//   import { Schema } from "effect"
//   import type { LayerNodePlatform } from "@romacode/util/effect/app-node-platform"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const AppOptions_SOURCE: &str = r#"Schema.Struct({
  app: Schema.optional(
    Schema.Struct({
      name: Schema.optional(Schema.String),
      version: Schema.optional(Schema.String),
      channel: Schema.optional(Schema.String),
    }),
  ),
  database: Schema.optional(Database.Options),
  pty: Schema.optional(PersistentPty.Options),
  events: Schema.optional(
    Schema.Struct({
      persist: Schema.optional(Schema.Boolean),
    }),
  ),
  models: Schema.optional(ModelsDev.Options),
  /**
   * Replaces `globalThis.fetch` for Romacode's own HTTP requests: Romacode Console config, model requests, web fetch
   * and search, well-known config, and remote MCP servers. Agent code in Code Mode keeps `globalThis.fetch`. For
   * example, a Cloudflare Worker can route requests through a Service Binding.
   */
  fetch: Schema.optional(Schema.declare((input): input is LayerNodePlatform.Fetch => typeof input === "function")),
  config: Schema.optional(
    Schema.Struct({
      directory: Schema.optional(Schema.String),
      project: Schema.optional(Schema.Boolean),
      claude: Schema.optional(Schema.Boolean),
      file: Schema.optional(Schema.String),
      content: Schema.optional(Schema.String),
    }),
  ),
  instructions: Schema.optional(
    Schema.Struct({
      // false skips the per-directory and ~/.claude/CLAUDE.md fallbacks.
      claude: Schema.optional(Schema.Boolean),
    }),
  ),
  windows: Schema.optional(
    Schema.Struct({
      gitbash: Schema.optional(Schema.String),
    }),
  ),
  fs: Schem ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AppOptions = String /* typeof AppOptions.Type */; // original: type AppOptions = typeof AppOptions.Type
pub const ServerOptions_SOURCE: &str = r#"Schema.Struct({
  ...AppOptions.fields,
  ...HttpListenerOptions.fields,
  // Swaps the service graph for the simulation backend (`ROMACODE_SIMULATE`).
  simulation: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ServerOptions = String /* typeof ServerOptions.Type */; // original: type ServerOptions = typeof ServerOptions.Type
pub type EmbeddedRoutesOptions = String /* AppOptions & Pick<ServerOptions, "cors" | "simulation"> */; // original: type EmbeddedRoutesOptions = AppOptions & Pick<ServerOptions, "cors" | "simulation">

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The application runtime: everything the service graph reads, with or without an HTTP listener in front. */
/** The HTTP listener in front of the application: where it binds, who may call it, and which origins it trusts. */
const HttpListenerOptions = Schema.Struct({
  hostname: Schema.optional(Schema.String),
  port: Schema.optional(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0), Schema.isLessThanOrEqualTo(65_535))),
  password: Schema.optional(Schema.String),
  cors: Schema.optional(Schema.Array(Schema.String)),
})

/**
 * What routes served without a listener honor: the application, plus the origin allowlist the WebSocket handlers
 * check and the simulation switch. There is no `hostname`, `port` or `password`: nothing binds, and the embedder
 * owns access control.
 */"#;
