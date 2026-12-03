//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/turn.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { CancelNotification, PromptRequest, PromptResponse, RequestError } from "@agentclientprotocol/sdk"
//   import type { RomacodeClient, RomacodeEvent } from "@romacode/client/effect"
//   import type { Session } from "@romacode/schema/session"
//   import { TokenUsage } from "@romacode/schema/token-usage"
//   import {
//   import type { Capabilities } from "./capabilities"
//   import { findModel, type ACPCatalog } from "./catalog"
//   import { ACPChild } from "./child"
//   import { ACPClient } from "./client"
//   import { currentModel } from "./config-option"
//   import { ACPConnection } from "./connection"
//   import { ACPElicitation } from "./elicitation"
//   import { ACPError } from "./error"
//   import { ACPPermission } from "./permission"
//   import { ACPPrompt } from "./prompt"
//   import type { ACPSessions, Attached } from "./sessions"
//   import { ACPTranslate } from "./translate"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SteeringRequest = String /* { readonly sessionId: string */; // original: type SteeringRequest = { readonly sessionId: string
pub type SteeringResponse = String /* | { readonly outcome: "injected" }
  | { readonly outcome: "promptRequired" */; // original: type SteeringResponse = | { readonly outcome: "injected" }
  | { readonly outcome: "promptRequired"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub prompt: String /* (input: PromptRequest, signal: AbortSignal) => Effect.Effect<PromptResponse, ACPError.Failure> */,
    pub steer: String /* (input: SteeringRequest) => Effect.Effect<SteeringResponse, ACPError.Failure> */,
    pub cancel: String /* (input: CancelNotification) => Effect.Effect<void> */,
    pub close: String /* (sessionID: string) => Effect.Effect<void, ACPError.Error | RequestError> */,
}
pub const CancelDrainTimeout_SOURCE: &str = r#"Context.Reference<Duration.Input>("@romacode/cli/acp/Turn/CancelDrainTimeout", {
  defaultValue: () => "5 seconds",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const make_SOURCE: &str = r#"Effect.fnUntraced(function* (input: {
  readonly client: RomacodeClient
  readonly connection: ACPConnection.Interface
  readonly sessions: ACPSessions.Interface
  readonly catalog: ACPCatalog.Interface
  readonly capabilities: Ref.Ref<Capabilities>
}) {
  const scope = yield* Effect.scope
  const drainTimeout = yield* CancelDrainTimeout
  const turns = yield* FiberMap.make<string, PromptResponse, ACPError.Failure>()
  const backgrounds = new WeakMap<Attached, Background>()

  const open = Effect.fnUntraced(function* (
    attached: Attached,
    ctx: ACPTranslate.TurnContext,
    state: Ref.Ref<ACPTranslate.TurnState>,
  ) {
    const previous = backgrounds.get(attached)
    if (previous) {
      backgrounds.delete(attached)
      if (previous.fiber) yield* Fiber.interrupt(previous.fiber)
      const inherited = yield* Ref.get(previous.state)
      yield* Ref.set(state, {
        ...ACPTranslate.initial,
        children: inherited.children,
        openChildren: inherited.openChildren,
        shells: inherited.shells,
      })
    }
    // Parented to the service scope"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly prompt: PromptRequest["prompt"] }
 readonly reason: "noRunningTurn" }



/** Core acknowledges an interrupt before its cleanup settles, and its shell tool waits 3s before SIGKILL. */
type Subscription = {
  readonly scope: Scope.Closeable
  readonly events: Queue.Dequeue<RomacodeEvent, unknown>
  readonly askQueue: Queue.Queue<Effect.Effect<void, ACPError.Error | RequestError>>
  readonly settled: Map<string, Deferred.Deferred<void>>
}

type Turn = {
  readonly ctx: ACPTranslate.TurnContext
  readonly state: Ref.Ref<ACPTranslate.TurnState>
  readonly subscription: Subscription
  readonly cancelled: Deferred.Deferred<void>
}

type Background = {
  readonly state: Ref.Ref<ACPTranslate.TurnState>
  readonly fiber?: Fiber.Fiber<unknown, unknown>
}

 the session scope may already be closed.
    const subscriptionScope = yield* Scope.fork(scope)
    const subscription: Subscription = {
      scope: subscriptionScope,
      events: yield* input.client.event
        .subscribe()
        .pipe(Stream.toQueue({ capacity: "unbounded" }), Scope.provide(subscriptionScope)),
      askQueue: yield* Queue.unbounded<Effect.Effect<void, ACPError.Error | RequestError>>(),
      settled: new Map(),
    }
    yield* Queue.take(subscription.askQueue).pipe(
      Effect.flatten,
      Effect.catchCause((cause) =>
        Cause.hasInterruptsOnly(cause) ? Effect.void : Effect.logWarning("ACP ask reply failed", cause),
      ),
      Effect.forever,
      Effect.forkIn(subscriptionScope),
    )
    return { ctx, state, subscription, cancelled: yield* Deferred.make<void>() } satisfies Turn
  })

  const take = (subscription: Subscription) =>
    Queue.take(subscription.events).pipe(
      Effect.catch((error) =>
        Cause.isDone(error) ? Effect.fail(new ACPError.ServerUnavailableError()) : ACPClient.classify(error),
      ),
    )

  const asksSettled = Effect.fnUntraced(function* (subscription: Subscription) {
    const settled = yield* Deferred.make<void>()
    yield* Queue.offer(subscription.askQueue, Deferred.succeed(settled, undefined).pipe(Effect.asVoid))
    yield* Deferred.await(settled)
  })

  const queueAsk = <A>(
    turn: Turn,
    id: string,
    ask: Effect.Effect<A, unknown>,
    fallback: A,
    respond: (outcome: A) => Effect.Effect<void, ACPError.Error | RequestError>,
  ) =>
    Effect.gen(function* () {
      const settled = yield* Deferred.make<void>()
      turn.subscription.settled.set(id, settled)
      yield* Queue.offer(
        turn.subscription.askQueue,
        Effect.uninterruptibleMask((restore) =>
          // The race starts racers in order and stops once one is done, so an earlier cancel never starts the ask.
          restore(
            Deferred.await(turn.cancelled).pipe(
              Effect.as(fallback),
              Effect.raceFirst(Deferred.await(settled).pipe(Effect.as("settled" as const))),
              Effect.raceFirst(ask),
            ),
          ).pipe(
            Effect.tapCauseIf(Cause.hasDies, (cause) => Effect.logWarning("ACP ask failed", cause)),
            Effect.catchCause(() => Effect.succeed(fallback)),
            Effect.flatMap((outcome) => (outcome === "settled" ? Effect.void : respond(outcome))),
          ),
        ).pipe(Effect.withSpan("cli.acp.turn.ask")),
      )
    })

  const interpret = (turn: Turn, output: ACPTranslate.Output) => {
    switch (output._tag) {
      case "SessionUpdate":
        return ACPPermission.withCompletedDiffs(output.update, output.diff, turn.ctx.cwd).pipe(
          Effect.flatMap((update) => input.connection.sessionUpdate({ sessionId: turn.ctx.sessionID, update })),
        )
      case "ChildUpdate":
        return Effect.gen(function* () {
          if (output.update.type !== "update")
            return yield* input.connection.extNotification(ACPChild.UpdateMethod, output.update)
          const update = yield* ACPPermission.withCompletedDiffs(output.update.update, output.diff, turn.ctx.cwd)
          return yield* input.connection.extNotification(ACPChild.UpdateMethod, { ...output.update, update })
        }).pipe(
          Effect.catchCause((cause) =>
            Cause.hasInterruptsOnly(cause) ? Effect.void : Effect.logWarning("ACP child session update failed", cause),
          ),
        )
      case "PermissionAsk": {
        const permission = {
          client: input.client,
          connection: input.connection,
          event: output.event,
          sessionID: output.event.data.sessionID,
          clientSessionID: turn.ctx.sessionID,
          cwd: turn.ctx.cwd,
          tool: output.tool,
          child: output.child,
        }
        return queueAsk(turn, output.event.data.id, ACPPermission.ask(permission), "reject", (decision) =>
          ACPPermission.respond(permission, decision),
        )
      }
      case "FormAsk":
        return Effect.gen(function* () {
          const capabilities = yield* Ref.get(input.capabilities)
          const requestedSchema = ACPElicitation.requestedSchema(output.form, capabilities)
          if (!requestedSchema) return yield* ACPElicitation.cancelUnshown(input.client, output.form)
          const elicitation = {
            client: input.client,
            connection: input.connection,
            form: output.form,
            requestedSchema,
            clientSessionID: turn.ctx.sessionID,
            child: output.child,
            toolCallSent: !output.child || ACPTranslate.projectChild(turn.ctx, output.child),
          }
          yield* queueAsk(turn, output.form.id, ACPElicitation.ask(elicitation), "cancel", (outcome) =>
            ACPElicitation.respond(elicitation, outcome),
          )
        })
      case "AskSettled":
        return Effect.suspend(() => {
          const settled = turn.subscription.settled.get(output.id)
          turn.subscription.settled.delete(output.id)
          return settled ? Deferred.succeed(settled, undefined) : Effect.void
        })
    }
  }

  const advance = Effect.fnUntraced(function* (tur"#;
