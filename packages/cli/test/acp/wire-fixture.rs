//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/acp/wire-fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { Romacode } from "@romacode/client/effect"
//   import type { RomacodeEventEncoded } from "@romacode/protocol/groups/event"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Command } from "@romacode/schema/command"
//   import { Form } from "@romacode/schema/form"
//   import type { Location } from "@romacode/schema/location"
//   import type { Model } from "@romacode/schema/model"
//   import type { Plugin } from "@romacode/schema/plugin"
//   import type { Provider } from "@romacode/schema/provider"
//   import type { Session } from "@romacode/schema/session"
//   import type { SessionMessage } from "@romacode/schema/session-message"
//   import type { Skill } from "@romacode/schema/skill"
//   import type { TokenUsage } from "@romacode/schema/token-usage"
//   import type { BunRequest } from "bun"
//   import { createTwoFilesPatch } from "diff"
//   import { Duration, Effect, Exit, Logger, Option, Schema, Scope } from "effect"
//   import { FetchHttpClient } from "effect/http"
//   import { ACP } from "../../src/acp/agent"
//   import { ACPTurn } from "../../src/acp/turn"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type WireOptions = String /* {
  readonly fetch?: (request: ServerRequest) => Response | undefined | Promise<Response | undefined>
  readonly onPrompt?: Hook<{
    readonly sessionID: string
    readonly id: string
    readonly text: string
    readonly signal: AbortSignal
  }>
  readonly onInterrupt?: Hook<{ readonly sessionID: string }>
  readonly onFormCancel?: Hook<{ readonly sessionID: string */; // original: type WireOptions = {
  readonly fetch?: (request: ServerRequest) => Response | undefined | Promise<Response | undefined>
  readonly onPrompt?: Hook<{
    readonly sessionID: string
    readonly id: string
    readonly text: string
    readonly signal: AbortSignal
  }>
  readonly onInterrupt?: Hook<{ readonly sessionID: string }>
  readonly onFormCancel?: Hook<{ readonly sessionID: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InitializeOptions {
    pub childSessionUpdates: Option<bool>,
    pub elicitation: Option<bool>,
    pub compaction: Option<String /* CompactionCapabilities | null */>,
}
pub const secondModel_SOURCE: &str = r#"{
  id: "second-model",
  modelID: "second-model",
  providerID: "test",
  name: "Second Model",
  capabilities: { tools: true, input: ["text"], output: ["text"] },
  variants: [{ id: "low" }, { id: "medium" }],
  time: { released: 0 },
  cost: [],
  status: "active",
  enabled: true,
  limit: { context: 200_000, output: 20_000 },
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReviewCommandItem {
    pub name: String,
    pub description: String,
}

pub fn reviewCommand() -> Vec<ReviewCommandItem> {
    vec![
        ReviewCommandItem { name: "review", description: "Review changes" },
    ]
}
// Original TypeScript signature (returns SessionInfo).
pub fn makeSession(_id: String, _input________readonly_cwd___string_____readonly_agent___string_____readonly_model___ModelRef_____readonly_cost___number_____readonly_time___SessionInfo__time_______readonly_parentID___string_____readonly_projectID___string_________: String) {
    // return {
    //     id,
    //     ...(input.parentID ? { parentID: input.parentID } : {}),
    //     projectID: input.projectID ?? "global",
    //     ...(input.agent ? { agent: input.agent } : {}),
    //     ...(input.model ? { model: input.model } : {}),
    //     cost: input.cost ?? 0,
    //     tokens: tokens(0),
    //     time: input.time ?? { created: 0, updated: 0 },
    //     title: `Session ${id}`,
    //     location: { directory: input.cwd ?? "/workspace" },
    //   }
}
pub fn assistantMessage(_id: String, _input: String /* Partial<AssistantMessage> = {} */) {
    // return {
    //     id,
    //     type: "assistant",
    //     agent: "build",
    //     model: { providerID: "test", id: "test-model" },
    //     content: [],
    //     finish: "stop",
    //     tokens: tokens(),
    //     time: { created: 1, completed: 2 },
    //     ...input,
    //   } satisfies SessionMessageInfo
}
// Original TypeScript signature (returns TokenUsageInfo).
pub fn tokens(_value___1: String) {
    // return { input: value, output: value, reasoning: 0, cache: { read: 0, write: 0 } }
}
pub const durableEvent_SOURCE: &str = r#"durable(1)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn ephemeralEvent(_type: Type, _data: String /* EventData<Type> */, _location: LocationRef) {
    // return { id: "", created: 0, type, data, ...(location ? { location } : {}) }
}
pub const delivered_SOURCE: &str = r#"(sessionID: string, inboxID: string) =>
  durableEvent("session.inbox.delivered", { sessionID, inboxID })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const succeeded_SOURCE: &str = r#"(sessionID: string) => durableEvent("session.execution.succeeded", { sessionID })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const interrupted_SOURCE: &str = r#"(sessionID: string) =>
  durableEvent("session.execution.interrupted", { sessionID, reason: "user" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const failed_SOURCE: &str = r#"(sessionID: string, error: EventData<"session.execution.failed">["error"]) =>
  durableEvent("session.execution.failed", { sessionID, error })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns RomacodeEvent[]).
pub fn turn(_sessionID: String, _inboxID: String, ____events__RomacodeEvent__: String) {
    // return [delivered(sessionID, inboxID), ...events, succeeded(sessionID)]
}
pub const textDelta_SOURCE: &str = r#"(sessionID: string, assistantMessageID: string, delta: string, ordinal = 0) =>
  ephemeralEvent("session.text.delta", { sessionID, assistantMessageID, ordinal, delta })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reasoningDelta_SOURCE: &str = r#"(sessionID: string, assistantMessageID: string, delta: string, ordinal = 0) =>
  ephemeralEvent("session.reasoning.delta", { sessionID, assistantMessageID, ordinal, delta })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const stepEnded_SOURCE: &str = r#"(
  sessionID: string,
  assistantMessageID: string,
  input: { readonly finish?: EventData<"session.step.ended">["finish"]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const childCreated_SOURCE: &str = r#"(sessionID: string, parentID: string, title: string) =>
  durableEvent("session.created", {
    sessionID,
    slug: sessionID,
    projectID: "project",
    location: { directory: "/workspace" },
    parentID,
    title,
    version: "test",
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn toolStarted(_sessionID: String, _id: String, _name: String) {
    // return durableEvent("session.tool.input.started", { sessionID, assistantMessageID: "msg_tools", id, name })
}
pub fn toolCalled(_sessionID: String, _id: String, _input: String /* EventData<"session.tool.called">["input"] */) {
    // return durableEvent("session.tool.called", { sessionID, assistantMessageID: "msg_tools", id, input, executed: false })
}
pub fn toolProgress(_sessionID: String, _id: String, _metadata: String /* EventData<"session.tool.progress">["metadata"] */) {
    // return ephemeralEvent("session.tool.progress", { sessionID, assistantMessageID: "msg_tools", id, metadata })
}
pub fn fileDiff(_file: String, _before: String, _after: String, _status: String /* "added" | "deleted" | "modified" = "modified" */) {
    // return { file, patch: createTwoFilesPatch(file, file, before, after), additions: 1, deletions: 1, status }
}
pub fn toolSucceeded(_sessionID: String, _id: String, _metadata: String /* EventData<"session.tool.success">["metadata"] */, _text: String) {
    // return durableEventV2("session.tool.success", {
    //     sessionID,
    //     assistantMessageID: "msg_tools",
    //     id,
    //     metadata,
    //     content: [{ type: "text", text }],
    //     executed: true,
    //   })
}
pub fn toolFailed(_sessionID: String, _id: String, _input: String /* Omit<EventData<"session.tool.failed"> */, __sessionID_____assistantMessageID_____id_____executed__: String) {
    // return durableEventV2("session.tool.failed", {
    //     sessionID,
    //     assistantMessageID: "msg_tools",
    //     id,
    //     executed: true,
    //     ...input,
    //   })
}
pub fn backgroundShell(_sessionID: String, _shellID: String) {
    // return [
    //     toolStarted(sessionID, `call_${shellID}`, "shell"),
    //     toolCalled(sessionID, `call_${shellID}`, { command: "build", background: true }),
    //     toolSucceeded(sessionID, `call_${shellID}`, { shellID, status: "running" }, "backgrounded"),
    //   ]
}
pub fn shellNotice(_sessionID: String, _inboxID: String, _shellID: String, _options_____job__true__: String) {
    // return durableEvent("session.inbox.enqueued", {
    //     sessionID,
    //     inboxID,
    //     item: {
    //       type: "synthetic",
    //       payload: {
    //         text: `<shell id="${shellID}" state="completed">`,
    //         metadata: { source: "shell", shellID, ...(options.job ? { jobID: shellID } : {}) },
    //       },
    //       delivery: "steer",
    //     },
    //   })
}
pub fn permissionAsked(_sessionID: String, _id: String, _input________readonly_action___string_____readonly_resources___EventData__permission_asked____resources_______readonly_metadata___EventData__permission_asked____metadata_______readonly_source_____readonly_type___tool___readonly_messageID__string__readonly_id__string___________: String) {
    // return ephemeralEvent("permission.asked", {
    //     id,
    //     sessionID,
    //     action: input.action ?? "shell",
    //     resources: input.resources ?? ["*"],
    //     metadata: input.metadata ?? { command: "printf hello" },
    //     ...(input.source ? { source: input.source } : {}),
    //   })
}
pub fn enqueued(_sessionID: String, _id: String, _type: String, _payload: String) {
    // return Response.json({ data: { id, sessionID, time: { created: 0 }, type, payload, delivery: "steer" } })
}
// Original TypeScript signature (async in the original).
pub fn startWire(_options: String /* WireOptions = {} */) {
    // const waiters = new Set<() => void>()
    //   const changed = () => waiters.forEach((check) => check())
    //   const server = startServer(options, changed)
    //
    //   const received: AnyMessage[] = []
    //   const updates: SessionNotification[] = []
    //   const permissions: RequestPermissionRequest[] = []
    //   const childUpdates: Array<typeof ChildUpdate.Type> = []
    //   const elicitations: CreateElicitationRequest[] = []
    //   // Client handlers record SDK-validated params; responses wait until they have seen every earlier agent message.
    //   const counts = { sent: 0, handled: 0 }
    //   const handled = <Value>(list: Value[], value: Value) => {
    //     list.push(value)
    //     counts.handled++
    //     changed()
    //   }
    //
    //   const clientToAgent = new TransformStream<Uint8Array, Uint8Array>()
    //   const agentToClient = new TransformStream<Uint8Array, Uint8Array>()
    //   const logs: Array<Pick<Logger.Options<unknown>, "message" | "cause">> = []
    //   const agentScope = Scope.makeUnsafe()
    //   const agentConnection = await Effect.runPromise(
    //     Romacode.make({ baseUrl: server.url }).pipe(
    //       Effect.provide(FetchHttpClient.layer),
    //       Effect.flatMap((client) => ACP.connect(client, ndJsonStream(agentToClient.writable, clientToAgent.readable))),
    //       Scope.provide(agentScope),
    //       (effect) =>
    //         options.cancelDrainTimeout === undefined
    //           ? effect
    //           : Effect.provideService(effect, ACPTurn.CancelDrainTimeout, options.cancelDrainTimeout),
    //       Effect.provide(Logger.layer([Logger.make((log) => logs.push({ message: log.message, cause: log.cause }))])),
    //     ),
    //   )
    //   const clientStream = ndJsonStream(clientToAgent.writable, agentToClient.readable)
    //   const connection = client({ name: "test" })
    //     .onNotification("session/update", (ctx) => handled(updates, ctx.params))
    //     .onNotification("romacode/session/child_update", Schema.decodeUnknownSync(ChildUpdate), (ctx) =>
    //       handled(childUpdates, ctx.params),
    //     )
    //     .onRequest("session/request_permission", (ctx) => {
    //       handled(permissions, ctx.params)
    //       return options.permission?.(ctx.params, ctx.signal) ?? { outcome: { outcome: "cancelled" } }
    //     })
    //     .onRequest("elicitation/create", (ctx) => {
    //       handled(elicitations, ctx.params)
    //       return options.elicitation?.(ctx.params, ctx.signal) ?? { action: "cancel" }
    //     })
    //     .connect({
    //       writable: clientStream.writable,
    //       readable: clientStream.readable.pipeThrough(
    //         new TransformStream<AnyMessage, AnyMessage>({
    //           transform(message, controller) {
    //             received.push(message)
    //             if ("method" in message && !message.method.startsWith("$/")) counts.sent++
    //             controller.enqueue(message)
    //             changed()
    //           },
    //         }),
    //       ),
    //     })
    // // ... (truncated 83 lines)
}
pub type Wire = String /* Awaited<ReturnType<typeof startWire>> */; // original: type Wire = Awaited<ReturnType<typeof startWire>>
// Original TypeScript signature (async in the original).
pub fn startSession(_options: String /* WireOptions & { readonly capabilities?: InitializeOptions } = {} */) {
    // const wire = await startWire(options)
    //   await wire.initialize(options.capabilities)
    //   const session = await wire.newSession()
    //   return Object.assign(wire, { sessionId: session.sessionId })
}
// Original TypeScript signature (async in the original).
pub fn rpcError(_promise: String) {
    // const error = await promise.then(
    //     (result) => {
    //       throw new Error(`expected an ACP error, got ${JSON.stringify(result)}`)
    //     },
    //     (error: unknown) => error,
    //   )
    //   if (!(error instanceof RequestError)) throw error
    //   return { code: error.code, message: error.message, data: error.data }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The fake server sends and stores the wire form of each value.
type RomacodeEvent = RomacodeEventEncoded
type AgentInfo = typeof Agent.Info.Encoded
type CommandInfo = typeof Command.Info.Encoded
type LocationRef = typeof Location.PublicRef.Encoded
type ModelInfo = typeof Model.Info.Encoded
type ModelRef = typeof Model.Ref.Encoded
type PluginInfo = typeof Plugin.Info.Encoded
type ProviderInfo = typeof Provider.Info.Encoded
type SkillInfo = typeof Skill.Info.Encoded
type SessionInfo = typeof Session.Info.Encoded
type SessionMessageInfo = typeof SessionMessage.Info.Encoded
type TokenUsageInfo = typeof TokenUsage.Info.Encoded
type DurableEvent = Extract<RomacodeEvent, { durable: unknown }>
type EphemeralEvent = Exclude<RomacodeEvent, DurableEvent>
type EventData<Type extends RomacodeEvent["type"]> = Extract<RomacodeEvent, { type: Type }>["data"]
type AssistantMessage = Extract<SessionMessageInfo, { type: "assistant" }>

type Events = ReadonlyArray<RomacodeEvent> | void
type Hook<Input> = (input: Input) => Events | Promise<Events>

type ServerRequest = {
  readonly method: string
  readonly path: string
  readonly query: Record<string, string>
  readonly body: unknown
}

const Files = Schema.Array(Schema.Struct({ uri: Schema.String, name: Schema.optional(Schema.String) }))
const Delivery = Schema.optional(Schema.String)
const PromptBody = Schema.Struct({
  id: Schema.String,
  text: Schema.String,
  files: Files,
  skills: Schema.optional(Schema.Array(Schema.Struct({ id: Schema.String }))),
  delivery: Delivery,
  resume: Schema.optional(Schema.Boolean),
})
const CommandBody = Schema.Struct({ name: Schema.String, text: Schema.String, files: Files, delivery: Delivery })
const CompactBody = Schema.Struct({ id: Schema.String })
const SyntheticBody = Schema.Struct({
  text: Schema.String,
  description: Schema.optional(Schema.String),
  delivery: Delivery,
  resume: Schema.optional(Schema.Boolean),
})
const Permissions = Schema.Array(
  Schema.Struct({ action: Schema.String, resource: Schema.String, effect: Schema.Literals(["allow", "deny", "ask"]) }),
)
const Metadata = Schema.Record(Schema.String, Schema.MutableJson)
const CreateBody = Schema.Struct({
  location: Schema.Struct({ directory: Schema.String }),
  permissions: Schema.optional(Permissions),
  metadata: Schema.optional(Metadata),
})
const UpdateBody = Schema.Struct({ permissions: Schema.optional(Permissions), metadata: Schema.optional(Metadata) })
const ModelBody = Schema.Struct({
  model: Schema.Struct({ providerID: Schema.String, id: Schema.String, variant: Schema.optional(Schema.String) }),
})
const AgentBody = Schema.Struct({ agent: Schema.String })
const ReplyBody = Schema.Struct({ decision: Schema.Literals(["once", "always", "reject"]) })
const FormReplyBody = Schema.Struct({ answer: Form.Answer })
const McpBody = Schema.Struct({ config: Schema.Unknown })
const decodeJson = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Unknown))

type Submission =
  | ({ readonly kind: "prompt"; readonly sessionID: string } & typeof PromptBody.Type)
  | ({ readonly kind: "command"; readonly sessionID: string } & typeof CommandBody.Type)
  | ({ readonly kind: "compact"; readonly sessionID: string } & typeof CompactBody.Type)
  | ({ readonly kind: "synthetic"; readonly sessionID: string } & typeof SyntheticBody.Type)

type PromptSubmission = Extract<Submission, { readonly kind: "prompt" }>

type Selection =
  | { readonly sessionID: string; readonly model: typeof ModelBody.Type.model }
  | { readonly sessionID: string; readonly agent: string }

const ChildSession = {
  rootSessionId: Schema.String,
  childSessionId: Schema.String,
  parentSessionId: Schema.String,
  depth: Schema.Number,
  title: Schema.optional(Schema.String),
}
const ChildUpdate = Schema.Union([
  Schema.Struct({
    ...ChildSession,
    type: Schema.Literal("update"),
    update: Schema.StructWithRest(Schema.Struct({ sessionUpdate: Schema.String }), [
      Schema.Record(Schema.String, Schema.Unknown),
    ]),
  }),
  Schema.Struct({
    ...ChildSession,
    type: Schema.Literal("status"),
    status: Schema.Literals(["created", "running", "completed", "failed", "interrupted"]),
    error: Schema.optional(Schema.Struct({ type: Schema.String, message: Schema.String })),
  }),
])

 readonly formID: string }>
  readonly onFormReply?: Hook<FormReply>
  readonly permission?: (
    request: RequestPermissionRequest,
    signal: AbortSignal,
  ) => RequestPermissionResponse | Promise<RequestPermissionResponse>
  readonly elicitation?: (
    request: CreateElicitationRequest,
    signal: AbortSignal,
  ) => CreateElicitationResponse | Promise<CreateElicitationResponse>
  readonly cancelDrainTimeout?: Duration.Input
}

type FormReply = {
  readonly sessionID: string
  readonly formID: string
  readonly answer: typeof FormReplyBody.Type.answer
}

type Catalog = {
  models: ModelInfo[]
  agents: AgentInfo[]
  commands: CommandInfo[]
  skills: SkillInfo[]
  providers: ProviderInfo[]
  plugins: PluginInfo[]
  projectID: string
}

const testModel = {
  id: "test-model",
  modelID: "test-model",
  providerID: "test",
  name: "Test Model",
  capabilities: { tools: true, input: ["text"], output: ["text"] },
  variants: [{ id: "default" }, { id: "high" }],
  time: { released: 0 },
  cost: [],
  status: "active",
  enabled: true,
  limit: { context: 100_000, output: 10_000 },
} satisfies ModelInfo

const buildAgent = {
  id: "build",
  name: "Build",
  request: { settings: {}, headers: {}, body: {} },
  mode: "primary",
  hidden: false,
  permissions: [],
} satisfies AgentInfo

const planAgent = {
  id: "plan",
  name: "Plan",
  description: "Plan first",
  request: { settings: {}, headers: {}, body: {} },
  mode: "primary",
  hidden: false,
  permissions: [],
} satisfies AgentInfo







// The fake server stamps ids and sequence numbers when it sends an event. The wire form types every version as a
// number, so the client's decode is what rejects an event sent under the wrong versi"#;
