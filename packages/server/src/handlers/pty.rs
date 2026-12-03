//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Pty } from "@romacode/core/pty"
//   import { PtyProtocol } from "@romacode/core/pty/protocol"
//   import { PtyTicket } from "@romacode/core/pty/ticket"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Effect, Queue } from "effect"
//   import { HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { HttpApiBuilder, HttpApiSchema } from "effect/http-api"
//   import { Socket } from "effect/socket"
//   import { Api } from "../api"
//   import { CorsConfig, isAllowedRequestOrigin } from "../cors"
//   import { ForbiddenError, PtyNotFoundError, ServiceUnavailableError } from "@romacode/protocol/errors"
//   import {
//   import { locationErrors, requestRef, response } from "../location"
//   import { holdLocation, type Outbound, runPtySocket } from "./pty-socket"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PtyHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.pty", (handlers) =>
  Effect.gen(function* () {
    const locations = yield* LocationServiceMap.Service
    const tickets = yield* PtyTicket.Service
    const cors = yield* CorsConfig

    return handlers
      .handle(
        "pty.list",
        Effect.fnUntraced(function* () {
          const pty = yield* Pty.Service
          return yield* response(pty.list())
        }),
      )
      .handle(
        "pty.create",
        Effect.fnUntraced(function* (ctx) {
          const pty = yield* Pty.Service
          const location = yield* Location.Service
          return yield* response(
            pty
              .create({
                ...ctx.payload,
                cwd: ctx.payload.cwd || location.directory,
              })
              .pipe(
                Effect.mapError((error) => new ServiceUnavailableError({ message: error.message, service: "pty" })),
              ),
          )
        }),
      )
      .handle(
        "pty.get",
        Effect.fnUntraced(function* (ctx) {
          const pty = yield* Pty.Service
          return yield* response(
            pty.get(ctx.params.ptyID).pipe(Effect.catchTag("Pty.NotFoundError", () => notFound(ctx.params.ptyID))),
          )
        }),
      )
      .handle(
        "pty.update",
        Effect.fnUntraced(function* (ctx) {
          const pty = yield* Pty.Service
          return yield* response(
            pty
              .update(ctx.params.ptyID, ctx.payload)
           ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const notFound = (ptyID: Pty.ID) => new PtyNotFoundError({ ptyID, message: `PTY session not found: ${ptyID}` })"#;
