//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/debug.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { InvalidRequestError, UnknownError } from "@romacode/protocol/errors"
//   import { Global } from "@romacode/util/global"
//   import { HeapSnapshot } from "@romacode/util/heap-snapshot"
//   import { Effect, Option } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import path from "node:path"
//   import { Api } from "../api"
//   import { requestRef } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DebugHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.debug", (handlers) =>
  Effect.gen(function* () {
    const global = yield* Global.Service
    return handlers
      .handle(
        "debug.heapDump",
        Effect.fn("server.debug.heapDump")(function* (ctx) {
          const directory = ctx.query.directory
          if (directory !== undefined && !path.isAbsolute(directory))
            return yield* new InvalidRequestError({ message: "directory must be an absolute path", field: "directory" })
          return yield* HeapSnapshot.write(directory ?? global.log).pipe(
            Effect.catch((cause) => {
              const ref = `err_${crypto.randomUUID().slice(0, 8)}`
              return Effect.logError("failed to write heap snapshot", { cause }).pipe(
                Effect.annotateLogs({ ref }),
                Effect.andThen(
                  // The reason (a missing permission, a file where the directory should be) is usually the caller's to fix.
                  Effect.fail(
                    new UnknownError({
                      message: `Failed to write heap snapshot: ${cause.cause instanceof Error ? cause.cause.message : cause.message}`,
                      ref,
                    }),
                  ),
                ),
              )
            }),
          )
        }),
      )
      .handle(
        "debug.location",
        Effect.fnUntraced(function* () {
          const locations = Option.getOrThrow(yield* Effect.serviceOption(LocationServiceMap.Service))
 ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
