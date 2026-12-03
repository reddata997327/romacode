//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/schema/messages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Option, Schema } from "effect"
//   import { withStatics } from "@romacode/schema/schema"
//   import { Tool } from "@romacode/schema/tool"
//   import {
//   import { ProviderID } from "./ids.js"
//   import { Media } from "../media.js"
//   import { Json } from "../utils/json.js"
//   import { toEntry, type ToolChangesInput } from "../tool.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MessageRole_SOURCE: &str = r#"Schema.Literals(["system", "user", "assistant", "tool"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MessageRole = String /* Schema.Schema.Type<typeof MessageRole> */; // original: type MessageRole = Schema.Schema.Type<typeof MessageRole>
pub type SystemPart = String /* Schema.Schema.Type<typeof systemPartSchema> */; // original: type SystemPart = Schema.Schema.Type<typeof systemPartSchema>
pub const SystemPart_SOURCE: &str = r#"> SystemPart
} = withStatics(systemPartSchema, {
  make: (text: string, options?: Omit<SystemPart, "type" | "text">): SystemPart => ({ type: "text", text, ...options }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextPart = String /* Schema.Schema.Type<typeof textPartSchema> */; // original: type TextPart = Schema.Schema.Type<typeof textPartSchema>
pub const TextPart_SOURCE: &str = r#"> TextPart
} = withStatics(textPartSchema, {
  make: (text: string, options?: Omit<TextPart, "type" | "text">): TextPart => ({ type: "text", text, ...options }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaPart = String /* Schema.Schema.Type<typeof mediaPartSchema> */; // original: type MediaPart = Schema.Schema.Type<typeof mediaPartSchema>
pub type MediaPartInput = String /* Omit<MediaPart, "media"> & {
  readonly media: Media.Input
  readonly mediaType?: string
} */; // original: type MediaPartInput = Omit<MediaPart, "media"> & {
  readonly media: Media.Input
  readonly mediaType?: string
}
pub const MediaPart_SOURCE: &str = r#"withStatics(mediaPartSchema, {
  // Typed through `MediaPartInput` so packages that infer types from `MediaPart` can still emit declarations.
  make: (media: MediaPartInput["media"], options?: Omit<MediaPartInput, "type" | "media">): MediaPart =>
    mediaPart({ type: "media", media, ...options }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolResultValue = String /* Schema.Schema.Type<typeof toolResultValueSchema> */; // original: type ToolResultValue = Schema.Schema.Type<typeof toolResultValueSchema>
pub const ToolResultValue_SOURCE: &str = r#"withStatics(toolResultValueSchema, {
  make: (value: unknown, type: ToolResultValue["type"] = "json"): ToolResultValue => {
    if (isToolResultValue(value)) return value
    if (type === "content") return { type, value: Array.isArray(value) ? value : [] }
    return { type, value }
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolOutput {
    pub structured: String,
    pub content: String /* ReadonlyArray<Tool.Content> */,
}
pub const ToolOutput_SOURCE: &str = r#"withStatics(
  Schema.Struct({
    structured: Schema.Unknown,
    content: Schema.Array(Tool.Content),
  }).annotate({ identifier: "AI.ToolOutput" }),
  {
    make: (structured: unknown, content: ReadonlyArray<Tool.Content> = []): ToolOutput => ({ structured, content }),
    fromResultValue: (result: ToolResultValue): ToolOutput | undefined => {
      switch (result.type) {
        case "json":
          return { structured: result.value, content: [] }
        case "text":
          return { structured: {}, content: [{ type: "text", text: toolResultText(result.value) }] }
        case "content":
          return { structured: {}, content: result.value }
        case "error":
          return undefined
      }
    },
    toResultValue: (output: ToolOutput): ToolResultValue => {
      if (output.content.length === 0) return { type: "json", value: output.structured }
      if (output.content.length === 1 && output.content[0]?.type === "text")
        return { type: "text", value: output.content[0].text }
      return { type: "content", value: output.content }
    },
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ToolCallPart_SOURCE: &str = r#"withStatics(
  Schema.Struct({
    type: Schema.Literal("tool-call"),
    id: Schema.String,
    name: Schema.String,
    namespace: Schema.optional(Schema.String),
    input: Schema.Unknown,
    providerExecuted: Schema.optional(Schema.Boolean),
    cache: Schema.optional(CacheHint),
    providerMetadata: Schema.optional(ProviderMetadata),
  }).annotate({ identifier: "AI.Content.ToolCall" }),
  {
    make: (input: Omit<ToolCallPart, "type">): ToolCallPart => ({ type: "tool-call", ...input }),
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolCallPart = String /* Schema.Schema.Type<typeof ToolCallPart> */; // original: type ToolCallPart = Schema.Schema.Type<typeof ToolCallPart>
pub const ToolResultPart_SOURCE: &str = r#"withStatics(
  Schema.Struct({
    type: Schema.Literal("tool-result"),
    id: Schema.String,
    name: Schema.String,
    namespace: Schema.optional(Schema.String),
    result: ToolResultValue,
    providerExecuted: Schema.optional(Schema.Boolean),
    cache: Schema.optional(CacheHint),
    providerMetadata: Schema.optional(ProviderMetadata),
  }).annotate({ identifier: "AI.Content.ToolResult" }),
  {
    make: (
      input: Omit<ToolResultPart, "type" | "result"> & {
        readonly result: unknown
        readonly resultType?: ToolResultValue["type"]
      },
    ): ToolResultPart => ({
      type: "tool-result",
      id: input.id,
      name: input.name,
      namespace: input.namespace,
      result: ToolResultValue.make(input.result, input.resultType),
      providerExecuted: input.providerExecuted,
      cache: input.cache,
      providerMetadata: input.providerMetadata,
    }),
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolResultPart = String /* Schema.Schema.Type<typeof ToolResultPart> */; // original: type ToolResultPart = Schema.Schema.Type<typeof ToolResultPart>
pub type ReasoningPart = String /* Schema.Schema.Type<typeof reasoningPartSchema> */; // original: type ReasoningPart = Schema.Schema.Type<typeof reasoningPartSchema>
pub const ReasoningPart_SOURCE: &str = r#"> ReasoningPart
} = withStatics(reasoningPartSchema, {
  make: (text: string, options?: Omit<ReasoningPart, "type" | "text">): ReasoningPart => ({
    type: "reasoning",
    text,
    ...options,
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CompactionPart = String /* typeof compactionPartSchema.Type */; // original: type CompactionPart = typeof compactionPartSchema.Type
pub const CompactionPart_SOURCE: &str = r#"withStatics(compactionPartSchema, {
  make: (input: Omit<CompactionPart, "type" | "encrypted" | "text"> & CompactionContent): CompactionPart =>
    Schema.decodeUnknownSync(compactionPartSchema)({ type: "compaction", ...input }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type EffortPart = String /* Schema.Schema.Type<typeof effortPartSchema> */; // original: type EffortPart = Schema.Schema.Type<typeof effortPartSchema>
pub const EffortPart_SOURCE: &str = r#"> EffortPart
} = withStatics(effortPartSchema, {
  make: (input: Omit<EffortPart, "type"> = {}): EffortPart => ({ type: "effort", ...input }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ContentPart_SOURCE: &str = r#"Schema.Union([
  TextPart,
  MediaPart,
  ToolCallPart,
  ToolResultPart,
  ReasoningPart,
  CompactionPart,
  EffortPart,
]).pipe(Schema.toTaggedUnion("type"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ContentPart = String /* Schema.Schema.Type<typeof ContentPart> */; // original: type ContentPart = Schema.Schema.Type<typeof ContentPart>
pub const ToolChanges_SOURCE: &str = r#"Schema.Struct({
  add: Schema.Array(Schema.suspend((): Schema.Codec<ToolEntry> => ToolEntry)),
  remove: Schema.Array(Schema.String),
}).annotate({ identifier: "AI.ToolChanges" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolChanges = String /* Schema.Schema.Type<typeof ToolChanges> */; // original: type ToolChanges = Schema.Schema.Type<typeof ToolChanges>
#[derive(Debug, Clone, Default)]
pub struct SystemMessage {
}

impl SystemMessage {
}
#[derive(Debug, Clone, Default)]
pub struct UserMessage {
}

impl UserMessage {
}
#[derive(Debug, Clone, Default)]
pub struct AssistantMessage {
}

impl AssistantMessage {
}
#[derive(Debug, Clone, Default)]
pub struct ToolMessage {
}

impl ToolMessage {
}
pub type Message = String /* SystemMessage | UserMessage | AssistantMessage | ToolMessage */; // original: type Message = SystemMessage | UserMessage | AssistantMessage | ToolMessage
pub type ContentPartInput = String /* Exclude<ContentPart, MediaPart> | MediaPartInput */; // original: type ContentPartInput = Exclude<ContentPart, MediaPart> | MediaPartInput
pub const Message_SOURCE: &str = r#"withStatics(messageSchema, {
  /** Concatenated text of a message's text parts. */
  text: (message: Message) =>
    contentOf(message)
      .flatMap((part) => (part.type === "text" ? [part.text] : []))
      .join(""),
  /** Concatenated text of an assistant message's reasoning parts. */
  reasoning: (message: AssistantMessage) =>
    message.content.flatMap((part) => (part.type === "reasoning" ? [part.text] : [])).join(""),
  /** The tool calls in an assistant message, provider-executed ones included. */
  toolCalls: (message: AssistantMessage) =>
    message.content.filter((part): part is ToolCallPart => part.type === "tool-call"),
  make,
  user: (input: Message.UserContentInput) => make({ role: "user", content: input }),
  assistant: (input: Message.AssistantContentInput) => make({ role: "assistant", content: input }),
  /**
   * Add an operator-authored instruction at this chronological point in the
   * conversation. This is distinct from the initial `LLMRequest.system`
   * prompt. Keep raw retrieved, tool, and web content out of privileged system
   * updates"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Freeform_SOURCE: &str = r#"Tool.Freeform"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Freeform = String /* Tool.Freeform */; // original: type Freeform = Tool.Freeform
pub type ToolDefinitionInput = String /* Schema.Struct.Type<typeof toolDefinitionFields> */; // original: type ToolDefinitionInput = Schema.Struct.Type<typeof toolDefinitionFields>
#[derive(Debug, Clone, Default)]
pub struct ToolDefinition {
}

impl ToolDefinition {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolNamespace {
    pub type: String /* "namespace" */,
    pub name: String,
    pub description: Option<String>,
    pub tools: String /* ReadonlyArray<ToolEntry> */,
}
pub type ToolNamespaceInput = String /* Omit<ToolNamespace, "type" | "tools"> & {
  readonly tools: ReadonlyArray<ToolEntryInput>
} */; // original: type ToolNamespaceInput = Omit<ToolNamespace, "type" | "tools"> & {
  readonly tools: ReadonlyArray<ToolEntryInput>
}
pub type ToolNamespaceEntryInput = String /* ToolNamespaceInput & { readonly type: "namespace" } */; // original: type ToolNamespaceEntryInput = ToolNamespaceInput & { readonly type: "namespace" }
pub const ToolNamespace_SOURCE: &str = r#"> ToolNamespace
} = withStatics(
  Schema.Struct({
    type: Schema.Literal("namespace"),
    name: Schema.String,
    description: Schema.optional(Schema.UndefinedOr(Schema.String)),
    tools: Schema.Array(Schema.suspend((): Schema.Codec<ToolEntry> => ToolEntry)),
  }).annotate({ identifier: "AI.ToolNamespace" }),
  {
    make: (input: ToolNamespace | ToolNamespaceInput): ToolNamespace => ({
      ...input,
      type: "namespace",
      tools: input.tools.map(ToolEntry.make),
    }),
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolEntry = String /* ToolDefinition | ToolNamespace */; // original: type ToolEntry = ToolDefinition | ToolNamespace
pub type ToolEntryInput = String /* ToolDefinition.Input | ToolNamespaceEntryInput */; // original: type ToolEntryInput = ToolDefinition.Input | ToolNamespaceEntryInput
pub const ToolEntry_SOURCE: &str = r#"> ToolEntry
} = withStatics(
  Schema.Union([ToolDefinition, ToolNamespace]).pipe(
    Schema.toTaggedUnion("type"),
    Schema.annotate({ identifier: "AI.ToolEntry" }),
  ),
  {
    make: (input: ToolEntryInput): ToolEntry =>
      "type" in input && input.type === "namespace" ? ToolNamespace.make(input) : ToolDefinition.make(input),
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolChoice = String /* typeof toolChoiceSchema.Type */; // original: type ToolChoice = typeof toolChoiceSchema.Type
pub const ToolChoice_SOURCE: &str = r#"toolChoiceSchema"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LLMRequest {
    pub system: String /* ReadonlyArray<SystemPart> */,
    pub messages: String /* ReadonlyArray<Message> */,
    pub tools: String /* ReadonlyArray<ToolEntry> */,
    pub toolChoice: Option<ToolChoice>,
    pub cache: Option<CachePolicy>,
    pub affinity: Option<String>,
    pub includeRaw: Option<bool>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const systemPartSchema = Schema.Struct({
  type: Schema.Literal("text"),
  text: Schema.String,
  cache: Schema.optional(CacheHint),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
}).annotate({ identifier: "AI.SystemPart" })
// Typed as a plain codec so the schema's own object `make` doesn't overload this one.
const textPartSchema = Schema.Struct({
  type: Schema.Literal("text"),
  text: Schema.String,
  cache: Schema.optional(CacheHint),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Content.Text" })
const mediaPartSchema = Schema.Struct({
  type: Schema.Literal("media"),
  media: Media.AssetSchema,
  filename: Schema.optional(Schema.String),
  cache: Schema.optional(CacheHint),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Content.Media" })
/** A media part as input: `media` may be plain data, with `mediaType` naming its type when the content can't. */
const mediaPart = (input: MediaPartInput): MediaPart => {
  const { mediaType, ...part } = input
  return { ...part, media: Media.make(input.media, mediaType) }
}

const toolResultValueSchema = Schema.Union([
  Schema.Struct({
    type: Schema.Literal("json"),
    value: Schema.Unknown,
  }),
  Schema.Struct({
    type: Schema.Literal("text"),
    value: Schema.Unknown,
  }),
  Schema.Struct({
    type: Schema.Literal("error"),
    value: Schema.Unknown,
  }),
  Schema.Struct({
    type: Schema.Literal("content"),
    value: Schema.Array(Tool.Content),
  }),
])
  .annotate({ identifier: "AI.ToolResult" })
  .pipe(Schema.toTaggedUnion("type"))
const isToolResultValue = Schema.is(toolResultValueSchema)



const encodeJsonOption = Schema.encodeUnknownOption(Json)

const toolResultText = (value: unknown) => {
  if (typeof value === "string") return value
  return Option.getOrElse(encodeJsonOption(value), () => String(value))
}

const reasoningPartSchema = Schema.Struct({
  type: Schema.Literal("reasoning"),
  text: Schema.String,
  encrypted: Schema.optional(Schema.String),
  cache: Schema.optional(CacheHint),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Content.Reasoning" })
/** A provider-generated context checkpoint, distinct from visible assistant text. */
type CompactionContent =
  | { readonly encrypted: string; readonly text?: never }
  | { readonly text: string | null; readonly encrypted?: never }

const compactionPartSchema = Schema.Struct({
  type: Schema.Literal("compaction"),
  provider: ProviderID,
  id: Schema.optional(Schema.String),
  encrypted: Schema.optional(Schema.String),
  /** Null means the provider failed to produce a summary; prior history must be retained. */
  text: Schema.optional(Schema.NullOr(Schema.String)),
})
  .pipe(
    Schema.refine(
      (part): part is typeof part & CompactionContent => (part.encrypted !== undefined) !== (part.text !== undefined),
      { message: "Compaction requires either encrypted content or a summary" },
    ),
  )
  .annotate({ identifier: "AI.Content.Compaction" })
/** Reasoning effort changed here, from `previous` to `effort`; `undefined` is the model default. */
const effortPartSchema = Schema.Struct({
  type: Schema.Literal("effort"),
  effort: Schema.optional(ReasoningEffort),
  previous: Schema.optional(ReasoningEffort),
}).annotate({ identifier: "AI.Content.Effort" })
/** Tools changed here: `add` appends or redefines tools by name, `remove` drops them by name. */
) {}

) {}

) {}

) {}

export namespace Message {
  export type ContentInput<Part extends { readonly type: string } = ContentPartInput> =
    | string
    | Part
    | ReadonlyArray<Part>
  export type SystemContentInput = ContentInput<TextPart>
  export type UserContentInput = ContentInput<TextPart | MediaPartInput>
  export type AssistantContentInput = ContentInput<
    Exclude<AssistantMessage["content"][number], MediaPart> | MediaPartInput
  >
  type RoleInput<Props, Content> = Omit<Props, "content"> & { readonly content: Content }
  export type SystemInput = RoleInput<
    Omit<ConstructorParameters<typeof SystemMessage>[0], "tools">,
    ContentInput<SystemMessage["content"][number]>
  > & { readonly tools?: ToolChangesInput }
  export type UserInput = RoleInput<ConstructorParameters<typeof UserMessage>[0], UserContentInput>
  export type AssistantInput = RoleInput<ConstructorParameters<typeof AssistantMessage>[0], AssistantContentInput>
  export type ToolInput = RoleInput<
    ConstructorParameters<typeof ToolMessage>[0],
    ToolResultPart | ReadonlyArray<ToolResultPart>
  >
  export type Input = SystemInput | UserInput | AssistantInput | ToolInput
}

const messageSchema = Schema.Union([SystemMessage, UserMessage, AssistantMessage, ToolMessage]).pipe(
  Schema.toTaggedUnion("role"),
  Schema.annotate({ identifier: "AI.Message" }),
)

const isParts = <Part extends { readonly type: string }>(
  input: Part | ReadonlyArray<Part>,
): input is ReadonlyArray<Part> => Array.isArray(input)

const content = <Part extends { readonly type: string }>(
  input: string | Part | ReadonlyArray<Part>,
): Array<TextPart | Part> =>
  typeof input === "string" ? [TextPart.make(input)] : isParts(input) ? [...input] : [input]

function contentWithMedia(input: Message.UserContentInput): UserMessage["content"]
function contentWithMedia(input: Message.AssistantContentInput): AssistantMessage["content"]
function contentWithMedia(input: Message.ContentInput): ReadonlyArray<ContentPart> {
  return content(input).map((part) => (part.type === "media" ? mediaPart(part) : part))
}

function make(input: SystemMessage | Message.SystemInput): SystemMessage
function make(input: UserMessage | Message.UserInput): UserMessage
function make(input: AssistantMessage | Message.AssistantInput): AssistantMessage
function make(input: ToolMessage | Message.ToolInput): ToolMessage
function make(input: Message | Message.Input): Message
function make(input: Message | Message.Input): Message {
  switch (input.rol"#;
