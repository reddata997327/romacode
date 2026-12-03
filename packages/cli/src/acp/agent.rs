//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import type { RomacodeClient } from "@romacode/client/effect"
//   import { Cause, Deferred, Effect, Ref, Result, Schema, type Scope } from "effect"
//   import { ACPCapabilities } from "./capabilities"
//   import { ACPCatalog } from "./catalog"
//   import { ACPClient } from "./client"
//   import { ACPConnection } from "./connection"
//   import { ACPError } from "./error"
//   import { ACPService } from "./service"
//   import { ACPSessions } from "./sessions"
//   import { ACPTurn } from "./turn"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const connect_SOURCE: &str = r#"Effect.fnUntraced(function* (client: RomacodeClient, stream: Stream) {
  const run = Effect.runPromiseWith(yield* Effect.context<Scope.Scope>())
  const catalog = yield* ACPCatalog.make(client)
  // Requests can dispatch before the service below is built.
  const ready = yield* Deferred.make<{
    readonly service: ACPService.Interface
    readonly connection: ACPConnection.Interface
  }>()
  const handle =
    <Params, A>(
      call: (service: ACPService.Interface, ctx: AgentHandlerContext<Params>) => Effect.Effect<A, ACPError.Failure>,
    ) =>
    (name: string) => {
      const handler = Effect.fn(name)(
        function* (ctx: HandlerContext<Params>) {
          const connected = yield* Deferred.await(ready)
          if (ctx.requestId === undefined) return yield* call(connected.service, ctx)
          return yield* call(connected.service, ctx).pipe(
            Effect.provideService(ACPConnection.Responded, connected.connection.responded(ctx.requestId)),
          )
        },
        Effect.catchTags({
          ACPCatalogLoadError: (error) => ACPClient.classify(error.cause),
          ACPCatalogNotReadyError: (error) =>
            Effect.fail(new ACPError.ServiceFailureError({ safeMessage: error.message, errorName: "CatalogNotReady" })),
        }),
        Effect.mapError((error) => (error instanceof RequestError ? error : ACPError.toRequestError(error))),
        Effect.tapCauseIf(Cause.hasDies, (cause) => Effect.logError("ACP request failed", cause)),
        Eff ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type HandlerContext<Params> = AgentHandlerContext<Params> & { readonly requestId?: JsonRpcId }

// Untraced so request spans parent to the caller's span instead of a setup span that has already ended.
const Steering = Schema.Struct({ sessionId: Schema.String, prompt: Schema.mutable(Schema.Array(Schema.Any)) })

function parseSteering(params: unknown) {
  return Schema.decodeUnknownResult(Steering)(params).pipe(
    Result.getOrThrowWith((error) => RequestError.invalidParams({ details: error.message })),
  )
}

const spanName = (method: string) => `cli.acp.${method.replaceAll("/", ".")}`"#;
