//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { Event } from "./event.js"
//   import { FinishReason } from "./llm.js"
//   import { Content } from "./tool.js"
//   import { Model } from "./model.js"
//   import { NonNegativeInt, PositiveInt, RelativePath } from "./schema.js"
//   import { SessionID } from "./session-id.js"
//   import { SessionMetadata } from "./session-metadata.js"
//   import { Location } from "./location.js"
//   import { SessionMessage } from "./session-message.js"
//   import { Revert } from "./session-revert.js"
//   import { Shell as ShellSchema } from "./shell.js"
//   import { SessionError } from "./session-error.js"
//   import { Instruction } from "./instruction.js"
//   import { InstructionEntry } from "./instruction-entry.js"
//   import { Agent } from "./agent.js"
//   import { Skill as SkillSchema } from "./skill.js"
//   import { Money } from "./money.js"
//   import { Snapshot } from "./snapshot.js"
//   import { TokenUsage } from "./token-usage.js"
//   import { SessionInbox } from "./session-inbox.js"
//   import { Project } from "./project.js"
//   import { SessionFork } from "./session-fork.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Created_SOURCE: &str = r#"Event.durable({
  type: "session.created",
  ...options,
  schema: {
    ...Base,
    projectID: Project.ID,
    location: Location.Ref,
    subpath: RelativePath.pipe(optional),
    parentID: SessionID.pipe(optional),
    slug: Schema.String,
    title: Schema.String.pipe(optional),
    agent: Agent.ID.pipe(optional),
    model: Model.Ref.pipe(optional),
    /** Host-supplied annotations resolved at creation, including any inherited from a parent. */
    metadata: SessionMetadata.pipe(optional),
    permissions: Permission.Ruleset.pipe(optional),
    version: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Created = String /* typeof Created.Type */; // original: type Created = typeof Created.Type
pub const AgentSelected_SOURCE: &str = r#"Event.durable({
  type: "session.agent.selected",
  ...options,
  schema: {
    ...Base,
    agent: Agent.ID,
    previous: Agent.ID.pipe(optional),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AgentSelected = String /* typeof AgentSelected.Type */; // original: type AgentSelected = typeof AgentSelected.Type
pub const ModelSelected_SOURCE: &str = r#"Event.durable({
  type: "session.model.selected",
  ...options,
  schema: {
    ...Base,
    model: Model.Ref,
    previous: Model.Ref.pipe(optional),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ModelSelected = String /* typeof ModelSelected.Type */; // original: type ModelSelected = typeof ModelSelected.Type
pub const Moved_SOURCE: &str = r#"Event.durable({
  type: "session.moved",
  ...options,
  schema: {
    ...Base,
    ...SessionInbox.MovePayload.fields,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Moved = String /* typeof Moved.Type */; // original: type Moved = typeof Moved.Type
pub const Renamed_SOURCE: &str = r#"Event.durable({
  type: "session.renamed",
  ...options,
  schema: {
    ...Base,
    title: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Renamed = String /* typeof Renamed.Type */; // original: type Renamed = typeof Renamed.Type
pub const MetadataUpdated_SOURCE: &str = r#"Event.durable({
  type: "session.metadata.updated",
  ...options,
  schema: {
    ...Base,
    metadata: SessionMetadata,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MetadataUpdated = String /* typeof MetadataUpdated.Type */; // original: type MetadataUpdated = typeof MetadataUpdated.Type
pub const Permissions_SOURCE: &str = r#"Event.durable({
  type: "session.permissions",
  ...options,
  schema: {
    ...Base,
    permissions: Permission.Ruleset,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Permissions = String /* typeof Permissions.Type */; // original: type Permissions = typeof Permissions.Type
pub const Viewed_SOURCE: &str = r#"Event.durable({
  type: "session.viewed",
  ...options,
  schema: {
    ...Base,
    /** Epoch-millisecond idle watermark the viewer observed"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Viewed = String /* typeof Viewed.Type */; // original: type Viewed = typeof Viewed.Type
pub const Archived_SOURCE: &str = r#"Event.durable({
  type: "session.archived",
  ...options,
  schema: Base,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Archived = String /* typeof Archived.Type */; // original: type Archived = typeof Archived.Type
pub const Unarchived_SOURCE: &str = r#"Event.durable({
  type: "session.unarchived",
  ...options,
  schema: Base,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Unarchived = String /* typeof Unarchived.Type */; // original: type Unarchived = typeof Unarchived.Type
pub const MessageContentUpdated_SOURCE: &str = r#"Event.durable({
  type: "session.message.content.updated",
  ...options,
  schema: {
    ...Base,
    messageID: SessionMessage.ID,
    // Public events are framed directly, so timestamps must already be encoded.
    content: Schema.Array(SessionMessage.AssistantContentEncoded),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MessageContentUpdated = String /* typeof MessageContentUpdated.Type */; // original: type MessageContentUpdated = typeof MessageContentUpdated.Type
pub const UsageRecorded_SOURCE: &str = r#"Event.durable({
  type: "session.usage.recorded",
  ...options,
  schema: {
    ...Base,
    source: Schema.Literals(["title", "compaction", "generate"]),
    cost: Money.USD,
    tokens: TokenUsage.Info,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UsageRecorded = String /* typeof UsageRecorded.Type */; // original: type UsageRecorded = typeof UsageRecorded.Type
pub const UsageUpdated_SOURCE: &str = r#"Event.ephemeral({
  type: "session.usage.updated",
  schema: {
    ...Base,
    cost: Money.USD,
    tokens: TokenUsage.Info,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UsageUpdated = String /* typeof UsageUpdated.Type */; // original: type UsageUpdated = typeof UsageUpdated.Type
pub const Deleted_SOURCE: &str = r#"Event.durable({
  type: "session.deleted",
  durable: {
    aggregate: "sessionID",
    version: 2,
  },
  schema: Base,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Deleted = String /* typeof Deleted.Type */; // original: type Deleted = typeof Deleted.Type
pub const Forked_SOURCE: &str = r#"Event.durable({
  type: "session.forked",
  durable: {
    aggregate: "sessionID",
    version: 2,
  },
  schema: {
    ...Base,
    parentID: SessionID,
    boundary: SessionFork.Boundary,
    instructions: Instruction.Values.pipe(optional),
    instructionEntries: InstructionEntry.Snapshot.pipe(optional),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Forked = String /* typeof Forked.Type */; // original: type Forked = typeof Forked.Type
pub const InboxDelivered_SOURCE: &str = r#"Event.durable({
  type: "session.inbox.delivered",
  ...options,
  schema: InboxRef,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InboxDelivered = String /* typeof InboxDelivered.Type */; // original: type InboxDelivered = typeof InboxDelivered.Type
pub const InboxEnqueued_SOURCE: &str = r#"Event.durable({
  type: "session.inbox.enqueued",
  ...options,
  schema: {
    ...InboxRef,
    item: SessionInbox.Item,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InboxEnqueued = String /* typeof InboxEnqueued.Type */; // original: type InboxEnqueued = typeof InboxEnqueued.Type
pub const InboxCancelled_SOURCE: &str = r#"Event.durable({
  type: "session.inbox.cancelled",
  ...options,
  schema: InboxRef,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InboxCancelled = String /* typeof InboxCancelled.Type */; // original: type InboxCancelled = typeof InboxCancelled.Type
pub const InboxDeliveryChanged_SOURCE: &str = r#"Event.durable({
  type: "session.inbox.delivery.changed",
  ...options,
  schema: { ...InboxRef, delivery: SessionInbox.Delivery },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InboxDeliveryChanged = String /* typeof InboxDeliveryChanged.Type */; // original: type InboxDeliveryChanged = typeof InboxDeliveryChanged.Type
pub const InstructionsUpdated_SOURCE: &str = r#"Event.durable({
  type: "session.instructions.updated",
  durable: {
    aggregate: "sessionID",
    version: 2,
  },
  schema: {
    ...Base,
    delta: Instruction.Delta,
    /**
     * The rendered chronological update shown to the model, frozen at emit time.
     * Absent for the initial baseline observation and for deltas that render empty.
     */
    text: Schema.String.pipe(optional),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InstructionsUpdated = String /* typeof InstructionsUpdated.Type */; // original: type InstructionsUpdated = typeof InstructionsUpdated.Type
pub const Synthetic_SOURCE: &str = r#"Event.durable({
  type: "session.synthetic",
  ...options,
  schema: {
    ...Base,
    text: Schema.String,
    description: Schema.String.pipe(optional),
    metadata: Schema.Record(Schema.String, Schema.Unknown).pipe(optional),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Synthetic = String /* typeof Synthetic.Type */; // original: type Synthetic = typeof Synthetic.Type
pub const RetryScheduled_SOURCE: &str = r#"Event.durable({
  type: "session.retry.scheduled",
  ...options,
  schema: {
    ...Base,
    assistantMessageID: SessionMessage.ID,
    attempt: PositiveInt,
    at: NonNegativeInt,
    error: SessionError.Error,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RetryScheduled = String /* typeof RetryScheduled.Type */; // original: type RetryScheduled = typeof RetryScheduled.Type
pub const Definitions_SOURCE: &str = r#"Event.inventory(
  Created,
  AgentSelected,
  ModelSelected,
  Moved,
  Renamed,
  MetadataUpdated,
  Permissions,
  Viewed,
  Archived,
  Unarchived,
  UsageUpdated,
  Deleted,
  Forked,
  InboxDelivered,
  InboxEnqueued,
  InboxCancelled,
  InboxDeliveryChanged,
  Execution.Started,
  Execution.Succeeded,
  Execution.Failed,
  Execution.Interrupted,
  InstructionsUpdated,
  Synthetic,
  Skill.Activated,
  Shell.Started,
  Shell.Ended,
  Step.Started,
  Step.FirstToken,
  Step.Streamed,
  Step.Ended,
  Step.Failed,
  Text.Started,
  Text.Delta,
  Text.Ended,
  Reasoning.Started,
  Reasoning.Delta,
  Reasoning.Ended,
  Tool.Input.Started,
  Tool.Input.Delta,
  Tool.Input.Ended,
  Tool.Called,
  Tool.Progress,
  Tool.Success,
  Tool.Failed,
  RetryScheduled,
  Compaction.Started,
  Compaction.Delta,
  Compaction.Ended,
  Compaction.Failed,
  RevertEvent.Staged,
  RevertEvent.Cleared,
  RevertEvent.Committed,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DurableDefinitions_SOURCE: &str = r#"Event.inventory(
  ...Definitions.filter((definition) => definition.durability === "durable"),
  UsageRecorded,
  MessageContentUpdated,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const EphemeralDefinitions_SOURCE: &str = r#"Event.inventory(
  ...Definitions.filter((definition) => definition.durability === "ephemeral"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Durable_SOURCE: &str = r#"Schema.Union(DurableDefinitions, { mode: "oneOf" })
  .annotate({ identifier: "Session.Event.Durable" })
  .pipe(Schema.toTaggedUnion("type"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DurableEvent = String /* typeof Durable.Type */; // original: type DurableEvent = typeof Durable.Type
pub const All_SOURCE: &str = r#"Schema.Union([Durable, ...EphemeralDefinitions], { mode: "oneOf" }).pipe(
  Schema.toTaggedUnion("type"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Event = String /* typeof All.Type */; // original: type Event = typeof All.Type
pub type Type = String /* Event["type"] */; // original: type Type = Event["type"]

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Base = {
  sessionID: SessionID,
}

const options = {
  durable: {
    aggregate: "sessionID",
    version: 1,
  },
} as const
 projection never marks a newer idle transition viewed. */
    idle: Schema.Finite,
  },
})
// Replay-only: older releases allowed replacing completed assistant content.
const InboxRef = {
  ...Base,
  inboxID: SessionMessage.ID,
}

export namespace Execution {
  export const Started = Event.durable({ type: "session.execution.started", ...options, schema: Base })
  export type Started = typeof Started.Type

  export const Succeeded = Event.durable({ type: "session.execution.succeeded", ...options, schema: Base })
  export type Succeeded = typeof Succeeded.Type

  export const Failed = Event.durable({
    type: "session.execution.failed",
    ...options,
    schema: { ...Base, error: SessionError.Error },
  })
  export type Failed = typeof Failed.Type

  export const Interrupted = Event.durable({
    type: "session.execution.interrupted",
    ...options,
    schema: { ...Base, reason: Schema.Literals(["user", "shutdown", "superseded", "inactivity"]) },
  })
  export type Interrupted = typeof Interrupted.Type
}

export namespace Skill {
  export const Activated = Event.durable({
    type: "session.skill.activated",
    ...options,
    schema: {
      ...Base,
      id: SkillSchema.ID,
      name: SkillSchema.Name,
      text: Schema.String,
    },
  })
  export type Activated = typeof Activated.Type
}

export namespace Shell {
  export const Started = Event.durable({
    type: "session.shell.started",
    ...options,
    schema: {
      ...Base,
      shell: ShellSchema.Info,
    },
  })
  export type Started = typeof Started.Type

  export const Ended = Event.durable({
    type: "session.shell.ended",
    ...options,
    schema: {
      ...Base,
      shell: ShellSchema.Info,
      output: ShellSchema.Output,
    },
  })
  export type Ended = typeof Ended.Type
}

export namespace Step {
  export const Started = Event.durable({
    type: "session.step.started",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      agent: Agent.ID,
      model: Model.Ref,
      snapshot: Snapshot.ID.pipe(optional),
      /** Request dispatch time, before waiting for provider output. */
      started: NonNegativeInt,
    },
  })
  export type Started = typeof Started.Type

  /** Records when the provider streamed the first output token, before the rest of the response. */
  export const FirstToken = Event.durable({
    type: "session.step.first-token",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
    },
  })
  export type FirstToken = typeof FirstToken.Type

  /** Records the provider response-body boundary independently of tool settlement. */
  export const Streamed = Event.durable({
    type: "session.step.streamed",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
    },
  })
  export type Streamed = typeof Streamed.Type

  export const Ended = Event.durable({
    type: "session.step.ended",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      finish: FinishReason,
      rawFinish: Schema.String.pipe(optional),
      native: SessionMessage.Native.pipe(optional),
      cost: Money.USD,
      tokens: TokenUsage.Info,
      snapshot: Snapshot.ID.pipe(optional),
      files: Schema.Array(RelativePath).pipe(optional),
    },
  })
  export type Ended = typeof Ended.Type

  export const Failed = Event.durable({
    type: "session.step.failed",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      error: SessionError.Error,
      finish: Schema.Literals(["content-filter"]).pipe(optional),
      rawFinish: Schema.String.pipe(optional),
      native: SessionMessage.Native.pipe(optional),
      cost: Money.USD.pipe(optional),
      tokens: TokenUsage.Info.pipe(optional),
      snapshot: Snapshot.ID.pipe(optional),
      files: Schema.Array(RelativePath).pipe(optional),
    },
  })
  export type Failed = typeof Failed.Type
}

export namespace Text {
  export const Started = Event.durable({
    type: "session.text.started",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
    },
  })
  export type Started = typeof Started.Type

  // Stream fragments are live-only; Text.Ended is the replayable full-value boundary.
  export const Delta = Event.ephemeral({
    type: "session.text.delta",
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
      delta: Schema.String,
    },
  })
  export type Delta = typeof Delta.Type

  export const Ended = Event.durable({
    type: "session.text.ended",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
      text: Schema.String,
      native: SessionMessage.Native.pipe(optional),
    },
  })
  export type Ended = typeof Ended.Type
}

export namespace Reasoning {
  export const Started = Event.durable({
    type: "session.reasoning.started",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
      native: SessionMessage.Native.pipe(optional),
    },
  })
  export type Started = typeof Started.Type

  // Stream fragments are live-only; Reasoning.Ended is the replayable full-value boundary.
  export const Delta = Event.ephemeral({
    type: "session.reasoning.delta",
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
      delta: Schema.String,
    },
  })
  export type Delta = typeof Delta.Type

  export const Ended = Event.durable({
    type: "session.reasoning.ended",
    ...options,
    schema: {
      ...Base,
      assistantMessageID: SessionMessage.ID,
      ordinal: NonNegativeInt,
      text: Schema.String,
      native: Sessio"#;
