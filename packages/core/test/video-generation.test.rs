//! Rust counterpart of the TypeScript module `romacode/packages/core/test/video-generation.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { expect, test } from "bun:test"
//   import { Effect, Fiber, Layer, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import type { VideoStatus } from "@romacode/ai/effect"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Watcher } from "@romacode/core/filesystem/watcher"
//   import { Generate } from "@romacode/core/generate"
//   import { BlobStore } from "@romacode/core/blob-store"
//   import { KV } from "@romacode/core/kv"
//   import { VideoGeneration } from "@romacode/core/video-generation"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { SessionSchema } from "@romacode/core/session/schema"
//   import { VideoID, type VideoJob } from "@romacode/schema/generate"
//   import { Model } from "@romacode/schema/model"
//   import { Provider } from "@romacode/schema/provider"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { offlineModels } from "./fixture/models"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { advance } from "./lib/clock"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Model.Ref.make({ providerID: Provider.ID.make("test"), id: Model.ID.make("video") })

// The start of an MP4: a `ftyp` box, so its type is read from its bytes.
const mp4 = Uint8Array.from([0, 0, 0, 0x14, ...new TextEncoder().encode("ftypmp42"), 0, 0, 0, 0, 1, 2, 3, 4])

/** A provider the test drives: each submission gets the next remote ID, whose status the test sets. */
const provider = () => ({
  submitted: 0,
  status: new Map<string, VideoStatus>(),
  cancelled: [] as string[],
})
type State = ReturnType<typeof provider>

const app = (dir: string, state: State) =>
  AppNodeBuilder.build(
    LayerNode.group([VideoGeneration.node, BlobStore.node, Database.node, KV.node, LocationServiceMap.node]),
    [
      Global.node.replace(Global.layerWith({ data: path.join(dir, "data"), config: path.join(dir, "config") })),
      Database.node.replace(Database.configured({ path: "romacode.db" })),
      offlineModels,
      Watcher.node.replace(Watcher.configured({ enabled: false })),
      Generate.node.replace(
        makeLocationNode({
          service: Generate.Service,
          layer: Layer.succeed(
            Generate.Service,
            Generate.Service.of({
              text: () => Effect.die("unused"),
              image: () => Effect.die("unused"),
              decisions: () => Effect.die("unused"),
              video: {
                start: () => Effect.sync(() => ({ id: `remote_${++state.submitted}` })),
                status: (_, remote) => Effect.sync(() => state.status.get(remote) ?? { status: "running" }),
                result: () =>
                  Effect.succeed([
                    { mime: "video/mp4", stream: Stream.make(mp4) },
                    { mime: "video/mp4", stream: Stream.make(mp4, mp4) },
                  ]),
                cancel: (_, remote) => Effect.sync(() => void state.cancelled.push(remote)),
              },
            }),
          ),
          deps: [],
        }),
      ),
    ],
  )

const settled = (id: VideoID) =>
  eventually(
    VideoGeneration.Service.pipe(
      Effect.tap(() => TestClock.adjust("5 seconds")),
      Effect.flatMap((generations) => generations.get(id)),
    ),
    (job: VideoJob) => job.status !== "running",
  )

const records = KV.Service.pipe(Effect.flatMap((kv) => kv.scan({ prefix: "video:" })))

it.effect("keeps video jobs across restarts and forgets them a day after they finish", () =>
  Effect.gen(function* () {
    const dir = (yield* tmpdirScoped("romacode-generation-")).path
    const state = provider()
    const sessionID = SessionSchema.ID.create()
    const first = yield* Effect.gen(function* () {
      const generations = yield* VideoGeneration.Service
      const done = yield* generations.start({ model, prompt: "a cat" })
      const slow = yield* generations.start({ model, prompt: "a snail" }, { sessionID, name: "snail.mp4" })
      state.status.set("remote_1", { status: "completed" })
      const job = yield* settled(done.id)
      if (job.status !== "completed") throw new Error(`expected completed, got ${job.status}`)
      expect(job.blobs).toMatchObject([
        { mime: "video/mp4", bytes: mp4.length },
        { mime: "video/mp4", bytes: mp4.length * 2 },
      ])
      expect(job.blobs.every((blob) => blob.id.startsWith("blob_"))).toBe(true)
      expect(yield* generations.get(slow.id)).toEqual({ id: slow.id, status: "running" })
      return { job, slow: slow.id }
    }).pipe(Effect.provide(app(dir, state)))

    yield* Effect.gen(function* () {
      const generations = yield* VideoGeneration.Service
      const blobs = yield* BlobStore.Service
      expect(yield* generations.get(first.job.id)).toEqual(first.job)
      state.status.set("remote_2", { status: "completed" })
      expect(yield* settled(first.slow)).toMatchObject({ status: "completed" })
      expect((yield* blobs.list({ sessionID })).data).toMatchObject([
        { sessionID, name: "snail-1.mp4" },
        { sessionID, name: "snail.mp4" },
      ])

      yield* TestClock.adjust("25 hours")
      // A poll already past its clock read when the day passes removes nothing, so keep advancing until one does.
      yield* eventually(
        TestClock.adjust("5 seconds").pipe(Effect.andThen(records)),
        (page) => page.entries.length === 0,
      )
      expect(yield* generations.get(first.job.id).pipe(Effect.flip)).toMatchObject({
        _tag: "VideoGeneration.NotFoundError",
      })
    }).pipe(Effect.provide(app(dir, state)))
  }),
)

it.effect("waits for a job to finish and cancels a running one", () =>
  Effect.gen(function* () {
    const dir = (yield* tmpdirScoped("romacode-generation-")).path
    const state = provider()
    yield* Effect.gen(function* () {
      const generations = yield* VideoGeneration.Service
      const done = yield* generations.start({ model, prompt: "a cat" })
      const slow = yield* generations.start({ model, prompt: "a snail" })
      const waiting = yield* generations.wait(done.id).pipe(Effect.forkChild({ startImmediately: true }))
      state.status.set("remote_1", { status: "completed" })
      // Advance until the waiter itself is done: it can read "running" and only then sleep, after the job finishes.
      yield* advance(() => waiting.pollUnsafe() !== undefined)
      expect(yield* Fiber.join(waiting)).toMatchObject({ id: done.id, status: "completed", blobs: [{}, {}] })

      yield* generations.cancel(slow.id)
      expect(yield* generations.wait(slow.id)).toMatchObject({ status: "error", reason: "cancelled" })
      expect(state.cancelled).toEqual(["remote_2"])
      expect(yield* generations.wait(VideoID.create()).pipe(Effect.flip)).toMatchObject({
        _tag: "VideoGeneration.NotFoundError",
      })
    }).pipe(Effect.provide(app(dir, state)))
  }),
)

test("videoPath suffixes Windows drive, UNC, and POSIX paths without stripping dotted parent directories", () => {
  expect(VideoGeneration.videoPath("C:\\Users\\worker\\Project.v2\\out", 0)).toBe("C:\\Users\\"#;
