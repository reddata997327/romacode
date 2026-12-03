//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/prompt/local-attachment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { pathToFileURL } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_LOCAL_ATTACHMENT_BYTES_SOURCE: &str = r#"20 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LocalFiles = String /* Readonly<{
  readText(path: string, maxBytes: number): Promise<string>
  readBytes(path: string, maxBytes: number): Promise<Uint8Array>
  mime(path: string): Promise<string>
}> */; // original: type LocalFiles = Readonly<{
  readText(path: string, maxBytes: number): Promise<string>
  readBytes(path: string, maxBytes: number): Promise<Uint8Array>
  mime(path: string): Promise<string>
}>
pub type LocalAttachment = String /* | Readonly<{ type: "text" */; // original: type LocalAttachment = | Readonly<{ type: "text"
pub fn readLocalAttachment(_file: String, _maxBytes___MAX_LOCAL_ATTACHMENT_BYTES: String) {
    // return readLocalAttachmentWith(
    //     {
    //       readText: async (value, limit) => (await readFileBounded(value, limit)).toString("utf8"),
    //       readBytes: readFileBounded,
    //       mime: async (value) => mimeTypes[path.extname(value).toLowerCase()] ?? "application/octet-stream",
    //     },
    //     file,
    //     maxBytes,
    //   )
}
// Original TypeScript signature (async in the original).
pub fn resolvePastedAttachments(_text: String, _platform: String) {
    // const pastedContent = text.trim()
    //   const filepath = normalizePastedFilepath(pastedContent, platform)
    //   if (/^(https?):\/\//.test(filepath)) return undefined
    //
    //   const attachment = await readLocalAttachment(filepath)
    //   const attachments = attachment ? [{ filepath, attachment }] : []
    //   if (!attachment) {
    //     const filepaths = parsePastedFilepaths(pastedContent, platform)
    //     if (filepaths.length <= 1) return undefined
    //     let remaining = MAX_LOCAL_ATTACHMENT_BYTES
    //     for (const candidate of filepaths) {
    //       const next = await readLocalAttachment(candidate, remaining)
    //       if (!next) return undefined
    //       remaining -= typeof next.content === "string" ? Buffer.byteLength(next.content) : next.content.byteLength
    //       attachments.push({ filepath: candidate, attachment: next })
    //     }
    //   }
    //
    //   return attachments.map((item) => {
    //     const filename = path.basename(item.filepath)
    //     if (item.attachment.type === "text") {
    //       return { type: "text" as const, content: item.attachment.content, filename }
    //     }
    //     return {
    //       type: "file" as const,
    //       uri: `data:${item.attachment.mime};base64,${Buffer.from(item.attachment.content).toString("base64")}`,
    //       filename,
    //       path: path.resolve(item.filepath),
    //     }
    //   })
}
pub fn promptFilesForServer(_files: Vec<String /* readonly T */>, _localServer: bool) {
    // return files?.map(({ path: file, ...rest }) =>
    //     file && localServer ? { ...rest, source: { type: "uri" as const, uri: pathToFileURL(file).href } } : rest,
    //   )
}
pub fn normalizePastedFilepath(_value: String, _platform: String) {
    // const raw = value.replace(/^['"]+|['"]+$/g, "")
    //   const url = decodeFileURL(raw, platform)
    //   if (url) return url
    //   if (platform === "win32") return raw
    //   return raw.replace(/\\(.)/g, "$1")
    // }
    //
    // function decodeFileURL(value: string, platform: string): string | undefined {
    //   if (!value.startsWith("file://")) return undefined
    //   try {
    //     const url = new URL(value)
    //     if (/%2f|%5c/i.test(url.pathname)) return undefined
    //     const pathname = decodeURIComponent(url.pathname)
    //     if (platform !== "win32") {
    //       if (url.hostname && url.hostname !== "localhost") return undefined
    //       return pathname
    //     }
    //     const local = pathname.replace(/^\/([A-Za-z]:)/, "$1").replaceAll("/", "\\")
    //     if (url.hostname && url.hostname !== "localhost") return `\\\\${url.hostname}${local}`
    //     return local
    //   } catch {
    //     return undefined
    //   }
    // }
    //
    // export function parsePastedFilepaths(value: string, platform: string) {
    //   const result: string[] = []
    //   let current = ""
    //   let quote = ""
    //
    //   function push() {
    //     if (!current) return
    //     result.push(decodeFileURL(current, platform) ?? current)
    //     current = ""
    //   }
    //
    //   const input = value.includes("file://")
    //     ? value
    //         .split(/\r?\n/)
    //         .filter((line) => !line.trimStart().startsWith("#"))
    //         .join("\n")
    //     : value
    //   for (let index = 0
}
pub fn parsePastedFilepaths(_value: String, _platform: String) {
    // const result: string[] = []
    //   let current = ""
    //   let quote = ""
    //
    //   function push() {
    //     if (!current) return
    //     result.push(decodeFileURL(current, platform) ?? current)
    //     current = ""
    //   }
    //
    //   const input = value.includes("file://")
    //     ? value
    //         .split(/\r?\n/)
    //         .filter((line) => !line.trimStart().startsWith("#"))
    //         .join("\n")
    //     : value
    //   for (let index = 0; index < input.length; index++) {
    //     const character = input[index]
    //     if (quote) {
    //       if (character === quote) {
    //         quote = ""
    //         continue
    //       }
    //       if (character === "\\" && platform !== "win32" && quote === '"' && index + 1 < input.length) {
    //         current += input[++index]
    //         continue
    //       }
    //       current += character
    //       continue
    //     }
    //     if (character === "'" || character === '"') {
    //       quote = character
    //       continue
    //     }
    //     if (character === "\\" && platform !== "win32" && index + 1 < input.length) {
    //       current += input[++index]
    //       continue
    //     }
    //     if (/\s/.test(character)) {
    //       push()
    //       if (result.length > MAX_PASTED_FILEPATHS) return []
    //       continue
    //     }
    //     current += character
    //   }
    //
    //   if (quote) return []
    //   push()
    //   if (result.length > MAX_PASTED_FILEPATHS) return []
    //   return result
}
// Original TypeScript signature (async in the original, returns Promise<LocalAttachment | undefined>).
pub fn readLocalAttachmentWith(_files: LocalFiles, _path: String, _maxBytes___MAX_LOCAL_ATTACHMENT_BYTES: String) {
    // const mime = await files.mime(path).catch(() => undefined)
    //   if (!mime) return undefined
    //   if (!mime.startsWith("image/") && mime !== "application/pdf") return undefined
    //   if (mime === "image/svg+xml") {
    //     const content = await files.readText(path, maxBytes).catch(() => undefined)
    //     if (!content || Buffer.byteLength(content) > maxBytes) return undefined
    //     return { type: "text", mime, content }
    //   }
    //   const content = await files.readBytes(path, maxBytes).catch(() => undefined)
    //   if (!content || content.byteLength > maxBytes) return undefined
    //   return { type: "binary", mime, content }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Bound filesystem work per terminal paste; the byte budget also bounds staged data.
const MAX_PASTED_FILEPATHS = 32
 mime: "image/svg+xml"; content: string }>
  | Readonly<{ type: "binary"; mime: string; content: Uint8Array }>





// Keep the captured bytes: a local server may not have the terminal's access to the source file.


const mimeTypes: Record<string, string> = {
  ".avif": "image/avif",
  ".gif": "image/gif",
  ".jpeg": "image/jpeg",
  ".jpg": "image/jpeg",
  ".pdf": "application/pdf",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".webp": "image/webp",
}

async function readFileBounded(file: string, maxBytes: number) {
  const source = Bun.file(file)
  if (!(await source.exists())) throw new Error("Attachment does not exist")
  if (source.size > maxBytes) throw new Error("Attachment exceeds the local file limit")
  const content = Buffer.from(await source.slice(0, maxBytes + 1).arrayBuffer())
  if (content.byteLength > maxBytes) throw new Error("Attachment exceeds the local file limit")
  return content
}"#;
