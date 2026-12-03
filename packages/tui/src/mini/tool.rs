//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/tool.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import os from "os"
//   import path from "path"
//   import stripAnsi from "strip-ansi"
//   import type { SessionMessageAssistantTool } from "@romacode/client/promise"
//   import { LANGUAGE_EXTENSIONS } from "../util/filetype"
//   import { Locale } from "../util/locale"
//   import {
//   import { formatPath } from "../util/path-format"
//   import { isRecord } from "../util/record"
//   import { parseTodos, todoMarker } from "../util/todo"
//   import type { RunEntryBody, StreamCommit, ToolSnapshot } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn toolOutputText(_name: String, _content: String /* ReadonlyArray<{ type: string; text?: string }> */) {
    // if (!content) return ""
    //   // V2 shell content appends model-only status after the user-visible command output.
    //   if (canonicalToolName(name) === "shell") return content.find((item) => item.type === "text")?.text ?? ""
    //   const joined = content.flatMap((item) => (item.type === "text" && item.text ? [item.text] : [])).join("\n")
    //   if (canonicalToolName(name) === "read") return readDisplayText(joined) ?? joined
    //   return joined
}
// Original TypeScript signature (returns string | undefined).
pub fn readDisplayText(_text: String) {
    // if (!text.startsWith("{")) return undefined
    //   const parsed = (() => {
    //     try {
    //       return JSON.parse(text) as unknown
    //     } catch {
    //       return undefined
    //     }
    //   })()
    //   const envelope = dict(parsed)
    //   if (typeof envelope.content === "string" && (envelope.type === "text-page" || envelope.encoding === "utf8"))
    //     return envelope.content
    //   if (!Array.isArray(envelope.entries)) return undefined
    //   return envelope.entries
    //     .flatMap((entry): string[] => {
    //       if (typeof entry === "string") return [entry]
    //       const path = dict(entry).path
    //       return typeof path === "string" ? [path] : []
    //     })
    //     .join("\n")
}
// Original TypeScript signature (returns SessionMessageAssistantTool).
pub fn normalizeTool(_tool: SessionMessageAssistantTool) {
    // const name = canonicalToolName(tool.name)
    //   if (tool.state.status === "streaming") return { ...tool, name }
    //   return {
    //     ...tool,
    //     name,
    //     state: {
    //       ...tool.state,
    //       input: normalizeInput(name, tool.state.input),
    //       metadata: normalizeMetadata(name, toolDisplayMetadata(tool.state)),
    //     },
    //   } as SessionMessageAssistantTool
}
// Original TypeScript signature (returns string).
pub fn toolPath(_input: String, _opts: String /* { home?: boolean; directory?: string } = {} */) {
    // return formatPath(input, {
    //     base: opts.directory ?? process.cwd(),
    //     home: opts.home ? os.homedir() : undefined,
    //     forwardSlashes: true,
    //   })
}
// Original TypeScript signature (returns ToolView).
pub fn toolView(_name: String) {
    // return (
    //     rule(name ? canonicalToolName(name) : undefined)?.view ?? {
    //       output: true,
    //       final: true,
    //     }
    //   )
}
// Original TypeScript signature (returns boolean).
pub fn toolStructuredFinal(_commit: StreamCommit) {
    // const state = commit.toolState ?? commit.part?.state.status
    //   return (
    //     commit.kind === "tool" &&
    //     commit.phase === "final" &&
    //     state === "completed" &&
    //     Boolean(toolView(commit.tool ?? commit.part?.name).snap)
    //   )
}
// Original TypeScript signature (returns ToolInline).
pub fn toolInlineInfo(_part: SessionMessageAssistantTool, _directory: String) {
    // const ctx = frame(part, directory)
    //   const draw = rule(ctx.name)?.run
    //   try {
    //     if (draw) {
    //       return draw(props(ctx))
    //     }
    //   } catch {
    //     return fallbackInline(ctx)
    //   }
    //
    //   return fallbackInline(ctx)
}
// Original TypeScript signature (returns string).
pub fn toolScroll(_phase: ToolPhase, _ctx: ToolFrame) {
    // const draw = rule(ctx.name)?.scroll?.[phase]
    //   try {
    //     if (draw) {
    //       return draw(props(ctx))
    //     }
    //   } catch {
    //     if (phase === "start") {
    //       return fallbackStart(ctx)
    //     }
    //     if (phase === "progress") {
    //       return ctx.raw
    //     }
    //     return fallbackFinal(ctx)
    //   }
    //
    //   if (phase === "start") {
    //     return fallbackStart(ctx)
    //   }
    //
    //   if (phase === "progress") {
    //     return ctx.raw
    //   }
    //
    //   return fallbackFinal(ctx)
}
// Original TypeScript signature (returns RunEntryBody | undefined).
pub fn toolEntryBody(_commit: StreamCommit, _raw: String, _options: String /* { shellOutput?: boolean } */) {
    // if (commit.shell) {
    //     if (commit.phase === "start") {
    //       return textBody(`$ ${commit.shell.command}`)
    //     }
    //
    //     if (commit.phase === "progress") {
    //       return textBody(shellOutput(commit.shell.command, raw) ?? "")
    //     }
    //
    //     if (commit.toolState === "error") {
    //       const ctx = toolFrame(commit, raw)
    //       return textBody(toolScroll("final", ctx))
    //     }
    //
    //     return undefined
    //   }
    //
    //   const ctx = toolFrame(commit, raw)
    //   const view = toolView(ctx.name)
    //
    //   if (ctx.name === "shell" && commit.phase === "progress" && options?.shellOutput === false) return undefined
    //
    //   if (ctx.name === "subagent") {
    //     if (commit.phase === "start") {
    //       return undefined
    //     }
    //
    //     if (commit.phase === "final" && ctx.status === "completed" && ctx.meta.status !== "running") {
    //       const result = taskResult(ctx.output)
    //       if (result) {
    //         return markdownBody(result)
    //       }
    //     }
    //   }
    //
    //   if (commit.phase === "progress" && !view.output) {
    //     return undefined
    //   }
    //
    //   if (commit.phase === "final") {
    //     if (ctx.status === "error") {
    //       return textBody(toolScroll("final", ctx))
    //     }
    //
    //     if (!view.final) {
    //       return undefined
    //     }
    //
    //     if (ctx.status && ctx.status !== "completed") {
    //       return textBody(ctx.raw.trim())
    //     }
    //
    //     if (toolStructuredFinal(commit)) {
    //       return structuredBody(commit, raw) ?? textBody(toolScroll("final", ctx))
    //     }
    //
    //     if (!rule(ctx.name) && !ctx.output.trim()) {
    //       return structuredFallback(ctx.meta) ?? textBody(toolScroll("final", ctx))
    //     }
    //   }
    // // ... (truncated 2 lines)
}
// Original TypeScript signature (returns string | undefined).
pub fn toolFiletype(_input: String) {
    // if (!input) {
    //     return undefined
    //   }
    //
    //   const ext = path.extname(input)
    //   const lang = LANGUAGE_EXTENSIONS[ext]
    //   if (["typescriptreact", "javascriptreact", "javascript"].includes(lang)) {
    //     return "typescript"
    //   }
    //
    //   return lang
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Per-tool display rules shared across `romacode run` output paths.
//
// Each known tool (shell, edit, write, subagent, etc.) has a ToolRule that controls
// four display hooks:
//
//   view       → visibility policy for progress/final scrollback entries and
//                whether completed finals can render as structured snapshots
//   run        → inline summary for the non-interactive `run` command output
//   scroll     → text formatting for start/progress/final scrollback entries
//   snap       → structured snapshot (code block, diff, task card) for rich
//                scrollback entries
//
// Tools not in TOOL_RULES get fallback formatting.













type ToolView = {
  output: boolean
  final: boolean
  snap?: "code" | "diff" | "structured"
}

type ToolPhase = "start" | "progress" | "final"

type ToolDict = Record<string, unknown>

type PatchFile = {
  status?: string
  file?: string
  from?: string
  patch?: string
  deletions?: number
}

type ToolInput = ToolDict & {
  id?: string
  path?: string
  pattern?: string
  url?: string
  query?: string
  agent?: string
  description?: string
  name?: string
  operation?: string
  line?: number
  character?: number
  content?: string
  command?: string
  workdir?: string
  questions?: Array<{ question?: string }>
  diff?: string
}

type ToolMetadata = ToolDict & {
  name?: string
  count?: number
  matches?: number
  diff?: string
  provider?: unknown
  files?: PatchFile[]
  answers?: string[][]
  exit?: number
}

type ToolFrame = {
  directory?: string
  raw: string
  name: string
  input: ToolDict
  meta: ToolDict
  state: ToolDict
  status: string
  error: string
  output: string
  time: {
    start?: number
    end?: number
  }
}

type ToolInline = {
  icon: string
  title: string
  description?: string
  mode?: "inline" | "block"
  body?: string
}

type ToolProps = {
  input: ToolInput
  metadata: ToolMetadata
  frame: ToolFrame
}

type ToolName =
  | "invalid"
  | "shell"
  | "write"
  | "edit"
  | "patch"
  | "batch"
  | "subagent"
  | "todowrite"
  | "question"
  | "read"
  | "glob"
  | "grep"
  | "list"
  | "lsp"
  | "webfetch"
  | "websearch"
  | "skill"

type ToolRule = {
  view: ToolView
  run: (props: ToolProps) => ToolInline
  scroll?: Partial<Record<ToolPhase, (props: ToolProps) => string>>
  snap?: (props: ToolProps) => ToolSnapshot | undefined
}

type ToolRegistry = Record<ToolName, ToolRule>

type AnyToolRule = ToolRule

function dict(v: unknown): ToolDict {
  return isRecord(v) ? { ...v } : {}
}

function props(frame: ToolFrame): ToolProps {
  return {
    input: frame.input,
    metadata: frame.meta,
    frame,
  }
}

function text(v: unknown): string {
  return typeof v === "string" ? v : ""
}



/** Read's model content is a JSON page envelope; unwrap the human-facing text. */


function normalizeInput(name: string, value: unknown) {
  const input = dict(value)
  const path = typeof input.path === "string" ? input.path : text(input.filePath)
  const agent = typeof input.agent === "string" ? input.agent : text(input.subagent_type)
  return {
    ...input,
    ...(["read", "write", "edit", "lsp"].includes(name) && path ? { path } : {}),
    ...(name === "subagent" && agent ? { agent } : {}),
  }
}

function normalizeFile(value: unknown): PatchFile | undefined {
  const file = dict(value)
  const name = text(file.file) || text(file.relativePath) || text(file.filePath)
  if (!name) return
  const legacy = text(file.type)
  const status =
    text(file.status) ||
    (legacy === "add"
      ? "added"
      : legacy === "delete"
        ? "deleted"
        : legacy === "update"
          ? "modified"
          : legacy === "move"
            ? "moved"
            : legacy)
  const patch = typeof file.patch === "string" ? file.patch : undefined
  const deletions = finiteNumber(file.deletions)
  return {
    ...file,
    file: name,
    ...(status === "moved" && text(file.filePath) ? { from: text(file.filePath) } : {}),
    ...(status ? { status } : {}),
    ...(patch === undefined ? {} : { patch }),
    ...(deletions === undefined ? {} : { deletions }),
  }
}

function normalizeMetadata(name: string, value: unknown) {
  const metadata = dict(value)
  const files = list(metadata.files).flatMap((item) => {
    const file = normalizeFile(item)
    return file ? [file] : []
  })
  const sessionID = text(metadata.sessionID) || text(metadata.sessionId)
  return {
    ...metadata,
    ...(["edit", "patch"].includes(name) && Array.isArray(metadata.files) ? { files } : {}),
    ...(name === "subagent" && sessionID ? { sessionID } : {}),
  }
}



function list<T>(v: unknown): T[] {
  if (!Array.isArray(v)) {
    return []
  }

  return v
}

function span(frame: ToolFrame): string {
  const start = frame.time.start
  const end = frame.time.end
  if (start === undefined || end === undefined || end <= start) {
    return ""
  }

  return Locale.duration(end - start)
}

function fail(ctx: ToolFrame): string {
  const error = toolError(ctx)
  if (error) {
    return `✖ ${ctx.name} failed: ${error}`
  }

  return `✖ ${ctx.name} failed`
}

function toolError(ctx: ToolFrame): string {
  if (ctx.error) {
    return ctx.error
  }

  const state = text(ctx.state.error).trim()
  if (state) {
    return state
  }

  return ctx.raw.trim()
}

function fallbackStart(ctx: ToolFrame): string {
  const extra = primitiveInputSummary(ctx.input)
  if (!extra) {
    return `⚙ ${ctx.name}`
  }

  return `⚙ ${ctx.name} ${extra}`
}

function fallbackFinal(ctx: ToolFrame): string {
  if (ctx.status === "error") {
    return fail(ctx)
  }

  if (ctx.status && ctx.status !== "completed") {
    return ctx.raw.trim()
  }

  const time = span(ctx)
  if (!time) {
    return `${ctx.name} completed`
  }

  return `${ctx.name} completed · ${time}`
}



function displayPath(p: ToolProps, input?: string, opts: { home?: boolean } = {}) {
  return toolPath(input, { ...opts, directory: p.frame.directory })
}

function fallbackInline(ctx: ToolFrame): ToolInlin"#;
