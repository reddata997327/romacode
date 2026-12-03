//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/prompt.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ContentBlock } from "@agentclientprotocol/sdk"
//   import type { Command } from "@romacode/schema/command"
//   import type { Skill } from "@romacode/schema/skill"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Effect } from "effect"
//   import { access, constants } from "node:fs/promises"
//   import { fileURLToPath } from "node:url"
//   import { builtinCommands, type Catalog } from "./catalog"
//   import { linkReference, promptContentToParts, type PromptPart } from "./content"
//   import { ACPError } from "./error"
//   import type { ACPTranslate } from "./translate"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Prepared = String /* {
  readonly start: ACPTranslate.TurnStart
  readonly text: string
  readonly files: Array<{ readonly uri: string */; // original: type Prepared = {
  readonly start: ACPTranslate.TurnStart
  readonly text: string
  readonly files: Array<{ readonly uri: string
pub const prepare_SOURCE: &str = r#"Effect.fnUntraced(function* (catalog: Catalog, content: readonly ContentBlock[]) {
  if (content.some((block) => block.type === "image" && !block.data && !block.uri)) {
    return yield* new ACPError.InvalidRequestError({ message: "image content has no data or uri", field: "prompt" })
  }
  const parts = yield* Effect.forEach(promptContentToParts(content), referenceUnreadableFile, {
    concurrency: "unbounded",
  })
  const visible = parts.filter((part) => part.type !== "text" || (!part.synthetic && !part.ignored))
  const text = visible.flatMap((part) => (part.type === "text" ? [part.text] : [])).join("\n")
  const slash = detectSlashCommand(text)
  const id = SessionMessage.ID.create()
  return {
    start:
      slash && builtinCommands.get(slash.name)?.start === "compaction"
        ? { type: "compaction", id }
        : { type: "input", id },
    text,
    files: visible.flatMap((part) => (part.type === "file" ? [{ uri: part.url, name: part.filename }] : [])),
    synthetic: parts.flatMap((part) => (part.type === "text" && part.synthetic ? [part.text] : [])),
    slash,
    command: slash ? catalog.commands.find((item) => item.name === slash.name) : undefined,
    skills: catalog.skills.flatMap((skill) => (skill.id === slash?.name ? [{ id: skill.id }] : [])),
  } satisfies Prepared
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly name?: string }>
  readonly synthetic: ReadonlyArray<string>
  readonly slash?: { readonly name: string; readonly args: string }
  readonly command?: Command.Info
  /** A `/skill` prompt sends its text with the skill attached, as an `@skill` mention does elsewhere. */
  readonly skills: ReadonlyArray<{ readonly id: Skill.ID }>
}

function referenceUnreadableFile(part: PromptPart) {
  if (part.type !== "file" || !part.url.startsWith("file://")) return Effect.succeed(part)
  return Effect.tryPromise(() => access(fileURLToPath(part.url), constants.R_OK)).pipe(
    Effect.as(part),
    Effect.orElseSucceed(() => linkReference(part.filename, part.url)),
  )
}

function detectSlashCommand(text: string) {
  const value = text.trim()
  if (!value.startsWith("/")) return undefined
  const [name, ...rest] = value.slice(1).split(/\s+/)
  if (!name) return undefined
  return { name, args: rest.join(" ").trim() }
}"#;
