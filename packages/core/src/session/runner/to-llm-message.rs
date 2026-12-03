//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/runner/to-llm-message.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import type { Model } from "@romacode/schema/model"
//   import { Option, Schema } from "effect"
//   import { fileURLToPath } from "url"
//   import { SessionMessage } from "../message.js"
//   import { SessionCompactionBackground } from "../compaction-background.js"
//   import { SessionCompactionSubagents } from "../compaction-subagents.js"
//   import { SessionHistory } from "../history.js"
//   import { SessionRecentText } from "../recent-text.js"
//   import type { FileAttachment } from "@romacode/schema/prompt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const toLLMMessages_SOURCE: &str = r#"(
  messages: readonly SessionMessage.Info[],
  model: Model.Ref,
  providerMetadataKey: string = model.providerID,
) => messages.flatMap((message) => toLLMMessage(message, model, providerMetadataKey))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const imageMimes = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"])

const media = (file: FileAttachment): MediaPart => ({
  type: "media",
  media: Media.base64(file.data, file.mime),
  filename: file.name,
})

const attachmentLocation = (file: FileAttachment) => {
  if (file.source.type !== "uri") return undefined
  const url = URL.parse(file.source.uri)
  if (url?.protocol !== "file:") return undefined
  try {
    return fileURLToPath(url)
  } catch {
    return undefined
  }
}

const textAttachment = (file: FileAttachment): TextPart => ({
  type: "text",
  text: `\n\n${[
    `Attached file: ${file.name ?? (file.source.type === "uri" ? file.source.uri : "inline attachment")}`,
    file.description === undefined ? undefined : `Description: ${file.description}`,
    "",
    Buffer.from(file.data, "base64").toString("utf8"),
  ]
    .filter((line): line is string => line !== undefined)
    .join("\n")}`,
})

const directoryAttachment = (file: FileAttachment): TextPart => ({
  type: "text",
  text: `\n\n${[
    `Attached directory: ${attachmentLocation(file) ?? file.name ?? (file.source.type === "uri" ? file.source.uri : "directory")}`,
    file.description === undefined ? undefined : `Description: ${file.description}`,
    file.data.length === 0 ? undefined : "",
    file.data.length === 0 ? undefined : Buffer.from(file.data, "base64").toString("utf8"),
  ]
    .filter((line): line is string => line !== undefined)
    .join("\n")}`,
})

const attachmentContent = (file: FileAttachment): Array<TextPart | MediaPart> => {
  if (file.mime === "text/plain") return [textAttachment(file)]
  if (file.mime === "application/x-directory") return [directoryAttachment(file)]
  if (imageMimes.has(file.mime) || file.mime === "application/pdf") {
    const location = attachmentLocation(file)
    return [...(location === undefined ? [] : [TextPart.make(`Attached file: ${location}`)]), media(file)]
  }
  return []
}

const userAttachmentContent = (files: readonly FileAttachment[]) => {
  const eligible = files.filter(
    (file) => imageMimes.has(file.mime) && file.source.type === "inline" && file.mention?.text,
  )
  if (eligible.length < 2) return files.flatMap(attachmentContent)

  const seen = new Map<string, Set<string>>()
  return files.flatMap((file) => {
    if (!imageMimes.has(file.mime) || file.source.type !== "inline" || !file.mention?.text)
      return attachmentContent(file)
    const metadata = JSON.stringify([file.mime, file.name ?? null, file.description ?? null, file.mention.text])
    const payloads = seen.get(metadata) ?? new Set<string>()
    if (payloads.has(file.data)) return []
    payloads.add(file.data)
    seen.set(metadata, payloads)
    return attachmentContent(file)
  })
}

const decodeToolInput = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Unknown))
const decodeNativeWindow = Schema.decodeUnknownSync(SessionHistory.NativeWindow)

const providerMetadata = (
  provider: string,
  state: Record<string, unknown> | undefined,
): ProviderMetadata | undefined => (state === undefined ? undefined : { [provider]: state })

const toolInput = (tool: SessionMessage.AssistantTool) =>
  tool.state.status === "streaming"
    ? Option.getOrElse(decodeToolInput(tool.state.input), () => tool.state.input)
    : tool.state.input

const toolCall = (tool: SessionMessage.AssistantTool, providerMetadata: ProviderMetadata | undefined): ToolCallPart =>
  ToolCallPart.make({
    id: tool.id,
    name: tool.name,
    input: toolInput(tool),
    providerExecuted: tool.executed,
    providerMetadata,
  })

const toolResult = (tool: SessionMessage.AssistantTool, providerMetadata: ProviderMetadata | undefined) => {
  if (tool.state.status === "completed") {
    // TODO: Materialize remote and managed URIs before provider-history lowering.
    const content = tool.state.content
    const single = content.length === 1 ? content[0] : undefined
    return ToolResultPart.make({
      id: tool.id,
      name: tool.name,
      result:
        single?.type === "text"
          ? { type: "text" as const, value: single.text }
          : { type: "content" as const, value: content },
      providerExecuted: tool.executed,
      providerMetadata,
    })
  }
  if (tool.state.status === "error") {
    return ToolResultPart.make({
      id: tool.id,
      name: tool.name,
      result: { error: tool.state.error, content: tool.state.content ?? [] },
      resultType: "error",
      providerExecuted: tool.executed,
      providerMetadata,
    })
  }
}

// Sessions migrated from V1 never recorded `time.ran`, so a completed call also counts as run.
const ranTool = (item: SessionMessage.AssistantContent) =>
  item.type === "tool" && (item.time.ran !== undefined || item.state.status === "completed")

const assistant = (message: SessionMessage.Assistant, model: Model.Ref, providerMetadataKey: string) => {
  const sameProvider = message.model.providerID === model.providerID
  const sameModel = sameProvider && message.model.id === model.id
  // A failed stream is retried from what had already happened: the local calls that ran and everything
  // before them. Cutting after a local call's result keeps the retried request from ending on an assistant
  // reply; hosted calls after it are provider-side reads, so the retry can redo them.
  const kept =
    message.error === undefined || message.error.type === "aborted"
      ? message.content
      : message.content.slice(
          0,
          message.content.findLastIndex((item) => item.type === "tool" && item.executed !== true && ranTool(item)) + 1,
        )
  // A stream cut by Esc, a crash or a failure may end mid-block, so its last block's provider state is not
  // replayed, and reasoning is only replayed once the model moved on to output. Calls it cut off before
  // they ran are dropped; input errors stay so the model can reissue the call.
  const cut = message.error !== undefined || message.finish === undefined
  const tail = cut ? message.content."#;
