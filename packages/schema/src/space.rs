//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/space.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ephemeral, inventory } from "./event.js"
//   import { NonNegativeInt, optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Name_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[A-Za-z0-9._-]{1,128}$/u)).annotate({
  identifier: "Space.Name",
  description: "Client-chosen namespace: 1-128 letters, digits, '.', '_' or '-'.",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Name = String /* typeof Name.Type */; // original: type Name = typeof Name.Type
pub const Key_SOURCE: &str = r#"Schema.String.check(Schema.isMinLength(1), Schema.isMaxLength(1024)).annotate({
  identifier: "Space.Key",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Key = String /* typeof Key.Type */; // original: type Key = typeof Key.Type
pub const Value_SOURCE: &str = r#"Schema.String.annotate({ identifier: "Space.Value" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Value = String /* typeof Value.Type */; // original: type Value = typeof Value.Type
pub const MaxValueBytes_SOURCE: &str = r#"1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Entry = String; // original interface had only unsupported members
pub const Entry_SOURCE: &str = r#"Schema.Struct({ key: Key, value: Value }).annotate({ identifier: "Space.Entry" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Change = String; // original interface had only unsupported members
pub const Change_SOURCE: &str = r#"Schema.Struct({ space: Name, key: Key, value: Schema.NullOr(Value) }).annotate({
  identifier: "Space.Change",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MaxChanges: i64 = 1024;
pub const MaxSpaces: i64 = 100;
pub const Revision_SOURCE: &str = r#"NonNegativeInt.annotate({ identifier: "Space.Revision" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Revision = String /* typeof Revision.Type */; // original: type Revision = typeof Revision.Type
pub const Epoch_SOURCE: &str = r#"Schema.String.annotate({ identifier: "Space.Epoch" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Cursor_SOURCE: &str = r#"Schema.String.annotate({ identifier: "Space.Cursor" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Snapshot = String; // original interface had only unsupported members
pub const Snapshot_SOURCE: &str = r#"Schema.Struct({ type: Schema.tag("snapshot"), ...page }).annotate({
  identifier: "Space.Snapshot",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Delta = String; // original interface had only unsupported members
pub const Delta_SOURCE: &str = r#"Schema.Struct({ type: Schema.tag("delta"), ...page, deleted: Schema.Array(Key) }).annotate({
  identifier: "Space.Delta",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Page_SOURCE: &str = r#"Schema.Union([Snapshot, Delta]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Space.Page" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Page = String /* typeof Page.Type */; // original: type Page = typeof Page.Type
pub const Event_SOURCE: &str = r#"{
  Resync,
  Updated,
  Deleted,
  Definitions: inventory(Resync, Updated, Deleted),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** An opaque string the server stores and sends back unchanged; its format, such as JSON text, is up to the client. */
/** A value always goes out as one event, so a write's values are capped at 1 MiB of UTF-8 in total. */

/** One change of a write: a value sets the space's key, `null` deletes it. */

/** Changes one write commits at most, across all its spaces. */
/** Spaces one sync, subscribe or unsubscribe names at most. */
/** Server-issued, per space: every write in a space gets the next revision, and revisions are never reused. */
/** Identifies the database that issued a space's revisions; a revision is only usable with the same epoch. */
/** An opaque position in a space, issued by the server. Clients save a page's `cursor` and pass back `next` as is. */
const page = {
  space: Name,
  epoch: Epoch,
  revision: Revision,
  entries: Schema.Array(Entry),
  cursor: Cursor.annotate({ description: "Covers every change up to this page; save it to subscribe or sync from." }),
  next: optional(Cursor).annotate({ description: "Present while more pages remain: sync again with it as `cursor`." }),
}

/**
 * A page of a snapshot, which replaces everything the client held for the space: its entries apply at once, and keys
 * none of the snapshot's pages held are removed after its last one.
 */

/** A sync page with the final values of the keys changed after the previous page, and the keys deleted since. */

/** Sent instead of the changes when they no longer fit one batch or the cursor is unusable: sync and subscribe again. */
const Resync = ephemeral({ type: "experimental.space.resync", schema: { space: Name } })
const Updated = ephemeral({
  type: "experimental.space.updated",
  schema: { space: Name, key: Key, value: Value, revision: Revision },
})
const Deleted = ephemeral({
  type: "experimental.space.deleted",
  schema: { space: Name, key: Key, revision: Revision },
})"#;
