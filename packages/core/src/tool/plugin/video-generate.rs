//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/video-generate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { Media, ToolFailure, VideoAspectRatio } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import type { Document, Entry } from "@romacode/schema/config"
//   import type { VideoID } from "@romacode/schema/generate"
//   import { Global } from "@romacode/util/global"
//   import { Effect, Schema, Scope, Stream } from "effect"
//   import { toolFailure } from "../runtime.js"
//   import { Config } from "../../config.js"
//   import { ConfigEntryObserver } from "../../config/plugin/entry-observer.js"
//   import { Environment } from "../../environment/index.js"
//   import { FileAccess } from "../../file-access.js"
//   import { BlobStore } from "../../blob-store.js"
//   import { Job } from "../../job.js"
//   import { Model } from "../../model.js"
//   import { Permission } from "../../permission.js"
//   import { Session } from "../../session.js"
//   import { BackgroundResult } from "../../session/background-result.js"
//   import { SessionMessage } from "../../session/message.js"
//   import { SessionSchema } from "../../session/schema.js"
//   import { VideoGeneration } from "../../video-generation.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const name: &str = "generate_video";
pub const MAX_INPUT_BYTES_SOURCE: &str = r#"100 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const description: Vec<&str> = vec!["Generates a video from a prompt, optionally starting or ending on given images and guided by reference images, videos or audio.", "Only call this when the user asks for a video: videos are slow and expensive.", "It runs in the background, and you are notified with every saved file when it finishes. Never poll, sleep, or check for the file while you wait."];
pub const Input_SOURCE: &str = r#"Schema.Struct({
  prompt: Schema.String.check(Schema.isMinLength(1)).annotate({
    description:
      "What happens in the video. Describe the subject, action, camera movement, style and, when sound is on, any dialogue or sound.",
  }),
  start: Schema.optionalKey(source).annotate({
    description:
      "Image the video starts on exactly. A local file path (relative to the session directory or absolute) or an http(s) URL.",
  }),
  end: Schema.optionalKey(source).annotate({
    description: "Image the video ends on exactly. A local file path or an http(s) URL.",
  }),
  references: Schema.optionalKey(Schema.Array(source).check(Schema.isMinLength(1))).annotate({
    description:
      "Images, videos or audio that guide the subject, style, motion or voice without being shown as-is. Local file paths or http(s) URLs.",
  }),
  duration: Schema.optionalKey(Schema.Int.check(Schema.isGreaterThan(0))).annotate({
    description: "Length in seconds.",
  }),
  aspect: Schema.optionalKey(Schema.String).annotate({
    description: 'Aspect ratio as "width:height", such as "16:9" or "9:16", or "auto" to follow the start image.',
  }),
  resolution: Schema.optionalKey(Schema.String).annotate({
    description: 'Output resolution, such as "480p", "720p", "1080p" or "4k".',
  }),
  sound: Schema.optionalKey(Schema.Boolean).annotate({
    description: "Whether the video has generated sound. Unset uses the model's default.",
  }),
  model: Schema.optionalKey(Schema.String).annotate({
    de ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Output_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn notice(_input: String /* { id: string; state: string; body: string } */) {
    // return BackgroundResult.render(`kind="video" id="${input.id}" state="${input.state}"`, input.body)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrackAuthorization {
    pub access: String /* FileAccess.Interface */,
    pub context: String /* FileAccess.Invocation */,
    pub base: String /* Environment.Place */,
}
pub const track_SOURCE: &str = r#"Effect.fnUntraced(function* (input: {
  readonly jobs: Job.Interface
  readonly sessions: Pick<Session.Interface, "synthetic">
  readonly videos: VideoGeneration.Interface
  readonly blobs: BlobStore.Interface
  readonly files: Environment.Files
  readonly scope: Scope.Scope
  readonly notificationID: SessionMessage.ID
  readonly sessionID: SessionSchema.ID
  readonly videoID: VideoID
  readonly path: string
  readonly title?: string
  readonly authorization?: TrackAuthorization
}) {
  const auth = input.authorization
  const cwd = auth ? yield* Environment.CurrentWorkingDirectory : undefined
  const run = Effect.gen(function* () {
    const job = yield* input.videos.wait(input.videoID)
    if (job.status === "error") return yield* Effect.fail(new Error(job.error))
    // The copy is a workspace write, streamed so a video is never held in memory.
    const files = yield* Effect.forEach(job.blobs, (blob, index) =>
      Effect.gen(function* () {
        const file = VideoGeneration.videoPath(input.path, index)
        const saved = auth
          ? yield* Effect.gen(function* () {
              const actual = yield* auth.access.resolve({
                path: file,
                base: auth.base,
                kind: "file",
              })
              if (actual.externalDirectory) {
                yield* auth.authorizedExternal.has(actual.externalDirectory.resource)
                  ? auth.permission.assertNotDenied({
                      action: "external_directory", ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const URL_TYPES: Record<string, string> = {
  mp4: "video/mp4",
  mov: "video/quicktime",
  webm: "video/webm",
  mp3: "audio/mpeg",
  wav: "audio/wav",
  m4a: "audio/mp4",
  ogg: "audio/ogg",
  flac: "audio/flac",
}

const source = Schema.String.check(Schema.isMinLength(1))

/** The completion notice for a background video job, tagged with its job ID like `<background-result kind="image" id=…>` notices. */




/**
 * Wait for a video the server is generating, then copy each of its videos from the blob store into the workspace, as a
 * background Job that a restarted server can take over from the same recovery record.
 */
 local files are read and sent inline.
    const readMedia = Effect.fn("VideoGenerateTool.readMedia")(function* (
      value: string,
      context: FileAccess.Invocation,
      kinds: readonly Media.Kind[],
    ) {
      const asset = /^https?:\/\//i.test(value)
        ? yield* Effect.gen(function* () {
            // The provider fetches the URL, but the agent chose it, so the webfetch rule still applies.
            yield* permission.assert({
              action: "webfetch",
              resources: [value],
              save: Permission.site(value),
              metadata: { url: value },
              ...Permission.invocation(context),
            })
            return Media.url(value, { mediaType: urlType(value) })
          })
        : yield* Effect.gen(function* () {
            const target = yield* access.authorizeRead(value, context)
            const info = yield* target.environment.files
              .stat(target.absolute)
              .pipe(
                Effect.catchTag("Environment.NotFound", () => new ToolFailure({ message: `File not found: ${value}` })),
              )
            if (info.size > MAX_INPUT_BYTES)
              return yield* new ToolFailure({ message: `${value} is larger than 100 MiB.` })
            const bytes = (yield* target.environment.files.read(target.absolute)).bytes
            const mime = Media.detectMediaType(bytes)
            if (mime === undefined)
              return yield* new ToolFailure({ message: `${value} is not a supported image, video or audio file.` })
            return Media.bytes(bytes, mime)
          })
      // A URL without a known extension has no type yet; the provider checks it.
      if (asset.kind !== "other" && !kinds.includes(asset.kind))
        return yield* new ToolFailure({
          message: `${value} must be ${kinds.join(", ").replace(/, (\w+)$/, " or $1")}.`,
        })
      return asset
    })

    // Frames are images; `Media.image` keeps a URL whose type it can't tell for the provider to check.
    const readFrame = (value: string, context: FileAccess.Invocation) =>
      readMedia(value, context, ["image"]).pipe(
        Effect.flatMap((asset) =>
          Effect.try({
            try: () => Media.image(asset),
            catch: () => new ToolFailure({ message: `${value} must be image.` }),
          }),
        ),
      )

    // On by default, like image generation: `experimental.video_generate: false` is honored, but permissions are the
    // supported way to turn it off. Internal plugins are not re-run on config changes, so reload the tool transform instead.
    const loaded = yield* ConfigEntryObserver.observe(config, ctx.event, ctx.tool.reload(), videoGenerate)

    // Registered only while a video model is available, re-evaluated whenever the catalog changes.
    const wanted = models.available(["video"]).pipe(Effect.map((available) => available.length > 0))
    let enabled = false
    const refresh = wanted.pipe(
      Effect.flatMap((next) => {
        if (next === enabled) return Effect.void
        enabled = next
        return ctx.tool.reload()
      }),
    )
    yield* ctx.event.subscribe({ types: ["model.updated"] }).pipe(
      Stream.runForEach(() => refresh),
      Effect.forkScoped({ startImmediately: true }),
    )
    enabled = yield* wanted

    yield* ctx.tool
      .transform((editor) => {
        if (!enabled || videoGenerate(loaded.entries) === false) return
        editor.add({
          name,
          options: { codemode: true },
          description,
          input: Input,
          output: Output,
          execute: (input, context) =>
            Effect.gen(function* () {
              const model = yield* resolveModel(input.model, context.sessionID)
              const ref = `${model.providerID}/${model.id}`
              if (input.aspect !== undefined && !Schema.is(VideoAspectRatio)(input.aspect))
                return yield* new ToolFailure({
                  message: `Invalid aspect "${input.aspect}". Use "width:height", such as "16:9", or "auto".`,
                })
              const aspect = input.aspect
              const target = input.path ? yield* access.resolve({ path: input.path, kind: "file" }) : undefined
              const base = target ? FileAccess.parent(target) : undefined
              const sibling =
                target && base
                  ? yield* access.resolve({
                      path: VideoGeneration.videoPath(target.absolute, 1),
                      base,
                      kind: "file",
                    })
                  : undefined

              yield* permission.assert({
                action: name,
                resources: [ref],
                save: ["*"],
                metadata: { ...input, model: ref },
                ...Permission.invocation(context),
              })
              if (target && sibling) {
                yield* access.authorizeExternal([target, sibling], context)
                yield* permission.assert({
                  action: "edit",
                  resources: [target.resource],
                  save: [FileAccess.always(target)],
                  ...Permission.invocation(context),
                })
              }
              const start = input.start ? yield* readFrame(input.start, context) : undefined
              const end = input.end ? "#;
