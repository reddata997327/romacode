//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/v1/session.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, Types } from "effect"
//   import { durable, ephemeral, inventory } from "../event.js"
//   import { Project } from "../project.js"
//   import { Provider } from "../provider.js"
//   import { Model } from "../model.js"
//   import { NonNegativeInt, optional, statics } from "../schema.js"
//   import { ascending } from "../identifier.js"
//   import { SessionID } from "../session-id.js"
//   import { WorkspaceID } from "../workspace-id.js"
//   import { PermissionV1 } from "./permission.js"
//   import { FileDiff } from "../file-diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MessageID_SOURCE: &str = r#"Schema.String.check(Schema.isStartingWith("msg")).pipe(
  Schema.brand("SessionV1.MessageID"),
  statics((schema) => ({ ascending: (id?: string) => schema.make(id ?? "msg_" + ascending()) })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MessageID = String /* typeof MessageID.Type */; // original: type MessageID = typeof MessageID.Type
pub const PartID_SOURCE: &str = r#"Schema.String.check(Schema.isStartingWith("prt")).pipe(
  Schema.brand("SessionV1.PartID"),
  statics((schema) => ({ ascending: (id?: string) => schema.make(id ?? "prt_" + ascending()) })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PartID = String /* typeof PartID.Type */; // original: type PartID = typeof PartID.Type
pub const OutputLengthError_SOURCE: &str = r#"namedError("MessageOutputLengthError", {})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const AuthError_SOURCE: &str = r#"namedError("ProviderAuthError", {
  providerID: Schema.String,
  message: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const AbortedError_SOURCE: &str = r#"namedError("MessageAbortedError", { message: Schema.String })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const StructuredOutputError_SOURCE: &str = r#"namedError("StructuredOutputError", {
  message: Schema.String,
  retries: NonNegativeInt,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const APIError_SOURCE: &str = r#"namedError("APIError", {
  message: Schema.String,
  statusCode: Schema.optional(NonNegativeInt),
  isRetryable: Schema.Boolean,
  responseHeaders: Schema.optional(Schema.Record(Schema.String, Schema.String)),
  responseBody: Schema.optional(Schema.String),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.String)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type APIError = String /* Schema.Schema.Type<typeof APIError.Schema> */; // original: type APIError = Schema.Schema.Type<typeof APIError.Schema>
pub const ContextOverflowError_SOURCE: &str = r#"namedError("ContextOverflowError", {
  message: Schema.String,
  responseBody: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ContentFilterError_SOURCE: &str = r#"namedError("ContentFilterError", {
  message: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct OutputFormatText {
}

impl OutputFormatText {
}
#[derive(Debug, Clone, Default)]
pub struct OutputFormatJsonSchema {
}

impl OutputFormatJsonSchema {
}
pub const Format_SOURCE: &str = r#"Schema.Union([OutputFormatText, OutputFormatJsonSchema]).annotate({
  discriminator: "type",
  identifier: "SessionV1.OutputFormat",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OutputFormat = String /* Schema.Schema.Type<typeof Format> */; // original: type OutputFormat = Schema.Schema.Type<typeof Format>
pub const SnapshotPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("snapshot"),
  snapshot: Schema.String,
}).annotate({ identifier: "SessionV1.SnapshotPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SnapshotPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof SnapshotPart>> */; // original: type SnapshotPart = Types.DeepMutable<Schema.Schema.Type<typeof SnapshotPart>>
pub const PatchPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("patch"),
  hash: Schema.String,
  files: Schema.Array(Schema.String),
}).annotate({ identifier: "SessionV1.PatchPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PatchPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof PatchPart>> */; // original: type PatchPart = Types.DeepMutable<Schema.Schema.Type<typeof PatchPart>>
pub const TextPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("text"),
  text: Schema.String,
  synthetic: Schema.optional(Schema.Boolean),
  ignored: Schema.optional(Schema.Boolean),
  time: Schema.optional(
    Schema.Struct({
      start: NonNegativeInt,
      end: Schema.optional(NonNegativeInt),
    }),
  ),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
}).annotate({ identifier: "SessionV1.TextPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof TextPart>> */; // original: type TextPart = Types.DeepMutable<Schema.Schema.Type<typeof TextPart>>
pub const ReasoningPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("reasoning"),
  text: Schema.String,
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
  time: Schema.Struct({
    start: NonNegativeInt,
    end: Schema.optional(NonNegativeInt),
  }),
}).annotate({ identifier: "SessionV1.ReasoningPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof ReasoningPart>> */; // original: type ReasoningPart = Types.DeepMutable<Schema.Schema.Type<typeof ReasoningPart>>
pub const Range_SOURCE: &str = r#"Schema.Struct({
  start: Schema.Struct({ line: NonNegativeInt, character: NonNegativeInt }),
  end: Schema.Struct({ line: NonNegativeInt, character: NonNegativeInt }),
}).annotate({ identifier: "SessionV1.Range" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Range = String /* typeof Range.Type */; // original: type Range = typeof Range.Type
pub const FileSource_SOURCE: &str = r#"Schema.Struct({
  ...filePartSourceBase,
  type: Schema.Literal("file"),
  path: Schema.String,
}).annotate({ identifier: "SessionV1.FileSource" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SymbolSource_SOURCE: &str = r#"Schema.Struct({
  ...filePartSourceBase,
  type: Schema.Literal("symbol"),
  path: Schema.String,
  range: Range,
  name: Schema.String,
  kind: NonNegativeInt,
}).annotate({ identifier: "SessionV1.SymbolSource" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ResourceSource_SOURCE: &str = r#"Schema.Struct({
  ...filePartSourceBase,
  type: Schema.Literal("resource"),
  clientName: Schema.String,
  uri: Schema.String,
}).annotate({ identifier: "SessionV1.ResourceSource" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const FilePartSource_SOURCE: &str = r#"Schema.Union([FileSource, SymbolSource, ResourceSource]).annotate({
  discriminator: "type",
  identifier: "SessionV1.FilePartSource",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const FilePart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("file"),
  mime: Schema.String,
  filename: Schema.optional(Schema.String),
  url: Schema.String,
  source: Schema.optional(FilePartSource),
}).annotate({ identifier: "SessionV1.FilePart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FilePart = String /* Types.DeepMutable<Schema.Schema.Type<typeof FilePart>> */; // original: type FilePart = Types.DeepMutable<Schema.Schema.Type<typeof FilePart>>
pub const AgentPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("agent"),
  name: Schema.String,
  source: Schema.optional(
    Schema.Struct({
      value: Schema.String,
      start: NonNegativeInt,
      end: NonNegativeInt,
    }),
  ),
}).annotate({ identifier: "SessionV1.AgentPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AgentPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof AgentPart>> */; // original: type AgentPart = Types.DeepMutable<Schema.Schema.Type<typeof AgentPart>>
pub const CompactionPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("compaction"),
  auto: Schema.Boolean,
  overflow: Schema.optional(Schema.Boolean),
  tail_start_id: Schema.optional(MessageID),
}).annotate({ identifier: "SessionV1.CompactionPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CompactionPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof CompactionPart>> */; // original: type CompactionPart = Types.DeepMutable<Schema.Schema.Type<typeof CompactionPart>>
pub const SubtaskPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("subtask"),
  prompt: Schema.String,
  description: Schema.String,
  agent: Schema.String,
  model: Schema.optional(
    Schema.Struct({
      providerID: Provider.ID,
      modelID: Model.ID,
    }),
  ),
  command: Schema.optional(Schema.String),
}).annotate({ identifier: "SessionV1.SubtaskPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SubtaskPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof SubtaskPart>> */; // original: type SubtaskPart = Types.DeepMutable<Schema.Schema.Type<typeof SubtaskPart>>
pub const RetryPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("retry"),
  attempt: NonNegativeInt,
  error: APIError.EffectSchema,
  time: Schema.Struct({
    created: NonNegativeInt,
  }),
}).annotate({ identifier: "SessionV1.RetryPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RetryPart = String /* Omit<Types.DeepMutable<Schema.Schema.Type<typeof RetryPart>>, "error"> & {
  error: APIError
} */; // original: type RetryPart = Omit<Types.DeepMutable<Schema.Schema.Type<typeof RetryPart>>, "error"> & {
  error: APIError
}
pub const StepStartPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("step-start"),
  snapshot: Schema.optional(Schema.String),
}).annotate({ identifier: "SessionV1.StepStartPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StepStartPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof StepStartPart>> */; // original: type StepStartPart = Types.DeepMutable<Schema.Schema.Type<typeof StepStartPart>>
pub const StepFinishPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("step-finish"),
  reason: Schema.String,
  snapshot: Schema.optional(Schema.String),
  cost: Schema.Finite,
  tokens: Schema.Struct({
    total: Schema.optional(Schema.Finite),
    input: Schema.Finite,
    output: Schema.Finite,
    reasoning: Schema.Finite,
    cache: Schema.Struct({
      read: Schema.Finite,
      write: Schema.Finite,
    }),
  }),
}).annotate({ identifier: "SessionV1.StepFinishPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StepFinishPart = String /* Types.DeepMutable<Schema.Schema.Type<typeof StepFinishPart>> */; // original: type StepFinishPart = Types.DeepMutable<Schema.Schema.Type<typeof StepFinishPart>>
pub const ToolStatePending_SOURCE: &str = r#"Schema.Struct({
  status: Schema.Literal("pending"),
  input: Schema.Record(Schema.String, Schema.Any),
  raw: Schema.String,
}).annotate({ identifier: "SessionV1.ToolStatePending" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolStatePending = String /* Types.DeepMutable<Schema.Schema.Type<typeof ToolStatePending>> */; // original: type ToolStatePending = Types.DeepMutable<Schema.Schema.Type<typeof ToolStatePending>>
pub const ToolStateRunning_SOURCE: &str = r#"Schema.Struct({
  status: Schema.Literal("running"),
  input: Schema.Record(Schema.String, Schema.Any),
  title: Schema.optional(Schema.String),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
  time: Schema.Struct({
    start: NonNegativeInt,
  }),
}).annotate({ identifier: "SessionV1.ToolStateRunning" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolStateRunning = String /* Types.DeepMutable<Schema.Schema.Type<typeof ToolStateRunning>> */; // original: type ToolStateRunning = Types.DeepMutable<Schema.Schema.Type<typeof ToolStateRunning>>
pub const ToolStateCompleted_SOURCE: &str = r#"Schema.Struct({
  status: Schema.Literal("completed"),
  input: Schema.Record(Schema.String, Schema.Any),
  output: Schema.String,
  title: Schema.String,
  metadata: Schema.Record(Schema.String, Schema.Any),
  time: Schema.Struct({
    start: NonNegativeInt,
    end: NonNegativeInt,
    compacted: Schema.optional(NonNegativeInt),
  }),
  attachments: Schema.optional(Schema.Array(FilePart)),
}).annotate({ identifier: "SessionV1.ToolStateCompleted" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolStateCompleted = String /* Types.DeepMutable<Schema.Schema.Type<typeof ToolStateCompleted>> */; // original: type ToolStateCompleted = Types.DeepMutable<Schema.Schema.Type<typeof ToolStateCompleted>>
pub const ToolStateError_SOURCE: &str = r#"Schema.Struct({
  status: Schema.Literal("error"),
  input: Schema.Record(Schema.String, Schema.Any),
  error: Schema.String,
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
  time: Schema.Struct({
    start: NonNegativeInt,
    end: NonNegativeInt,
  }),
}).annotate({ identifier: "SessionV1.ToolStateError" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolStateError = String /* Types.DeepMutable<Schema.Schema.Type<typeof ToolStateError>> */; // original: type ToolStateError = Types.DeepMutable<Schema.Schema.Type<typeof ToolStateError>>
pub const ToolState_SOURCE: &str = r#"Schema.Union([
  ToolStatePending,
  ToolStateRunning,
  ToolStateCompleted,
  ToolStateError,
]).annotate({
  discriminator: "status",
  identifier: "SessionV1.ToolState",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolState = String /* ToolStatePending | ToolStateRunning | ToolStateCompleted | ToolStateError */; // original: type ToolState = ToolStatePending | ToolStateRunning | ToolStateCompleted | ToolStateError
pub const ToolPart_SOURCE: &str = r#"Schema.Struct({
  ...partBase,
  type: Schema.Literal("tool"),
  callID: Schema.String,
  tool: Schema.String,
  state: ToolState,
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
}).annotate({ identifier: "SessionV1.ToolPart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolPart = String /* Omit<Types.DeepMutable<Schema.Schema.Type<typeof ToolPart>>, "state"> & {
  state: ToolState
} */; // original: type ToolPart = Omit<Types.DeepMutable<Schema.Schema.Type<typeof ToolPart>>, "state"> & {
  state: ToolState
}
pub const User_SOURCE: &str = r#"Schema.Struct({
  ...messageBase,
  role: Schema.Literal("user"),
  time: Schema.Struct({
    created: Timestamp,
  }),
  format: Schema.optional(Format),
  summary: Schema.optional(
    Schema.Struct({
      title: Schema.optional(Schema.String),
      body: Schema.optional(Schema.String),
      diffs: Schema.Array(FileDiff.LegacyInfo),
    }),
  ),
  agent: Schema.String,
  model: Schema.Struct({
    providerID: Provider.ID,
    modelID: Model.ID,
    variant: Schema.optional(Schema.String),
  }),
  system: Schema.optional(Schema.String),
  tools: Schema.optional(Schema.Record(Schema.String, Schema.Boolean)),
}).annotate({ identifier: "SessionV1.UserMessage" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type User = String /* Types.DeepMutable<Schema.Schema.Type<typeof User>> */; // original: type User = Types.DeepMutable<Schema.Schema.Type<typeof User>>
pub const Part_SOURCE: &str = r#"Schema.Union([
  TextPart,
  SubtaskPart,
  ReasoningPart,
  FilePart,
  ToolPart,
  StepStartPart,
  StepFinishPart,
  SnapshotPart,
  PatchPart,
  AgentPart,
  RetryPart,
  CompactionPart,
]).annotate({ discriminator: "type", identifier: "SessionV1.Part" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Part = String /* | TextPart
  | SubtaskPart
  | ReasoningPart
  | FilePart
  | ToolPart
  | StepStartPart
  | StepFinishPart
  | SnapshotPart
  | PatchPart
  | AgentPart
  | RetryPart
  | CompactionPart */; // original: type Part = | TextPart
  | SubtaskPart
  | ReasoningPart
  | FilePart
  | ToolPart
  | StepStartPart
  | StepFinishPart
  | SnapshotPart
  | PatchPart
  | AgentPart
  | RetryPart
  | CompactionPart
pub const TextPartInput_SOURCE: &str = r#"Schema.Struct({
  id: Schema.optional(PartID),
  type: Schema.Literal("text"),
  text: Schema.String,
  synthetic: Schema.optional(Schema.Boolean),
  ignored: Schema.optional(Schema.Boolean),
  time: Schema.optional(
    Schema.Struct({
      start: NonNegativeInt,
      end: Schema.optional(NonNegativeInt),
    }),
  ),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.Any)),
}).annotate({ identifier: "SessionV1.TextPartInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextPartInput = String /* Types.DeepMutable<Schema.Schema.Type<typeof TextPartInput>> */; // original: type TextPartInput = Types.DeepMutable<Schema.Schema.Type<typeof TextPartInput>>
pub const FilePartInput_SOURCE: &str = r#"Schema.Struct({
  id: Schema.optional(PartID),
  type: Schema.Literal("file"),
  mime: Schema.String,
  filename: Schema.optional(Schema.String),
  url: Schema.String,
  source: Schema.optional(FilePartSource),
}).annotate({ identifier: "SessionV1.FilePartInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FilePartInput = String /* Types.DeepMutable<Schema.Schema.Type<typeof FilePartInput>> */; // original: type FilePartInput = Types.DeepMutable<Schema.Schema.Type<typeof FilePartInput>>
pub const AgentPartInput_SOURCE: &str = r#"Schema.Struct({
  id: Schema.optional(PartID),
  type: Schema.Literal("agent"),
  name: Schema.String,
  source: Schema.optional(
    Schema.Struct({
      value: Schema.String,
      start: NonNegativeInt,
      end: NonNegativeInt,
    }),
  ),
}).annotate({ identifier: "SessionV1.AgentPartInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AgentPartInput = String /* Types.DeepMutable<Schema.Schema.Type<typeof AgentPartInput>> */; // original: type AgentPartInput = Types.DeepMutable<Schema.Schema.Type<typeof AgentPartInput>>
pub const SubtaskPartInput_SOURCE: &str = r#"Schema.Struct({
  id: Schema.optional(PartID),
  type: Schema.Literal("subtask"),
  prompt: Schema.String,
  description: Schema.String,
  agent: Schema.String,
  model: Schema.optional(
    Schema.Struct({
      providerID: Provider.ID,
      modelID: Model.ID,
    }),
  ),
  command: Schema.optional(Schema.String),
}).annotate({ identifier: "SessionV1.SubtaskPartInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SubtaskPartInput = String /* Types.DeepMutable<Schema.Schema.Type<typeof SubtaskPartInput>> */; // original: type SubtaskPartInput = Types.DeepMutable<Schema.Schema.Type<typeof SubtaskPartInput>>
pub const Assistant_SOURCE: &str = r#"Schema.Struct({
  ...messageBase,
  role: Schema.Literal("assistant"),
  time: Schema.Struct({
    created: NonNegativeInt,
    completed: Schema.optional(NonNegativeInt),
  }),
  error: Schema.optional(AssistantErrorSchema),
  parentID: MessageID,
  modelID: Model.ID,
  providerID: Provider.ID,
  mode: Schema.String,
  agent: Schema.String,
  path: Schema.Struct({
    cwd: Schema.String,
    root: Schema.String,
  }),
  summary: Schema.optional(Schema.Boolean),
  cost: Schema.Finite,
  tokens: Schema.Struct({
    total: Schema.optional(Schema.Finite),
    input: Schema.Finite,
    output: Schema.Finite,
    reasoning: Schema.Finite,
    cache: Schema.Struct({
      read: Schema.Finite,
      write: Schema.Finite,
    }),
  }),
  structured: Schema.optional(Schema.Any),
  variant: Schema.optional(Schema.String),
  finish: Schema.optional(Schema.String),
}).annotate({ identifier: "SessionV1.AssistantMessage" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Assistant = String /* Omit<Types.DeepMutable<Schema.Schema.Type<typeof Assistant>>, "error"> & {
  error?: AssistantError
} */; // original: type Assistant = Omit<Types.DeepMutable<Schema.Schema.Type<typeof Assistant>>, "error"> & {
  error?: AssistantError
}
pub const Info_SOURCE: &str = r#"Schema.Union([User, Assistant]).annotate({ discriminator: "role", identifier: "SessionV1.Message" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* User | Assistant */; // original: type Info = User | Assistant
pub const SessionInfo_SOURCE: &str = r#"Schema.Struct({
  id: SessionID,
  slug: Schema.String,
  projectID: Project.ID,
  workspaceID: optional(WorkspaceID),
  directory: Schema.String,
  path: optional(Schema.String),
  parentID: optional(SessionID),
  summary: optional(SessionSummary),
  cost: optional(Schema.Finite),
  tokens: optional(SessionTokens),
  share: optional(SessionShare),
  title: optional(Schema.String),
  agent: optional(Schema.String),
  model: optional(SessionModel),
  version: Schema.String,
  metadata: optional(Schema.Record(Schema.String, Schema.Any)),
  time: Schema.Struct({
    created: NonNegativeInt,
    updated: NonNegativeInt,
    compacting: optional(NonNegativeInt),
    archived: optional(Schema.Finite),
  }),
  permission: optional(PermissionV1.Ruleset),
  revert: optional(SessionRevert),
}).annotate({ identifier: "SessionV1.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SessionInfo = String /* typeof SessionInfo.Type */; // original: type SessionInfo = typeof SessionInfo.Type
pub const PartDelta_SOURCE: &str = r#"ephemeral({
  type: "message.part.delta",
  schema: {
    sessionID: SessionID,
    messageID: MessageID,
    partID: PartID,
    field: Schema.String,
    delta: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Diff_SOURCE: &str = r#"ephemeral({
  type: "session.diff",
  schema: {
    sessionID: SessionID,
    diff: Schema.Array(FileDiff.LegacyInfo),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Error_SOURCE: &str = r#"ephemeral({
  type: "session.error",
  schema: {
    sessionID: Schema.optional(SessionID),
    error: Assistant.fields.error,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Event_SOURCE: &str = r#"{
  ...events,
  PartDelta,
  Diff,
  Error,
  Definitions: inventory(
    events.Created,
    events.Updated,
    events.Deleted,
    events.MessageUpdated,
    events.MessageRemoved,
    events.PartUpdated,
    events.PartRemoved,
    PartDelta,
    Diff,
    Error,
  ),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Timestamp = Schema.Finite.check(Schema.isGreaterThanOrEqualTo(0))

const namedError = <Name extends string, Fields extends Schema.Struct.Fields>(name: Name, fields: Fields) => {
  const schema = Schema.Struct({ name: Schema.Literal(name), data: Schema.Struct(fields) }).annotate({
    identifier: name,
  })
  return { Schema: schema, EffectSchema: schema }
}

) {}

) {}

const partBase = {
  id: PartID,
  sessionID: SessionID,
  messageID: MessageID,
}

const filePartSourceBase = {
  text: Schema.Struct({
    value: Schema.String,
    start: Schema.Finite,
    end: Schema.Finite,
  }).annotate({ identifier: "SessionV1.FilePartSourceText" }),
}

const messageBase = {
  id: MessageID,
  sessionID: partBase.sessionID,
}

const AssistantErrorSchema = Schema.Union([
  AuthError.EffectSchema,
  namedError("UnknownError", { message: Schema.String, ref: Schema.optional(Schema.String) }).EffectSchema,
  OutputLengthError.EffectSchema,
  AbortedError.EffectSchema,
  StructuredOutputError.EffectSchema,
  ContextOverflowError.EffectSchema,
  ContentFilterError.EffectSchema,
  APIError.EffectSchema,
]).annotate({ discriminator: "name" })
type AssistantError = Schema.Schema.Type<typeof AssistantErrorSchema>

const options = {
  durable: {
    aggregate: "sessionID",
    version: 1,
  },
} as const

const SessionSummary = Schema.Struct({
  additions: Schema.Finite,
  deletions: Schema.Finite,
  files: Schema.Finite,
  diffs: optional(Schema.Array(FileDiff.LegacyInfo)),
})

const SessionTokens = Schema.Struct({
  input: Schema.Finite,
  output: Schema.Finite,
  reasoning: Schema.Finite,
  cache: Schema.Struct({
    read: Schema.Finite,
    write: Schema.Finite,
  }),
})

const SessionShare = Schema.Struct({
  url: Schema.String,
})

const SessionRevert = Schema.Struct({
  messageID: MessageID,
  partID: optional(PartID),
  snapshot: optional(Schema.String),
  diff: optional(Schema.String),
})

const SessionModel = Schema.Struct({
  id: Model.ID,
  providerID: Provider.ID,
  variant: optional(Schema.String),
})

const events = {
  Created: durable({
    type: "session.created",
    ...options,
    schema: {
      sessionID: SessionID,
      info: SessionInfo,
    },
  }),
  Updated: durable({
    type: "session.updated",
    ...options,
    schema: {
      sessionID: SessionID,
      info: SessionInfo,
    },
  }),
  Deleted: durable({
    type: "session.deleted",
    ...options,
    schema: {
      sessionID: SessionID,
      info: SessionInfo,
    },
  }),
  MessageUpdated: durable({
    type: "message.updated",
    ...options,
    schema: {
      sessionID: SessionID,
      info: Info,
    },
  }),
  MessageRemoved: durable({
    type: "message.removed",
    ...options,
    schema: {
      sessionID: SessionID,
      messageID: MessageID,
    },
  }),
  PartUpdated: durable({
    type: "message.part.updated",
    ...options,
    schema: {
      sessionID: SessionID,
      part: Part,
      time: Schema.Finite,
    },
  }),
  PartRemoved: durable({
    type: "message.part.removed",
    ...options,
    schema: {
      sessionID: SessionID,
      messageID: MessageID,
      partID: PartID,
    },
  }),
}"#;
