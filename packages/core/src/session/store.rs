//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/store.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, desc, eq, gt, isNotNull, isNull, lt, notInArray, or, sql, type SQL } from "drizzle-orm"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { Project } from "@romacode/schema/project"
//   import { Workspace } from "@romacode/schema/workspace"
//   import { AbsolutePath, PositiveInt, RelativePath } from "@romacode/schema/schema"
//   import { Database } from "../database/database.js"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { SessionHistory } from "./history.js"
//   import { MessageDecodeError } from "./error.js"
//   import { SessionMessage } from "./message.js"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessageTable, SessionTable } from "./sql.js"
//   import { SessionInbox } from "./inbox.js"
//   import { fromRow } from "./info.js"
//   import { LiveToolMetadata } from "./runner/live-tool-metadata.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ListInput_SOURCE: &str = r#"Schema.Union([ListDirectoryInput, ListProjectInput, ListAllInput])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListInput = String /* typeof ListInput.Type */; // original: type ListInput = typeof ListInput.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MessagesInput {
    pub sessionID: String /* Session.ID */,
    pub order: Option<String /* "asc" | "desc" */>,
    pub type: Option<String /* SessionMessage.Type */>,
    pub cursor: Option<String /* { */>,
    pub id: String /* SessionMessage.ID */,
    pub direction: String /* "previous" | "next" */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (sessionID: Session.ID) => Effect.Effect<Session.Info | undefined> */,
    pub list: String /* (input?: ListInput) => Effect.Effect<Session.Info[]> */,
    pub messages: String /* (input: MessagesInput) => Effect.Effect<SessionMessage.Info[], MessageDecodeError> */,
    pub context: String /* (sessionID: Session.ID) => Effect.Effect<SessionMessage.Info[], MessageDecodeError> */,
    pub lastAssistantAfter: String /* (input: { */,
    pub sessionID: String /* Session.ID */,
    pub afterSeq: Option<f64>,
    pub message: String /* ( */,
    pub messageID: String /* SessionMessage.ID, */,
    pub messagesWithRefs: String /* (input: MessagesInput) => Effect.Effect<SessionMessage.MediaInfo[], MessageDecodeError> */,
    pub messageWithRefs: String /* ( */,
    pub listSuspended: String /* () => Effect.Effect<ReadonlyArray<Session.ID>> */,
    pub claim: String /* (sessionID: Session.ID) => Effect.Effect<void> */,
    pub release: String /* (sessionID: Session.ID, wakeThroughSeq?: number) => Effect.Effect<void> */,
    pub releaseOrphanedChildClaims: String /* () => Effect.Effect<void> */,
    pub countResume: String /* (sessionID: Session.ID) => Effect.Effect<number | undefined> */,
    pub resume_attempts: String /* sql`${SessionTable.resume_attempts} + 1`, */,
    pub time_updated: String /* sql`${SessionTable.time_updated}`, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ListInputBase = {
  workspaceID: Workspace.ID.pipe(Schema.optional),
  search: Schema.String.pipe(Schema.optional),
  limit: PositiveInt.pipe(Schema.optional),
  order: Schema.Literals(["asc", "desc"]).pipe(Schema.optional),
  parentID: Schema.NullOr(Session.ID).pipe(Schema.optional),
  archived: Schema.Boolean.pipe(Schema.optional),
  anchor: Session.ListAnchor.pipe(Schema.optional),
}

const ListDirectoryInput = Schema.Struct({
  ...ListInputBase,
  directory: AbsolutePath,
})

const ListProjectInput = Schema.Struct({
  ...ListInputBase,
  project: Project.ID,
  subpath: RelativePath.pipe(Schema.optional),
})

const ListAllInput = Schema.Struct(ListInputBase)

bjects) ships ICU or lets us
// register a lowercase function everywhere. GLOB is case-sensitive but supports character classes, so each cased
// letter becomes a class of its single-character case forms ("т" -> "[тТ]"). The LIKE wildcards % and _ keep their
// meaning, and GLOB metacharacters are wrapped in a class so they stay literal as they were under LIKE.
function titlePattern(search: string) {
  const chars = Array.from(search, (char) => {
    if (char === "%") return "*"
    if (char === "_") return "?"
    const cases = new Set(
      [char, char.toLowerCase(), char.toUpperCase()].filter((form) => Array.from(form).length === 1),
    )
    if (cases.size > 1) return `[${[...cases].join("")}]`
    return "*?[".includes(char) ? `[${char}]` : char
  })
  return `*${chars.join("")}*`
}"#;
