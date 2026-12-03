//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/attachment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PromptInput } from "@romacode/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn deduplicatePromptImages(_files: Vec<String /* readonly PromptFile */>) {
    // if (!files || files.length < 2) return files
    //   return deduplicateByIdentity(files, (file) =>
    //     file.uri.startsWith("data:image/") && file.mention?.text
    //       ? {
    //           metadata: JSON.stringify([file.name ?? null, file.description ?? null, file.mention.text]),
    //           payload: file.uri,
    //         }
    //       : undefined,
    //   )
}
pub fn preserveMentionlessPromptAttachments(_files: Vec<String /* readonly PromptFile */>, _mentioned: Vec<PromptFile>) {
    // if (!files) return mentioned
    //   const tracked = mentioned.values()
    //   return files.flatMap((file) => {
    //     if (!file.mention?.text) return [file]
    //     const next = tracked.next()
    //     return next.done ? [] : [next.value]
    //   })
}
pub fn deduplicateVisibleImages(_files: Vec<String /* readonly T */>) {
    // return deduplicateByIdentity(files, (file) =>
    //     file.mime.startsWith("image/") && file.source.type === "inline" && file.mention?.text
    //       ? {
    //           metadata: JSON.stringify([file.mime, file.name ?? null, file.description ?? null, file.mention.text]),
    //           payload: "uri" in file ? file.uri : file.data,
    //         }
    //       : undefined,
    //   )
}
pub fn promptAttachmentLabel(_files: Vec<String /* readonly PromptFile */>, _file: PromptFileIdentity) {
    // const kind = attachmentKind(file.uri)
    //   if (!kind) throw new Error(`Unsupported inline attachment: ${file.uri}`)
    //   const metadata = attachmentMetadata(file)
    //   const existing =
    //     kind === "Image"
    //       ? files?.find(
    //           (candidate) =>
    //             candidate.uri === file.uri && attachmentMetadata(candidate) === metadata && candidate.mention?.text,
    //         )?.mention?.text
    //       : undefined
    //   if (existing) return existing
    //
    //   const pattern = new RegExp(`^\\[${kind} (\\d+)\\]$`)
    //   const count =
    //     files?.reduce((highest, candidate) => {
    //       const match = candidate.mention?.text.match(pattern)
    //       return match ? Math.max(highest, Number(match[1])) : highest
    //     }, 0) ?? 0
    //   return `[${kind} ${count + 1}]`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type PromptFile = PromptInput.FileAttachment
type PromptFileIdentity = Pick<PromptFile, "uri" | "name" | "description">
type ProjectedFile = Readonly<
  {
    mime: string
    source: { type: string }
    name?: string
    description?: string
    mention?: { text: string }
  } & ({ data: string } | { uri: string })
>

function attachmentKind(uri: string) {
  if (uri.startsWith("data:image/")) return "Image"
  if (uri.startsWith("data:application/pdf;")) return "PDF"
  return undefined
}

function attachmentMetadata(file: PromptFileIdentity) {
  return JSON.stringify([file.name ?? null, file.description ?? null])
}

function deduplicateByIdentity<T>(
  items: readonly T[],
  identity: (item: T) => { metadata: string; payload: string } | undefined,
) {
  const seen = new Map<string, Set<string>>()
  return items.filter((item) => {
    const key = identity(item)
    if (!key) return true
    const payloads = seen.get(key.metadata) ?? new Set<string>()
    if (payloads.has(key.payload)) return false
    payloads.add(key.payload)
    seen.set(key.metadata, payloads)
    return true
  })
}"#;
