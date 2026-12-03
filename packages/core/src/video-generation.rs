//! Rust counterpart of the TypeScript module `romacode/packages/core/src/video-generation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomUUID } from "node:crypto"
//   import path from "node:path"
//   import { and, eq, sql } from "drizzle-orm"
//   import {
//   import { Model } from "@romacode/schema/model"
//   import { makeGlobalNode, Node } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Clock, Context, Duration, Effect, Fiber, FiberMap, Layer, Option, Schedule, Schema } from "effect"
//   import { BlobStore } from "./blob-store.js"
//   import { Database } from "./database/database.js"
//   import { Generate } from "./generate.js"
//   import { KV } from "./kv.js"
//   import { LeaderLease } from "./kv/lease.js"
//   import { KVTable } from "./kv/sql.js"
//   import { Location } from "./location.js"
//   import { LocationServiceMap } from "./location-service-map.js"
//   import { AbsolutePath } from "./schema.js"
//   import { SessionSchema } from "./session/schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
pub fn videoPath(_file: String, _index: f64) {
    // if (index === 0) return file
    //   const extension = WINDOWS_DRIVE_OR_UNC.test(file)
    //     ? path.win32.extname(file)
    //     : file.startsWith("/")
    //       ? path.posix.extname(file)
    //       : path.extname(file)
    //   return `${file.slice(0, file.length - extension.length)}-${index}${extension}`
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartOptions {
    pub location: Option<String /* Location.Ref */>,
    pub sessionID: Option<String /* SessionSchema.ID */>,
    pub name: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub start: String /* (input: Generate.VideoInput, options?: StartOptions) => Effect.Effect<VideoRunning, Generate.Error> */,
    pub get: String /* (id: VideoID) => Effect.Effect<VideoJob, NotFoundError> */,
    pub wait: String /* (id: VideoID) => Effect.Effect<VideoCompleted | VideoError, NotFoundError> */,
    pub cancel: String /* (id: VideoID) => Effect.Effect<void, NotFoundError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const unsupportedLayer_SOURCE: &str = r#"Layer.succeed(
  Service,
  Service.of({
    start: () =>
      Effect.fail(new Generate.UnavailableError({ message: "Video generation is not supported in this runtime" })),
    get: (id) => Effect.fail(new NotFoundError({ id, message: `Video not found: ${id}` })),
    wait: (id) => Effect.fail(new NotFoundError({ id, message: `Video not found: ${id}` })),
    cancel: (id) => Effect.fail(new NotFoundError({ id, message: `Video not found: ${id}` })),
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [BlobStore.node, Database.node, Global.node, KV.node, LocationServiceMap.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

const INTERVAL = Duration.seconds(5)
const DEADLINE = Duration.hours(2)
/** How long a finished job's record is kept. Its videos are blobs, which stay until they're deleted. */
const RETENTION = Duration.hours(24)
const PREFIX = "video:"
/**
 * One server per database polls and downloads every job: the one holding this lease, elected like the automation
 * scheduler. Any server submits jobs and answers reads. Outside `PREFIX`, so record scans never see it.
 */
const LEADER = "video-leader"
const TTL = Duration.minutes(1)

const WINDOWS_DRIVE_OR_UNC = /^(?:[A-Za-z]:[\\/]|\\\\|\/\/)/

/** Where the job's `index`th video is saved: the path itself for the first, then `cat-1.mp4`, `cat-2.mp4`, … */


mote` is the provider's ID for the job; it never leaves this service.
const fields = { model: Model.Ref, location: Location.Ref, created: Schema.Finite }
const Job = Schema.Union([
  Schema.Struct({
    status: Schema.Literal("running"),
    remote: Schema.String,
    sessionID: Schema.optionalKey(SessionSchema.ID),
    name: Schema.optionalKey(Schema.String),
    ...fields,
  }),
  Schema.Struct({
    status: Schema.Literal("completed"),
    blobs: Schema.Array(BlobStore.ID),
    finished: Schema.Finite,
    ...fields,
  }),
  Schema.Struct({
    status: Schema.Literal("error"),
    reason: VideoErrorReason,
    error: Schema.String,
    finished: Schema.Finite,
    ...fields,
  }),
])
type Job = typeof Job.Type
type Running = Extract<Job, { status: "running" }>
type Outcome =
  | { readonly status: "completed"; readonly blobs: readonly BlobStore.ID[] }
  | { readonly status: "error"; readonly reason: VideoErrorReason; readonly error: string }

const decode = Schema.decodeUnknownOption(Job)
const encode = Schema.encodeSync(Job)
const decodeID = Schema.decodeUnknownOption(VideoID)

/**
 * Each job is a record in kv under `video:<id>`, written once the provider accepted it, so a restart resumes polling.
 * Every 5 seconds each server drops records 24 hours after their job finished, and while jobs are running, tries for
 * the lease. The one holding it checks each running job once.
 */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const global = yield* Global.Service
    const locations = yield* LocationServiceMap.Service
    const blobs = yield* BlobStore.Service
    const kv = yield* KV.Service
    const db = (yield* Database.Service).db
    const scope = yield* Effect.scope
    const owner = randomUUID()
    // The same base-config Location the generate routes use.
    const base = Location.Ref.make({ directory: AbsolutePath.make(global.config) })
    const checks = yield* FiberMap.make<VideoID>()

    const load = (id: VideoID) =>
      kv
        .get(PREFIX + id)
        .pipe(Effect.map((stored) => (stored === undefined ? undefined : Option.getOrUndefined(decode(stored)))))

    const lease = yield* LeaderLease.make({ key: LEADER, owner, ttl: Duration.toMillis(TTL) })
    const claim = Effect.flatMap(Clock.currentTimeMillis, lease.claim)

    yield* Effect.addFinalizer(() => lease.release)

    // Writes the outcome only if the job is still running; one cancelled meanwhile, possibly by another server, keeps
    // its record and drops what this one downloaded.
    const finish = Effect.fnUntraced(function* (id: VideoID, job: Running, outcome: Outcome) {
      const now = yield* Clock.currentTimeMillis
      const value = encode({
        model: job.model,
        location: job.location,
        created: job.created,
        ...outcome,
        finished: now,
      })
      const updated = yield* db
        .update(KVTable)
        .set({ value, time_updated: now })
        .where(and(eq(KVTable.key, PREFIX + id), sql`json_extract(${KVTable.value}, '$.status') = 'running'`))
        .returning({ key: KVTable.key })
        .get()
        .pipe(Effect.orDie)
      if (updated === undefined && outcome.status === "completed")
        yield* Effect.forEach(outcome.blobs, (blob) => blobs.remove(blob).pipe(Effect.ignore), { discard: true })
    })

    const generate = <A>(
      location: Location.Ref,
      run: (generate: Generate.Interface) => Effect.Effect<A, Generate.Error>,
    ) =>
      Generate.Service.pipe(
        Effect.flatMap(run),
        Effect.provide(locations.get(location)),
        Effect.catchTag("FileSystem.DirectoryNotFoundError", (error) =>
          Effect.fail(new Generate.UnavailableError({ message: `Location not found: ${error.directory}` })),
        ),
      )

    // All or nothing: a job never reports only some of its videos.
    const download = Effect.fnUntraced(function* (job: Running) {
      const videos = yield* generate(job.location, (service) => service.video.result(job.model, job.remote))
      const written: BlobStore.ID[] = []
      yield* Effect.forEach(videos, (video, index) =>
        blobs
          .write(video.stream, {
            sessionID: job.sessionID,
            name: job.name === undefined ? undefined : videoPath(job.name, index),
          })
          .pipe(
            Effect.tap((blob) => Effect.sync(() => written.push(blob.id))),
            Effect.flatMap((blob) =>
              blob.bytes > 0
                ? Effect.void
                : Effect.fail(
                    new Generate.ProviderRequestError({
                      providerID: job.model.providerID,
                      reason: "provider",
                      message: "The provider returned an empty video",
                    }),
                  ),
            ),
          ),
      ).pipe(
        Effect.onError(() =>
          Effect.forEach(written, (blob) => blobs.remove(blob).pipe(Effect.ignore), { discard: true }),
        ),
      )
      return written
    })

    // A status read that fails is tried again at the next check: the provider may be briefly unavailable.
    const check = Effect.fnUntraced(function* (id: VideoID, job: Running, now: number) {
      if (now >= job.created + Duration.toMillis(DEADLINE))
        return yi"#;
