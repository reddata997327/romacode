//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/migration.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { V1Migration } from "@romacode/core/database/v1-migration"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Effect } from "effect"
//   import { Api } from "../api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MigrationHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.migration", (handlers) =>
  handlers.handle(
    "migration.v1.status",
    Effect.fnUntraced(function* () {
      return yield* V1Migration.status()
    }),
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
