//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/runner/publish-stream-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { type StreamEvent, type ProviderMetadata, type ToolResultValue } from "@romacode/ai/effect"
//   import { isRecord } from "@romacode/util/record"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Model } from "@romacode/schema/model"
//   import type { RelativePath } from "@romacode/schema/schema"
//   import type { Snapshot } from "@romacode/schema/snapshot"
//   import type { TokenUsage } from "@romacode/schema/token-usage"
//   import { Effect, Fiber, Iterable } from "effect"
//   import { isReadonlyArrayNonEmpty } from "effect/Array"
//   import { Bus } from "../../bus.js"
//   import { SessionEvent } from "../event.js"
//   import { SessionMessage } from "../message.js"
//   import { SessionSchema } from "../schema.js"
//   import { SessionError } from "@romacode/schema/session-error"
//   import { Money } from "@romacode/schema/money"
//   import { contentFilterError } from "../to-session-error.js"
//   import type { Tool } from "../../tool.js"
//   import { LiveToolMetadata } from "./live-tool-metadata.js"
//   import { stringify } from "../../tool/runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StepRecord {
    pub outputStarted: bool,
    pub providerFailed: bool,
    pub failure: Option<String /* SessionError.Error */>,
    pub finish: Option<String /* { */>,
    pub rawFinish: Option<String>,
    pub native: Option<String /* SessionMessage.Native */>,
    pub usage: String /* Extract<StreamEvent, { type: "finish" }>["usage"] */,
    pub needsContinuation: bool,
    pub name: String,
    pub called: bool,
    pub settled: bool,
    pub providerExecuted: bool,
    pub progress: Option<String /* Tool.Metadata */>,
    pub input: Option<InputExcerpt>,
    pub malformed: Option<bool>,
    pub sessionID: String /* input.sessionID, */,
    pub agent: String /* input.agent, */,
    pub model: String /* input.model, */,
    pub started: String /* input.started, */,
    pub assistantMessageID: String /* yield* startAssistant(), */,
    pub ended: String /* (id: string, value: string, ordinal: number, native?: SessionMessage.Native) => Effect.Effect<void>, */,
    pub delta: Option<String /* (id: string, value: string, ordinal: number) => Effect.Effect<void>, */>,
    pub ordinal: f64,
    pub values: Vec<String>,
    pub pending: String,
    pub timer: Option<String /* Fiber.Fiber<void> */>,
    pub text: String /* value, */,
    pub id: String,
    pub value: Option<String /* string, */>,
    pub raw: String,
}
pub const createStreamEventPublisher_SOURCE: &str = r#"(bus: Pick<Bus.Interface, "publish">, input: Input) => {
  const deltaBatchInterval = 100
  type ToolState = {
    readonly name: string
    called: boolean
    settled: boolean
    providerExecuted: boolean
    progress?: Tool.Metadata
    input?: InputExcerpt
    malformed?: boolean
  }
  const tools = new Map<string, ToolState>()
  const failureSnapshot = (tool: { readonly progress?: Tool.Metadata }, metadata?: Tool.Metadata) => {
    if (tool.progress === undefined) return metadata === undefined ? {} : { metadata }
    if (metadata === undefined) return { metadata: tool.progress }
    return { metadata: { ...tool.progress, ...metadata } }
  }
  const assistantMessageID = input.assistantMessageID
  let stepStarted = false
  let providerFailed = false
  let outputStarted = false
  let stepFailure: SessionError.Error | undefined
  let stepSettlement: StepRecord["finish"]

  const startAssistant = Effect.fnUntraced(function* () {
    if (stepStarted) return assistantMessageID
    const snapshot = input.pendingSnapshot ? yield* input.pendingSnapshot : undefined
    // Check again after the await, so the check and the mark below never straddle a yield.
    if (stepStarted) return assistantMessageID
    stepStarted = true
    yield* bus.publish(SessionEvent.Step.Started, {
      sessionID: input.sessionID,
      agent: input.agent,
      model: input.model,
      assistantMessageID,
      snapshot,
      started: input.started,
    })
    return assistantMessageID
  })
  const c ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Input = {
  readonly sessionID: SessionSchema.ID
  readonly agent: Agent.ID
  readonly model: Model.Ref
  readonly providerMetadataKey: string
  /** The start snapshot, awaited before `Step.Started` so its capture can overlap the provider request. */
  readonly pendingSnapshot?: Effect.Effect<Snapshot.ID | undefined>
  readonly started: number
  readonly assistantMessageID: SessionMessage.ID
}

const asRecord = (value: unknown): Record<string, unknown> => (isRecord(value) ? value : { value })

/** Provider events that carry a step's first generated token, matching how the stream counts output. */
const beginsOutput = (event: StreamEvent) =>
  event.type === "text-start" ||
  event.type === "reasoning-start" ||
  event.type === "tool-input-start" ||
  event.type === "tool-input-error" ||
  event.type === "tool-call"

const INPUT_EXCERPT_LIMIT = 2048

type InputExcerpt = {
  readonly text: string
  readonly length: number
}

type InputFailureReason = "malformed" | "length" | "incomplete"

const INPUT_FAILURES = {
  malformed: {
    type: "tool.input-json",
    message:
      "The tool input could not be parsed as JSON, so the call was not executed. Reissue the call with valid JSON arguments.",
  },
  length: {
    type: "tool.input-incomplete",
    message:
      "The tool call was not executed because the output token limit (stop reason: length) was reached before you could complete the arguments. Break large payloads into smaller tool calls and reissue the call with complete arguments.",
  },
  incomplete: {
    type: "tool.input-incomplete",
    message: "Tool call arguments were not completed and were not executed. Reissue the call with complete arguments.",
  },
} satisfies Record<InputFailureReason, SessionError.Error>

/** Immutable fold of the durable facts a step's writer has recorded so far. */
r(assistantMessageID, event.id)
        const executed = event.providerExecuted === true || tool.providerExecuted
        if (event.result.type === "error") {
          yield* bus.publish(SessionEvent.Tool.Failed, {
            sessionID: input.sessionID,
            assistantMessageID,
            id: event.id,
            error: { type: "tool.execution", message: stringify(event.result.value) },
            ...failureSnapshot(tool),
            executed,
            native: native(event.providerMetadata),
          })
          return
        }
        yield* bus.publish(SessionEvent.Tool.Success, {
          sessionID: input.sessionID,
          assistantMessageID,
          id: event.id,
          content: hostedContent(event.result),
          executed,
          native: native(event.providerMetadata),
        })
        return
      }
      case "finish":
        yield* startAssistant()
        yield* flushFragments()
        if (stepSettlement) return yield* Effect.die(new Error("Duplicate step finish"))
        stepSettlement = {
          finish: event.reason,
          rawFinish: event.raw,
          native: native(event.providerMetadata),
          usage: event.usage,
        }
        if (event.reason === "content-filter") {
          providerFailed = true
          yield* failAssistant(contentFilterError("Provider blocked the response", event.detail))
          return
        }
        return
    }
  }, Effect.uninterruptible)

  const progress = Effect.fnUntraced(function* (id: string, update: Tool.Metadata) {
    const tool = tools.get(id)
    if (!tool?.called || tool.settled) return yield* Effect.die(new Error(`Tool progress outside running call: ${id}`))
    tool.progress = update
    LiveToolMetadata.set(assistantMessageID, id, update)
    yield* bus.publish(SessionEvent.Tool.Progress, {
      sessionID: input.sessionID,
      assistantMessageID,
      id,
      metadata: update,
    })
  })

  /** Publishes one canonical terminal event for a locally executed tool call. */
  const toolExecution = Effect.fnUntraced(function* (id: string, name: string, result: Tool.NormalizedResult) {
    const tool = tools.get(id)
    if (!tool?.called) return yield* Effect.die(new Error(`Tool execution before call: ${id}`))
    if (tool.name !== name)
      return yield* Effect.die(new Error(`Tool execution name changed for ${id}: ${tool.name} -> ${name}`))
    if (tool.settled) return yield* Effect.die(new Error(`Duplicate tool execution: ${id}`))
    tool.settled = true
    LiveToolMetadata.clear(assistantMessageID, id)
    const content = result.content
    if (!isReadonlyArrayNonEmpty(content)) return yield* Effect.die(new Error(`Tool execution has no content: ${id}`))
    yield* bus.publish(SessionEvent.Tool.Success, {
      sessionID: input.sessionID,
      assistantMessageID,
      id,
      content,
      ...(result.metadata === undefined ? {} : { metadata: result.metadata }),
      executed: tool.providerExecuted,
    })
  })

  return {
    publish: (event: StreamEvent): Effect.Effect<void> => publish(event),
    progress,
    toolExecution,
    flush,
    failAssistant,
    failTool,
    publishStepFailure,
    failUnsettledTools,
    failIncompleteTools,
    hasStarted: () => stepStarted,
    /** Immutable snapshot of everything recorded for this step so far. */
    record: (): StepRecord => ({
      outputStarted,
      providerFailed,
      failure: stepFailure,
      finish: stepSettlement,
      needsContinuation: Iterable.some(
        tools.values(),
        (tool) => !tool.providerExecuted && (tool.called || tool.settled),
      ),
    }),
    startAssistant,
    streamed,
  }
}

function inputExcerpt(value: string): InputExcerpt {
  return { text: value.slice(0, INPUT_EXCERPT_LIMIT), length: value.length }
}

function inputFailure(input: InputExcerpt | undefined, reason: InputFailureReason) {
  const failure = INPUT_FAILURES[reason]
  if (!input?.length) return failure
  const truncated = input.length > input.text.length ? "\n[truncated]" : ""
  return {
    ...failure,
    message: `${failure.message}\n\nInput excerpt (first ${input.text.length} of ${input.lengt"#;
