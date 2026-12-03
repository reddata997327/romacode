//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-inbox.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Location } from "./location.js"
//   import { Project } from "./project.js"
//   import { Attachment, Prompt } from "./prompt.js"
//   import { DateTimeUtcFromMillis, optional, RelativePath } from "./schema.js"
//   import { SessionID } from "./session-id.js"
//   import { SessionMessage } from "./session-message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Delivery_SOURCE: &str = r#"Schema.Literals(["steer", "queue"]).annotate({
  identifier: "Session.Inbox.Delivery",
  description:
    "steer delivers before the agent's next model call, even mid-work. queue waits until the agent finishes its current work, then delivers one queued item at a time. Sending defaults to steer.",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Delivery = String /* typeof Delivery.Type */; // original: type Delivery = typeof Delivery.Type
pub type UserPayload = String; // original interface had only unsupported members
pub const UserPayload_SOURCE: &str = r#"Schema.Struct({
  ...Prompt.fields,
  metadata: Schema.Record(Schema.String, Schema.Unknown).pipe(optional),
}).annotate({ identifier: "Session.Inbox.UserPayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaUserPayload = String; // original interface had only unsupported members
pub const MediaUserPayload_SOURCE: &str = r#"Schema.Struct({
  ...UserPayload.fields,
  files: Schema.Array(Attachment).pipe(optional),
}).annotate({ identifier: "Session.Inbox.MediaUserPayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SyntheticPayload = String; // original interface had only unsupported members
pub const SyntheticPayload_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  description: Schema.String.pipe(optional),
  metadata: Schema.Record(Schema.String, Schema.Unknown).pipe(optional),
}).annotate({ identifier: "Session.Inbox.SyntheticPayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CompactionPayload = String; // original interface had only unsupported members
pub const CompactionPayload_SOURCE: &str = r#"Schema.Struct({}).annotate({ identifier: "Session.Inbox.CompactionPayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MovePayload = String; // original interface had only unsupported members
pub const MovePayload_SOURCE: &str = r#"Schema.Struct({
  location: Location.Ref,
  projectID: Project.ID,
  subpath: RelativePath.pipe(optional),
}).annotate({ identifier: "Session.Inbox.MovePayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Item_SOURCE: &str = r#"Schema.Union([UserItem, SyntheticItem, CompactionItem, MoveItem]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Session.Inbox.Item" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Item = String /* typeof Item.Type */; // original: type Item = typeof Item.Type
pub type User = String; // original interface had only unsupported members
pub const User_SOURCE: &str = r#"Schema.Struct({ ...Enqueued, ...UserItem.fields }).annotate({ identifier: "Session.Inbox.User" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaUser = String; // original interface had only unsupported members
pub const MediaUser_SOURCE: &str = r#"Schema.Struct({ ...User.fields, payload: MediaUserPayload }).annotate({
  identifier: "Session.Inbox.MediaUser",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Synthetic = String; // original interface had only unsupported members
pub const Synthetic_SOURCE: &str = r#"Schema.Struct({ ...Enqueued, ...SyntheticItem.fields }).annotate({
  identifier: "Session.Inbox.Synthetic",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Compaction = String; // original interface had only unsupported members
pub const Compaction_SOURCE: &str = r#"Schema.Struct({ ...Enqueued, ...CompactionItem.fields }).annotate({
  identifier: "Session.Inbox.Compaction",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Move = String; // original interface had only unsupported members
pub const Move_SOURCE: &str = r#"Schema.Struct({ ...Enqueued, ...MoveItem.fields }).annotate({ identifier: "Session.Inbox.Move" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Info_SOURCE: &str = r#"Schema.Union([User, Synthetic, Compaction, Move]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Session.Inbox.Info" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const MediaInfo_SOURCE: &str = r#"Schema.Union([MediaUser, Synthetic, Compaction, Move]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Session.Inbox.MediaInfo" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaInfo = String /* typeof MediaInfo.Type */; // original: type MediaInfo = typeof MediaInfo.Type

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A {@link UserPayload} whose files may stay on the server, for clients that opt into `experimental-media-uri`. */




const UserItem = Schema.Struct({ type: Schema.tag("user"), payload: UserPayload, delivery: Delivery })
const SyntheticItem = Schema.Struct({ type: Schema.tag("synthetic"), payload: SyntheticPayload, delivery: Delivery })
const CompactionItem = Schema.Struct({
  type: Schema.tag("compaction"),
  payload: CompactionPayload,
  delivery: Delivery,
})
const MoveItem = Schema.Struct({ type: Schema.tag("move"), payload: MovePayload, delivery: Delivery })

const Enqueued = {
  id: SessionMessage.ID,
  sessionID: SessionID,
  time: Schema.Struct({ created: DateTimeUtcFromMillis }),
}


/** A {@link User} whose files may stay on the server, for clients that opt into `experimental-media-uri`. */




/** {@link Info} with {@link MediaUser} for clients that opt into `experimental-media-uri`. */"#;
