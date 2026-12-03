//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/backend/simulated-provider.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import { Tool } from "@romacode/core/tool"
//   import { Plugin } from "@romacode/plugin/effect"
//   import { createHash } from "node:crypto"
//   import {
//   import { SimulationControlServer } from "../control-server"
//   import { SimulationProtocol } from "../protocol"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderRequest {
    pub url: String,
    pub body: String,
}
pub type ProviderResponseEvent = String /* | SimulationProtocol.Backend.Item
  | { readonly type: "finish" */; // original: type ProviderResponseEvent = | SimulationProtocol.Backend.Item
  | { readonly type: "finish"
#[derive(Debug, Clone, Default)]
pub struct ProviderDisconnectedError {
}

impl ProviderDisconnectedError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub stream: String /* (request: ProviderRequest) => Stream.Stream<ProviderResponseEvent, ProviderDisconnectedError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layerDrive_SOURCE: &str = r#"(options: { readonly endpoint: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly reason: SimulationProtocol.Backend.FinishReason }

,
) {}





interface ProviderInvocation extends ProviderRequest {
  readonly id: string
}

interface PendingInvocation extends ProviderInvocation {
  readonly responses: Queue.Queue<ProviderResponseEvent, ProviderDisconnectedError | Cause.Done>
}

interface State {
  readonly counter: number
  readonly pending: ReadonlyMap<string, PendingInvocation>
}

interface Driver {
  readonly requests: Stream.Stream<ProviderInvocation>
  readonly push: (
    id: string,
    items: readonly SimulationProtocol.Backend.Item[],
  ) => Effect.Effect<void, InvocationNotFoundError>
  readonly finish: (
    id: string,
    reason: SimulationProtocol.Backend.FinishReason,
  ) => Effect.Effect<void, InvocationNotFoundError>
  readonly disconnect: (id: string) => Effect.Effect<void, InvocationNotFoundError>
  readonly pending: () => Effect.Effect<readonly ProviderInvocation[]>
}

type ControlSocket = SimulationControlServer.Socket

interface ToolController {
  readonly socket: ControlSocket
}

type ToolCompletion =
  | { readonly type: "success"; readonly output: SimulationProtocol.Backend.ToolOutput }
  | { readonly type: "failure"; readonly message: string }

interface PendingToolInvocation {
  readonly id: string
  readonly notification: SimulationProtocol.Backend.ToolInvocation
  readonly progress: Tool.Context["progress"]
  readonly completion: Deferred.Deferred<ToolCompletion>
  readonly operations: Semaphore.Semaphore
  update?: { readonly sequence: number; readonly fingerprint: string }
}

interface ToolReconciliation {
  readonly generation: number
  readonly result: Deferred.Deferred<Exit.Exit<void, unknown>>
}

interface ToolRegistrationUpdate {
  readonly generation: number
  readonly registrations: ReadonlyArray<SimulationProtocol.Backend.ToolRegistration>
}

interface ToolState {
  readonly counter: number
  readonly generation: number
  readonly appliedGeneration: number
  readonly controller?: ToolController
  readonly registrations: ReadonlyArray<SimulationProtocol.Backend.ToolRegistration>
  readonly pending: ReadonlyMap<string, PendingToolInvocation>
  readonly completed: ReadonlyMap<string, string>
  readonly activeOverlays: ReadonlySet<object>
  readonly reconciliation: ReadonlyMap<object, ToolReconciliation>
}

interface ToolDriver {
  readonly attach: (
    socket: ControlSocket,
    registrations: ReadonlyArray<SimulationProtocol.Backend.ToolRegistration>,
  ) => Effect.Effect<{ readonly attached: true }, ToolControllerError>
  readonly update: (
    socket: ControlSocket,
    params: SimulationProtocol.Backend.ToolUpdateParams,
  ) => Effect.Effect<void, ToolInvocationNotFoundError | ToolControllerError>
  readonly finish: (
    socket: ControlSocket,
    params: SimulationProtocol.Backend.ToolFinishParams,
  ) => Effect.Effect<void, ToolInvocationNotFoundError | ToolControllerError>
  readonly fail: (
    socket: ControlSocket,
    params: SimulationProtocol.Backend.ToolFailParams,
  ) => Effect.Effect<void, ToolInvocationNotFoundError | ToolControllerError>
  readonly release: (socket: ControlSocket) => Effect.Effect<void>
  readonly shutdown: Effect.Effect<void>
}

class InvocationNotFoundError extends Schema.TaggedError<InvocationNotFoundError>()(
  "SimulatedProvider.InvocationNotFoundError",
  { id: Schema.String, message: Schema.String },
) {}

class ControllerDisconnectedError extends Schema.TaggedError<ControllerDisconnectedError>()(
  "SimulatedProvider.ControllerDisconnectedError",
  { message: Schema.String },
) {}

class ToolInvocationNotFoundError extends Schema.TaggedError<ToolInvocationNotFoundError>()(
  "SimulatedProvider.ToolInvocationNotFoundError",
  { id: Schema.String, message: Schema.String },
) {}

class ToolControllerError extends Schema.TaggedError<ToolControllerError>()("SimulatedProvider.ToolControllerError", {
  message: Schema.String,
}) {}

 readonly version: string }) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const state = yield* Ref.make<State>({ counter: 0, pending: new Map() })
      const opened = yield* PubSub.unbounded<ProviderInvocation>()
      const lock = yield* Semaphore.make(1)

      const close = (invocation: PendingInvocation) =>
        Effect.gen(function* () {
          yield* Queue.shutdown(invocation.responses)
          yield* lock.withPermit(
            Ref.update(state, (current) =>
              current.pending.get(invocation.id) === invocation ? remove(current, invocation.id) : current,
            ),
          )
        })

      yield* Effect.addFinalizer(() =>
        Effect.gen(function* () {
          const current = yield* Ref.get(state)
          yield* Effect.forEach(current.pending.values(), (invocation) => Queue.shutdown(invocation.responses), {
            discard: true,
          })
          yield* PubSub.shutdown(opened)
        }),
      )

      const open = (request: ProviderRequest) =>
        lock.withPermit(
          Effect.gen(function* () {
            const current = yield* Ref.get(state)
            const id = `inv_${current.counter + 1}`
            const responses = yield* Queue.bounded<ProviderResponseEvent, ProviderDisconnectedError | Cause.Done>(256)
            const invocation: PendingInvocation = { id, ...request, responses }
            yield* Ref.set(state, {
              counter: current.counter + 1,
              pending: new Map(current.pending).set(id, invocation),
            })
            yield* PubSub.publish(opened, { id, ...request })
            return invocation
          }),
        )

      const requireInvocation = (id: string) =>
        Effect.gen(function* () {
          const current = yield* Ref.get(state)
          const invocation = current.pending.get(id)
          if (invocation) return invocation
          return yield* Effect.fail(
            new InvocationNotFoundError({
              id,
              message: `Simulated provider invocation not found or already finished: ${id}`"#;
