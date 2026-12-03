//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/testing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AI } from "./ai.js"
//   import { TestAI } from "./test-ai.js"
//   import {
//   import {
//   import { Context, Deferred, Effect, Latch, Layer, Queue, Scope, Stream } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Response = String /* | readonly StreamEvent[]
  | Stream.Stream<StreamEvent, AIError>
  | CompactionResponse
  | CompactionCheckpointResponse */; // original: type Response = | readonly StreamEvent[]
  | Stream.Stream<StreamEvent, AIError>
  | CompactionResponse
  | CompactionCheckpointResponse
pub type Gate = String /* Readonly<{ started: Effect.Effect<void> */; // original: type Gate = Readonly<{ started: Effect.Effect<void>
pub type Responder = String /* (request: LLMRequest) => Response */; // original: type Responder = (request: LLMRequest) => Response
pub type TestInterface = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct Test {
}

impl Test {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerOptions {
    pub transformRequest: Option<String /* (request: LLMRequest) => LLMRequest */>,
    pub fallback: Option<Response>,
}
pub const complete_SOURCE: &str = r#"(
  options: FinishDetails & {
    readonly usage?: UsageInput
    readonly providerMetadata?: ProviderMetadata
  },
  ...events: readonly StreamEvent[]
) => [...events, StreamEvent.finish(options)]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const stop_SOURCE: &str = r#"(...events: readonly StreamEvent[]) => complete({ reason: "stop" }, ...events)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolCalls_SOURCE: &str = r#"(...events: readonly StreamEvent[]) => complete({ reason: "tool-calls" }, ...events)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const text_SOURCE: &str = r#"(value: string, id: string) => stop(...textEvents(value, id))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const textWithUsage_SOURCE: &str = r#"(value: string, id: string, inputTokens: number) =>
  complete({ reason: "stop", usage: { inputTokens, nonCachedInputTokens: inputTokens } }, ...textEvents(value, id))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolCall_SOURCE: &str = r#"(id: string, name: string, input: unknown) =>
  toolCalls(StreamEvent.toolCall({ id, name, input }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const failAfter_SOURCE: &str = r#"(error: AIError, ...events: readonly StreamEvent[]) =>
  Stream.fromIterable(events).pipe(Stream.concat(Stream.fail(error)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hangAfter_SOURCE: &str = r#"(...events: readonly StreamEvent[]) => Stream.concat(Stream.fromIterable(events), Stream.never)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const testLayer_SOURCE: &str = r#"(options: LayerOptions = {}) =>
  Layer.effectContext(
    Effect.map(make(options), (test) => Context.make(AI.Service, TestAI.make(test)).pipe(Context.add(Test, test))),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"release: Effect.Effect<void> }>

type ClientInterface = TextOperations

interface Controls {
  /** Returns a snapshot of requests observed at execution time. */
  readonly requests: () => Effect.Effect<readonly LLMRequest[]>
  readonly push: (...responses: readonly Response[]) => Effect.Effect<void>
  /** Replaces the fallback without changing queued responses. */
  readonly always: (response: Response) => Effect.Effect<void>
  /** Answers requests after the one-shot queue is exhausted; receives the original request. */
  readonly serve: (responder: Responder) => Effect.Effect<void>
  /** Waits for request arrivals, not output or completion. */
  readonly wait: (count: number) => Effect.Effect<void>
  readonly gate: () => Effect.Effect<Gate, never, Scope.Scope>
}







const textEvents = (value: string, id: string) => [
  StreamEvent.textStart({ id }),
  StreamEvent.textDelta({ id, text: value }),
  StreamEvent.textEnd({ id }),
]

const make = (options: LayerOptions) =>
  Effect.sync(() => {
    const script = makeScript(options)
    const stream: ClientInterface["stream"] = (request) =>
      Stream.unwrap(
        script.take(request).pipe(
          Effect.map((response) => {
            if (response instanceof CompactionResponse || response instanceof CompactionCheckpointResponse)
              return Stream.die("TestLLM generation requires an event response")
            return Stream.isStream(response) ? response : Stream.fromIterable(response)
          }),
        ),
      )
    function compact(
      request: LLMRequest & Pick<CompactionRequest, "model">,
      options?: EndpointCompactOptions,
    ): Effect.Effect<CompactionResponse, AIError>
    function compact(
      request: LLMRequest & Pick<CheckpointRequest, "model">,
      options: TriggerCompactOptions,
    ): Effect.Effect<CompactionCheckpointResponse, AIError>
    function compact(
      request: LLMRequest,
      options?: EndpointCompactOptions | TriggerCompactOptions,
    ): Effect.Effect<CompactionResponse | CompactionCheckpointResponse, AIError> {
      return script.take(request).pipe(
        Effect.flatMap((response): Effect.Effect<CompactionResponse | CompactionCheckpointResponse> => {
          if (options?.mechanism === "trigger")
            return response instanceof CompactionCheckpointResponse
              ? Effect.succeed(response)
              : Effect.die("TestLLM trigger compaction requires a CompactionCheckpointResponse")
          return response instanceof CompactionResponse
            ? Effect.succeed(response)
            : Effect.die("TestLLM compaction requires a CompactionResponse")
        }),
      )
    }
    return Test.of({
      ...script.controls,
      compact,
      stream,
      generate: generateWith(stream),
    })
  })

/** Provides one shared implementation under `AI` (text only; media groups are not implemented) and the test-control tag. */
/** The response queue, fallback, request log, and gates behind the test controls. */
const makeScript = (options: LayerOptions) => {
  const requests: LLMRequest[] = []
  const responses: Response[] = []
  let started = Deferred.makeUnsafe<void>()
  const initial = options.fallback
  let fallback: Responder | undefined = initial === undefined ? undefined : () => initial
  let activeGate: { readonly started: Queue.Queue<void>; readonly release: Latch.Latch } | undefined
  const wait = (count: number): Effect.Effect<void> =>
    Effect.suspend(() =>
      requests.length >= count ? Effect.void : Deferred.await(started).pipe(Effect.andThen(wait(count))),
    )

  const take = (request: LLMRequest) =>
    Effect.suspend(() => {
      const count = requests.push(options.transformRequest?.(request) ?? request)
      const waiting = started
      started = Deferred.makeUnsafe()
      const gate = activeGate
      try {
        const response = responses.shift() ?? fallback?.(request)
        if (!response) return Effect.die(new Error(`TestLLM has no response for request ${count}`))
        if (!gate) return Effect.succeed(response)
        return Queue.offer(gate.started, undefined).pipe(Effect.andThen(gate.release.await), Effect.as(response))
      } finally {
        // Waiters can resume synchronously; assign the reply and gate before notifying them.
        Deferred.doneUnsafe(waiting, Effect.void)
      }
    })

  const controls: Controls = {
    requests: () => Effect.sync(() => [...requests]),
    push: (...input) =>
      Effect.sync(() => {
        responses.push(...input)
      }),
    always: (response) =>
      Effect.sync(() => {
        fallback = () => response
      }),
    serve: (responder) =>
      Effect.sync(() => {
        fallback = responder
      }),
    wait,
    gate: () =>
      Effect.gen(function* () {
        const gate = {
          started: yield* Effect.acquireRelease(Queue.unbounded<void>(), Queue.shutdown),
          release: yield* Latch.make(),
        }
        activeGate = gate
        const release = Effect.sync(() => {
          if (activeGate === gate) activeGate = undefined
        }).pipe(Effect.andThen(gate.release.open), Effect.asVoid)
        yield* Effect.addFinalizer(() => release)
        return {
          started: Queue.take(gate.started),
          release,
        }
      }),
  }
  return { take, controls }
}"#;
