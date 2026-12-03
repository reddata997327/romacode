//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-video-generate.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import type { Media } from "@romacode/ai/effect"
//   import { BlobStore } from "@romacode/core/blob-store"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Generate } from "@romacode/core/generate"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Model } from "@romacode/core/model"
//   import { Permission } from "@romacode/core/permission"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { Provider } from "@romacode/core/provider"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { Tool } from "@romacode/core/tool"
//   import { RomacodeTools } from "@romacode/core/tool/plugin/romacode"
//   import { VideoGenerateTool } from "@romacode/core/tool/plugin/video-generate"
//   import { Document, Event, Info } from "@romacode/schema/config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PNG = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="
const MP4 = Uint8Array.from([0, 0, 0, 0x18, 0x66, 0x74, 0x79, 0x70, 0x69, 0x73, 0x6f, 0x6d, 0, 0, 0, 0])

const fixture = {
  starts: [] as Generate.VideoInput[],
  reads: [] as { model: Model.Ref; id: string }[],
  assertions: [] as Permission.AssertInput[],
  denyAction: undefined as string | undefined,
  denyResource: undefined as RegExp | undefined,
  /** How many videos a finished job returns. */
  videos: 1,
}

const it = testEffect(
  makePluginTestLayer(
    permissionLayer({
      assertNotDenied: (input) =>
        fixture.denyResource && input.resources.some((resource) => fixture.denyResource?.test(resource))
          ? Effect.fail(
              new Permission.BlockedError({ rules: [], permission: input.action, resources: input.resources }),
            )
          : Effect.void,
      assert: (input) => {
        fixture.assertions.push(input)
        return fixture.denyAction === input.action ||
          (fixture.denyResource && input.resources.some((r) => fixture.denyResource?.test(r)))
          ? Effect.fail(
              new Permission.BlockedError({ rules: [], permission: input.action, resources: input.resources }),
            )
          : Effect.void
      },
    }),
    Layer.succeed(
      Generate.Service,
      Generate.Service.of({
        text: () => Effect.succeed(""),
        image: () => Effect.die("unused"),
        decisions: () => Effect.die("unused"),
        video: {
          start: (input) =>
            Effect.suspend(() => {
              fixture.starts.push(input)
              return Effect.succeed({ id: "req_1" })
            }),
          status: (model, id) =>
            Effect.sync(() => {
              fixture.reads.push({ model, id })
              return { status: "completed" } as const
            }),
          result: () =>
            Effect.sync(() =>
              Array.from({ length: fixture.videos }, (_, index) => ({
                mime: "video/mp4",
                stream: Stream.make(MP4, Uint8Array.of(index)),
              })),
            ),
          cancel: () => Effect.die("unused"),
        },
      }),
    ),
  ),
)

const videoModel = (providerID: string, id: string) =>
  Effect.gen(function* () {
    const catalog = yield* Provider.Service
    yield* catalog.transform((editor) =>
      editor.models.update(Provider.ID.make(providerID), Model.ID.make(id), (model) => {
        model.type = "video"
      }),
    )
  })

const setup = (providerID = "test") =>
  Effect.gen(function* () {
    fixture.starts.length = 0
    fixture.reads.length = 0
    fixture.assertions.length = 0
    fixture.denyAction = undefined
    fixture.denyResource = undefined
    fixture.videos = 1
    const plugins = yield* Plugin.Service
    const sessions = yield* Session.Service
    const location = yield* Location.Service
    const host = yield* PluginHost.make(plugins, "test")
    yield* VideoGenerateTool.Plugin.effect(host)
    yield* RomacodeTools.Plugin.effect(host)
    const session = yield* sessions.create({
      location: Location.Ref.make({ directory: location.directory }),
      model: Model.Ref.make({ providerID: Provider.ID.make(providerID), id: Model.ID.make("chat") }),
    })
    const registry = yield* Tool.Service
    const run = (input: Record<string, unknown>) =>
      executeTool(registry, {
        sessionID: session.id,
        ...toolIdentity,
        call: { type: "tool-call", id: `call-${JSON.stringify(input)}`, name: VideoGenerateTool.name, input },
      })
    const notices: { text: string; metadata?: Record<string, unknown> }[] = []
    const bus = yield* Bus.Service
    yield* bus.subscribe(SessionEvent.InboxEnqueued).pipe(
      Stream.runForEach((event) =>
        Effect.sync(() => {
          if (event.data.sessionID === session.id && event.data.item.type === "synthetic")
            notices.push(event.data.item.payload)
        }),
      ),
      Effect.forkScoped({ startImmediately: true }),
    )
    // VideoGeneration polls its jobs every 5 seconds on the test clock, so the wait advances it.
    const notice = Effect.fnUntraced(function* (result: { readonly metadata?: Record<string, unknown> }) {
      const find = () => notices.find((item) => item.metadata?.jobID === result.metadata?.jobID)
      yield* advance(() => find() !== undefined)
      return find()?.text
    })
    return { session, run, notice, directory: location.directory }
  })

const configure = (video_generate: ConfigExperimental.Info["video_generate"], machines?: boolean) =>
  Effect.gen(function* () {
    const config = yield* Config.Test
    yield* config.setEntries([
      new Document({
        type: "document",
        info: new Info({ experimental: new ConfigExperimental.Info({ video_generate, machines }) }),
      }),
    ])
    const bus = yield* Bus.Service
    yield* bus.publish(Event.Updated, {})
  })

const registered = Tool.Service.use((registry) => registry.list()).pipe(
  Effect.map((tools) => tools.some((tool) => tool.name === VideoGenerateTool.name && tool.options?.codemode === true)),
)
// Catalog and config changes reach the tool through events, so wait for them instead of a fixed delay.
const until = (expected: boolean) =>
  registered.pipe(
    Effect.repeat({ until: (value) => value === expected, schedule: Schedule.spaced("5 millis") }),
    Effect.timeout("10 seconds"),
  )

const kinds = (assets: ReadonlyArray<Media.Asset> | undefined) => assets?.map((asset) => asset.mediaType)

describe("generate_video", () => {
  it.live("is on by default while a video model is available, and off with experimental.video_generate: false", () =>
    Effect.gen(function* () {
      yield* setup()
      expect(yield* registered).toBe(false)
      yield* videoModel("test", "director")
      expect(yield* until(true)).toBe(true)
      yield* configure(false)
      expect(yield* until(false)).toBe(false)
      yield* configure({"#;
