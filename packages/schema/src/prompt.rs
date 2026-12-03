//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { statics } from "./schema.js"
//   import { Skill } from "./skill.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type PromptMention = String; // original interface had only unsupported members
pub const PromptMention_SOURCE: &str = r#"Schema.Struct({
  start: Schema.Finite,
  end: Schema.Finite,
  text: Schema.String,
}).annotate({ identifier: "Prompt.Mention" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const FileSource_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ type: Schema.Literal("inline") }),
  Schema.Struct({ type: Schema.Literal("uri"), uri: Schema.String }),
])
  .pipe(Schema.toTaggedUnion("type"))
  .annotate({ identifier: "Prompt.FileSource" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileSource = String /* typeof FileSource.Type */; // original: type FileSource = typeof FileSource.Type
pub const Base64_SOURCE: &str = r#"Schema.String.check(
  Schema.makeFilter(
    (value: string) => value.length % 4 === 0 && /^[A-Za-z0-9+/]*={0,2}$/u.test(value),
    Schema.isPattern(/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/u).annotations,
  ),
).annotate({ identifier: "Prompt.Base64" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Base64 = String /* typeof Base64.Type */; // original: type Base64 = typeof Base64.Type
pub type FileAttachment = String; // original interface had only unsupported members
pub const FileAttachment_SOURCE: &str = r#"Schema.Struct({
  data: Base64,
  mime: Schema.String,
  source: FileSource,
  name: Schema.String.pipe(optional),
  description: Schema.String.pipe(optional),
  mention: PromptMention.pipe(optional),
})
  .annotate({ identifier: "Prompt.FileAttachment" })
  .pipe(
    statics((schema) => ({
      create: (input: FileAttachment) =>
        schema.make({
          data: input.data,
          mime: input.mime,
          source: input.source,
          name: input.name,
          description: input.description,
          mention: input.mention,
        }),
    })),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MediaRef_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^media:[0-9a-f]{64}$/)).annotate({
  identifier: "Prompt.MediaRef",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaRef = String /* typeof MediaRef.Type */; // original: type MediaRef = typeof MediaRef.Type
pub type MediaFileAttachment = String; // original interface had only unsupported members
pub const MediaFileAttachment_SOURCE: &str = r#"Schema.Struct({
  ...fileAttachmentFields,
  uri: MediaRef,
  bytes: Schema.Int.pipe(optional),
  width: Schema.Int.pipe(optional),
  height: Schema.Int.pipe(optional),
}).annotate({ identifier: "Prompt.MediaFileAttachment" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Attachment_SOURCE: &str = r#"Schema.Union([FileAttachment, MediaFileAttachment]).annotate({
  identifier: "Prompt.Attachment",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Attachment = String /* typeof Attachment.Type */; // original: type Attachment = typeof Attachment.Type
pub type AgentAttachment = String; // original interface had only unsupported members
pub const AgentAttachment_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  mention: PromptMention.pipe(optional),
}).annotate({
  identifier: "Prompt.AgentAttachment",
  description:
    "An agent @-mentioned in the prompt, such as @explore, to suggest the model use it. Only the @name in text reaches the model"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SkillAttachment = String; // original interface had only unsupported members
pub const SkillAttachment_SOURCE: &str = r#"Schema.Struct({
  id: Skill.ID,
  name: Skill.Name,
  text: Schema.String.pipe(optional),
  mention: PromptMention.pipe(optional),
}).annotate({ identifier: "Prompt.SkillAttachment" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Prompt = String; // original interface had only unsupported members
pub const Prompt_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  files: Schema.Array(FileAttachment).pipe(optional),
  agents: Schema.Array(AgentAttachment).pipe(optional),
  skills: Schema.Array(SkillAttachment).pipe(optional),
})
  .annotate({ identifier: "Prompt" })
  .pipe(
    statics((schema) => ({
      equivalence: Schema.toEquivalence(schema),
      fromUserMessage: (input: Pick<Prompt, "text" | "files" | "agents" | "skills">) =>
        schema.make({
          text: input.text,
          ...(input.files === undefined ? {} : { files: input.files }),
          ...(input.agents === undefined ? {} : { agents: input.agents }),
          ...(input.skills === undefined ? {} : { skills: input.skills }),
        }),
    })),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The canonical pattern backtracks on large inputs, so it only supplies metadata (OpenAPI, errors) while an equivalent linear check runs.

/** `media:` and the lowercase hex SHA-256 of a stored blob's bytes. Names no server route. */
const { data: _, ...fileAttachmentFields } = FileAttachment.fields

/**
 * An attachment whose bytes stay on the server, sent to clients that opt in with the experimental `experimental-media-uri`
 * capability. Fetch the bytes from `GET /api/experimental/media/:hash`.
 */


 this records which agent it names and doesn't change the session's own agent.",
})"#;
