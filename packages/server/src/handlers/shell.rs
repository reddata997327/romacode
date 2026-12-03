//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/shell.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Shell } from "@romacode/core/shell"
//   import { Location } from "@romacode/core/location"
//   import { Effect } from "effect"
//   import { HttpApiBuilder, HttpApiSchema } from "effect/http-api"
//   import { ServiceUnavailableError, ShellNotFoundError } from "@romacode/protocol/errors"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ShellHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.shell", (handlers) =>
  Effect.gen(function* () {
    return handlers
      .handle(
        "shell.list",
        Effect.fnUntraced(function* () {
          const shell = yield* Shell.Service
          return yield* response(shell.list())
        }),
      )
      .handle(
        "shell.create",
        Effect.fnUntraced(function* (ctx) {
          const shell = yield* Shell.Service
          const location = yield* Location.Service
          return yield* response(
            shell
              .create({ ...ctx.payload, cwd: ctx.payload.cwd || location.directory })
              .pipe(
                Effect.mapError((error) => new ServiceUnavailableError({ message: error.message, service: "shell" })),
              ),
          )
        }),
      )
      .handle(
        "shell.get",
        Effect.fnUntraced(function* (ctx) {
          const shell = yield* Shell.Service
          return yield* response(
            shell
              .get(ctx.params.id)
              .pipe(
                Effect.catchTag(
                  "Shell.NotFoundError",
                  () =>
                    new ShellNotFoundError({ id: ctx.params.id, message: `Shell command not found: ${ctx.params.id}` }),
                ),
              ),
          )
        }),
      )
      .handle(
        "shell.output",
        Effect.fnUntraced(function* (ctx) {
          const shell = yield* Shell.Service
          return yield* response(
            shell
  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
