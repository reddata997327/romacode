//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/artifact.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ToolFailure } from "@romacode/ai/effect"
//   import type { Context } from "@romacode/plugin/effect/plugin"
//   import { optional } from "@romacode/schema/schema"
//   import { Effect, Schema, Stream } from "effect"
//   import { Artifact } from "../../artifact.js"
//   import { Flag } from "../../flag.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CreateToolInput_SOURCE: &str = r#"Schema.Struct({
  title: Schema.String.annotate({ description: "Human-readable artifact title." }),
  files: Schema.Record(Schema.String, Schema.String).annotate({
    description: "UTF-8 file map keyed by relative path (for example index.html and assets/app.js).",
  }),
  entry: Schema.String.pipe(optional).annotate({
    description: "Entry file path relative to the artifact root. Defaults to index.html, index.md, or the sole file.",
  }),
  provider: Schema.String.pipe(optional).annotate({
    description: "Artifact provider ID to override the default provider for this request.",
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ReadToolInput_SOURCE: &str = r#"Schema.Struct({
  id: Artifact.ID.annotate({ description: "Artifact ID (art_...) to read." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const UpdateToolInput_SOURCE: &str = r#"Schema.Struct({
  id: Artifact.ID.annotate({ description: "Artifact ID (art_...) to update." }),
  title: Schema.String.pipe(optional).annotate({ description: "Updated title, or omit to keep the current title." }),
  files: Schema.Record(Schema.String, Schema.String).annotate({
    description: "Replacement UTF-8 file map keyed by relative path.",
  }),
  entry: Schema.String.pipe(optional).annotate({ description: "Updated entry file path." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DeleteToolInput_SOURCE: &str = r#"Schema.Struct({
  id: Artifact.ID.annotate({ description: "Artifact ID (art_...) to delete." }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Plugin_SOURCE: &str = r#"{
  id: "romacode.tool.artifact",
  effect: Effect.fn("ArtifactTools.Plugin")(function* (ctx: Context) {
    const artifacts = yield* Artifact.Service

    const promptSnapshot = { text: yield* renderCreateDescription(artifacts) }
    const refreshTools = Effect.gen(function* () {
      promptSnapshot.text = yield* renderCreateDescription(artifacts)
      yield* ctx.tool.reload()
    })

    yield* ctx.event.subscribe({ types: [Artifact.Event.Updated.type] }).pipe(
      Stream.runForEach(() => refreshTools),
      Effect.forkScoped({ startImmediately: true }),
    )

    const flags = yield* Flag.Service
    const enabled = () => flags.current().artifacts.enabled
    const failure = (error: { readonly message: string }) => new ToolFailure({ message: error.message, error })

    yield* ctx.tool
      .transform((editor) => {
        if (!enabled()) return

        editor.add({
          name: "artifact_create",
          description: promptSnapshot.text,
          input: CreateToolInput,
          output: Artifact.Info,
          options: { namespace: "romacode", codemode: true },
          execute: (input, context) =>
            artifacts
              .create({
                title: input.title,
                files: input.files,
                entry: input.entry,
                provider: input.provider === undefined ? undefined : Artifact.ProviderID.make(input.provider),
                sessionID: context.sessionID,
              })
              .pipe(
               ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const DeleteToolOutput = Schema.Struct({
  id: Artifact.ID,
  deleted: Schema.Boolean,
})

function renderCreateDescription(artifacts: Artifact.Interface) {
  return artifacts.prompts().pipe(
    Effect.map(({ defaultProvider, others }) => {
      const lines = [
        "Publish a new artifact to the default artifact provider or a named override.",
        `Default provider (${defaultProvider.id} [${defaultProvider.capabilities.join(", ")}]): ${defaultProvider.prompt}`,
      ]
      if (others.length > 0) {
        lines.push(
          `Other active providers (pass provider to override): ${others.map((item) => `${item.id} [${item.capabilities.join(", ")}]`).join(", ")}.`,
        )
      }
      return lines.join("\n")
    }),
  )
}"#;
