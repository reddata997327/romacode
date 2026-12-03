//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/transfer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SessionTransfer } from "@romacode/schema/session-transfer"
//   import { Tool } from "@romacode/schema/tool"
//   import { Skill } from "@romacode/schema/skill"
//   import { eq } from "drizzle-orm"
//   import { Clock, Context, DateTime, Effect, Layer, Schema } from "effect"
//   import { map } from "effect/Array"
//   import path from "path"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { App } from "../app.js"
//   import { Bus } from "../bus.js"
//   import { Database } from "../database/database.js"
//   import { DatabaseBatch } from "../database/batch.js"
//   import { Instance } from "../instance/service.js"
//   import { Location } from "../location.js"
//   import { Project } from "../project.js"
//   import { upsertProject } from "../project/sql.js"
//   import { AbsolutePath, RelativePath } from "../schema.js"
//   import { Session } from "../session.js"
//   import { Slug } from "../util/slug.js"
//   import { SessionBlob } from "./blob.js"
//   import { SessionEvent } from "./event.js"
//   import { SessionMessage } from "./message.js"
//   import { SessionProjector } from "./projector.js"
//   import { SessionMessageTable, SessionTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Data_SOURCE: &str = r#"SessionTransfer.Data"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Data = String /* SessionTransfer.Data */; // original: type Data = SessionTransfer.Data
#[derive(Debug, Clone, Default)]
pub struct ImportConflictError {
}

impl ImportConflictError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub export: String /* (input: { */,
    pub sessionID: String /* Session.ID */,
    pub sanitize: Option<bool>,
    pub import: String /* (input: { */,
    pub data: Data,
    pub location: String /* Location.Ref */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [App.node, Bus.node, Database.node, Instance.node, Project.node, Session.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#",
) {}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const app = yield* App.Service
    const bus = yield* Bus.Service
    const { db } = yield* Database.Service
    const instances = yield* Instance.Service
    const projects = yield* Project.Service
    const sessions = yield* Session.Service
    const encodeMessage = Schema.encodeSync(SessionMessage.Info)

    return Service.of({
      export: Effect.fn("SessionTransfer.export")(function* (input) {
        const data = {
          info: yield* sessions.get(input.sessionID),
          messages: (yield* sessions.messages({ sessionID: input.sessionID, order: "asc" })).filter(isSettled),
        }
        return input.sanitize ? sanitize(data) : data
      }),
      import: Effect.fn("SessionTransfer.import")(function* (input) {
        const sessionID = input.data.info.id
        const recorded = yield* db
          .select({ id: SessionTable.id })
          .from(SessionTable)
          .where(eq(SessionTable.id, sessionID))
          .get()
          .pipe(Effect.orDie)
        if (recorded) return yield* new ImportConflictError({ sessionID })
        if (input.data.info.parentID) yield* sessions.get(input.data.info.parentID)
        const project = yield* projects.resolve(input.location.directory)
        yield* upsertProject(db, project).pipe(Effect.orDie)
        const importedAt = yield* Clock.currentTimeMillis
        const subpath = RelativePath.make(
          path.relative(project.directory, input.location.directory).replaceAll("\\", "/"),
        )
        const messages = input.data.messages.filter(isSettled).map((message, index) => {
          const encoded = encodeMessage(message)
          const { id: _, type, ...data } = encoded
          return {
            id: message.id,
            session_id: sessionID,
            type,
            seq: index + 1,
            time_created: DateTime.toEpochMillis(message.time.created),
            data,
          }
        })
        // Only inline media the import carries becomes blobs, and only its blobs get refs: refs it carried in
        // could otherwise keep or expose blobs it never held. The destination's config is loaded only when needed.
        const split = messages.map((message) => SessionBlob.split(message.data))
        const media =
          split.some((row) => row.moved) &&
          (yield* SessionBlob.enabledFor(instances, {
            ...input.data.info,
            projectID: project.id,
            location: input.location,
            subpath,
          }))
        yield* bus
          .publish(
            SessionEvent.Created,
            {
              sessionID,
              parentID: input.data.info.parentID,
              slug: Slug.create(),
              version: app.version,
              projectID: project.id,
              location: input.location,
              subpath,
              title: input.data.info.title,
              agent: input.data.info.agent,
              model: input.data.info.model,
              metadata: input.data.info.metadata,
              permissions: input.data.info.permissions,
            },
            {
              location: input.location,
              commit: (seq) =>
                Effect.gen(function* () {
                  if (messages.length > 0) {
                    if (media) yield* Effect.forEach(split, (row) => SessionBlob.save(db, row.blobs), { discard: true })
                    const stored = media
                      ? messages.map((message, i) => ({ ...message, data: split[i]!.data }))
                      : messages
                    for (const batch of DatabaseBatch.insertBatches(SessionMessageTable, stored))
                      yield* db.insert(SessionMessageTable).values(batch).run().pipe(Effect.orDie)
                    if (media)
                      yield* Effect.forEach(
                        stored,
                        (message, i) =>
                          SessionBlob.recordHashes(
                            db,
                            { sessionID, messageID: message.id, seq: message.seq },
                            new Set(split[i]!.blobs.map((blob) => blob.hash)),
                          ),
                        { discard: true },
                      )
                    yield* Bus.reserveSequence(db, sessionID, seq + messages.length)
                  }
                  yield* db
                    .update(SessionTable)
                    .set({
                      cost: input.data.info.cost,
                      tokens_input: input.data.info.tokens.input,
                      tokens_output: input.data.info.tokens.output,
                      tokens_reasoning: input.data.info.tokens.reasoning,
                      tokens_cache_read: input.data.info.tokens.cache.read,
                      tokens_cache_write: input.data.info.tokens.cache.write,
                      time_created: DateTime.toEpochMillis(input.data.info.time.created),
                      time_updated: importedAt,
                      time_busy:
                        input.data.info.time.idle && input.data.info.time.busy
                          ? Math.min(
                              DateTime.toEpochMillis(input.data.info.time.idle),
                              DateTime.toEpochMillis(input.data.info.time.busy),
                            )
                          : null,
                      time_idle: input.data.info.time.idle ? DateTime.toEpochMillis(input.data.info.time.idle) : null,
                      time_viewed:
                        input.data.info.time.idle && input.data.info.time.viewed
                          ? Math.min(
                              DateTime.toEpochMillis(input.data.info.time.idle),
                              DateTime.toEpochMillis(input.data.info.time.viewed),
                            )
                          : null,
                      idle_outcome: input.data.info.time.idle ? (input.dat"#;
