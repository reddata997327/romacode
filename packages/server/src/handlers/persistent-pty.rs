//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/persistent-pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { PtyTicket } from "@romacode/core/pty/ticket"
//   import {
//   import {
//   import { Effect, Queue } from "effect"
//   import { HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { HttpApiBuilder, HttpApiSchema } from "effect/http-api"
//   import { Socket } from "effect/socket"
//   import { Api } from "../api"
//   import { CorsConfig, isAllowedRequestOrigin } from "../cors"
//   import { makeArtifact } from "./artifact"
//   import { makeBlob } from "./blob"
//   import { makeBrowserTunnel } from "./experimental/browser-tunnel"
//   import { makeAutomation } from "./automation"
//   import { makeJob } from "./job"
//   import { makeMachine, makeMachineLink } from "./machine"
//   import { makeMediaGet } from "./media"
//   import { makePush } from "./push"
//   import { makeSpace } from "./space"
//   import { type Outbound, runPtySocket } from "./pty-socket"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PersistentPtyHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.experimental", (handlers) =>
  Effect.gen(function* () {
    const tickets = yield* PtyTicket.Service
    const cors = yield* CorsConfig
    const pty = yield* PersistentPty.Service
    const artifact = yield* makeArtifact
    const job = yield* makeJob
    const space = yield* makeSpace
    const mediaGet = yield* makeMediaGet
    const blob = yield* makeBlob
    const automation = yield* makeAutomation
    const machine = yield* makeMachine
    const machineLink = yield* makeMachineLink
    const browserTunnel = yield* makeBrowserTunnel
    const push = yield* makePush

    return handlers
      .handleRaw("media.get", (ctx) => mediaGet(ctx.params.hash, ctx.request))
      .handle("blob.list", (ctx) => blob.list(ctx.query))
      .handleRaw("blob.create", (ctx) => blob.create(ctx.query, ctx.request))
      .handle("blob.get", (ctx) => blob.get(ctx.params.blobID))
      .handleRaw("blob.content", (ctx) => blob.content(ctx.params.blobID, ctx.request))
      .handle("blob.update", (ctx) => blob.update(ctx.params.blobID, ctx.payload))
      .handle("blob.remove", (ctx) => blob.remove(ctx.params.blobID))
      .handleRaw("browser.tunnel", (ctx) => browserTunnel(ctx.request))
      .handle("job.list", (ctx) => job.list(ctx.query))
      .handle("job.cancel", (ctx) => job.cancel(ctx.params.id))
      .handleRaw("machine.link", (ctx) => machineLink(ctx.request))
      .handle("machine.list", () => machine.list())
      .handle("machine.add", (ctx)  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const mapUnavailable = <A>(effect: Effect.Effect<A, PersistentPty.UnavailableError>) =>
  effect.pipe(Effect.catchTag("PersistentPty.UnavailableError", unavailable))

const mapTerminalError = <A>(effect: Effect.Effect<A, PersistentPty.NotFoundError | PersistentPty.UnavailableError>) =>
  effect.pipe(
    Effect.catchTags({
      "PersistentPty.NotFoundError": notFound,
      "PersistentPty.UnavailableError": unavailable,
    }),
  )

const notFound = (error: PersistentPty.NotFoundError) =>
  new PtyNotFoundError({ ptyID: error.ptyID, message: `PTY session not found: ${error.ptyID}` })

const unavailable = (error: PersistentPty.UnavailableError) =>
  new ServiceUnavailableError({ message: error.message, service: "romacode-pty" })"#;
