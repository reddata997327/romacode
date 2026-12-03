//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/tool.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isAbsolute, resolve } from "node:path"
//   import type { ToolCall, ToolCallContent, ToolCallLocation, ToolCallUpdate, ToolKind } from "@agentclientprotocol/sdk"
//   import type { Tool } from "@romacode/schema/tool"
//   import { readDisplayText } from "@romacode/tui/mini/tool"
//   import { Patch } from "@romacode/util/patch"
//   import { Result } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ToolInput = String /* Record<string, unknown> */; // original: type ToolInput = Record<string, unknown>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffSource {
    pub toolName: String,
    pub input: ToolInput,
    pub metadata: Option<String /* Readonly<Record<string, unknown>> */>,
}
// Original TypeScript signature (returns ToolCallLocation[]).
pub fn toLocations(_toolName: String, _input: ToolInput, _cwd: String) {
    // switch (canonicalName(toolName)) {
    //     case "shell":
    //       return locationFrom(cwd, stringValue(input.workdir) ?? stringValue(input.cwd) ?? cwd)
    //     case "read":
    //     case "edit":
    //     case "write":
    //       return locationFrom(cwd, filePath(input))
    //     case "patch":
    //       return locationFrom(
    //         cwd,
    //         ...patchHunks(input).flatMap((hunk) => [hunk.path, hunk.type === "update" ? hunk.movePath : undefined]),
    //       )
    //     case "external_directory":
    //       return locationFrom(cwd, input.filepath)
    //     case "grep":
    //     case "glob":
    //     case "context":
    //     case "context7_resolve_library_id":
    //     case "context7_get_library_docs":
    //       return locationFrom(cwd, input.path)
    //     default:
    //       return []
    //   }
}
// Original TypeScript signature (returns ToolCall).
pub fn pendingToolCall(_input______readonly_toolCallId__string___readonly_toolName__string___readonly_state____readonly_input__ToolInput__readonly_title___string_____readonly_cwd__string__: String) {
    // return {
    //     toolCallId: input.toolCallId,
    //     name: input.toolName,
    //     title: toolTitle(input.toolName, input.state.input, input.state.title),
    //     kind: toToolKind(input.toolName),
    //     status: "pending",
    //     locations: toLocations(input.toolName, input.state.input, input.cwd),
    //     rawInput: rawInput(input.toolName, input.state.input, input.cwd),
    //   }
}
// Original TypeScript signature (returns ToolCallUpdate).
pub fn runningToolUpdate(_input______readonly_toolCallId__string___readonly_toolName__string___readonly_state____readonly_input__ToolInput_____readonly_cwd__string__: String) {
    // return {
    //     toolCallId: input.toolCallId,
    //     status: "in_progress",
    //     kind: toToolKind(input.toolName),
    //     title: toolTitle(input.toolName, input.state.input),
    //     locations: toLocations(input.toolName, input.state.input, input.cwd),
    //     rawInput: rawInput(input.toolName, input.state.input, input.cwd),
    //   }
}
// Original TypeScript signature (returns ToolCallUpdate).
pub fn completedToolUpdate(_input______readonly_toolCallId__string___readonly_toolName__string___readonly_input__ToolInput___readonly_content__ReadonlyArray_Tool_Content____readonly_metadata___Readonly_Record_string__unknown_____readonly_cwd__string__: String) {
    // const normalized = toolContent(input.content)
    //   const firstText = input.content.find((part) => part.type === "text")
    //   const read = canonicalName(input.toolName) === "read" && firstText ? readDisplayText(firstText.text) : undefined
    //   const images = normalized.filter((part) => part.type === "content" && part.content.type === "image")
    //   const primary =
    //     read === undefined
    //       ? normalized.filter((part) => !images.includes(part))
    //       : [{ type: "content" as const, content: { type: "text" as const, text: read } }]
    //   return {
    //     toolCallId: input.toolCallId,
    //     status: "completed",
    //     locations: toLocations(input.toolName, input.input, input.cwd),
    //     content: [...primary, ...images],
    //     rawOutput: {
    //       ...(input.metadata === undefined ? {} : { metadata: input.metadata }),
    //     },
    //   }
}
// Original TypeScript signature (returns ToolCallUpdate).
pub fn errorToolUpdate(_input______readonly_toolCallId__string___readonly_toolName__string___readonly_input__ToolInput___readonly_content___ReadonlyArray_Tool_Content____readonly_metadata___Readonly_Record_string__unknown_____readonly_error__string___readonly_cwd__string__: String) {
    // return {
    //     toolCallId: input.toolCallId,
    //     status: "failed",
    //     kind: toToolKind(input.toolName),
    //     title: toolTitle(input.toolName, input.input),
    //     locations: toLocations(input.toolName, input.input, input.cwd),
    //     rawInput: rawInput(input.toolName, input.input, input.cwd),
    //     content: [...toolContent(input.content ?? []), { type: "content", content: { type: "text", text: input.error } }],
    //     rawOutput: {
    //       ...(input.metadata === undefined ? {} : { metadata: input.metadata }),
    //       error: input.error,
    //     },
    //   }
}
pub fn canonicalName(_toolName: String) {
    // const name = toolName.toLocaleLowerCase()
    //   return V1Aliases.get(name) ?? name
}
pub fn filePath(_input: ToolInput) {
    // return stringValue(input.path) ?? stringValue(input.filePath)
}
pub fn patchHunks(_input: ToolInput) {
    // const patchText = stringValue(input.patchText)
    //   if (!patchText) return []
    //   const parsed = Patch.parse(patchText)
    //   return Result.isSuccess(parsed) ? parsed.success : []
}
pub fn absolutePath(_path: String, _cwd: String) {
    // return isAbsolute(path) ? path : resolve(cwd, path)
}
pub fn stringValue(_value: String) {
    // return typeof value === "string" ? value : undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function toToolKind(toolName: string): ToolKind {
  switch (canonicalName(toolName)) {
    case "shell":
      return "execute"
    case "webfetch":
      return "fetch"
    case "edit":
    case "patch":
    case "write":
      return "edit"
    case "grep":
    case "glob":
    case "context":
    case "context7_resolve_library_id":
    case "context7_get_library_docs":
      return "search"
    case "read":
      return "read"
    case "subagent":
      return "think"
    default:
      return "other"
  }
}











function toolContent(content: ReadonlyArray<Tool.Content>): ToolCallContent[] {
  return content.flatMap((part): ToolCallContent[] => {
    if (part.type === "text") return [{ type: "content", content: { type: "text", text: part.text } }]
    const match = /^data:([^;,]+)(?:;[^,]*)*;base64,(.*)$/.exec(part.uri)
    if (!match?.[1]?.startsWith("image/") || match[2] === undefined) return []
    return [{ type: "content", content: { type: "image", mimeType: match[1], data: match[2] } }]
  })
}

function toolTitle(toolName: string, input: ToolInput, fallback?: string) {
  if (isShell(toolName)) return stringValue(input.command) ?? stringValue(input.cmd) ?? fallback ?? toolName
  return fallback || toolName
}

function rawInput(toolName: string, input: ToolInput, cwd: string): ToolInput {
  if (!isShell(toolName) || input.cwd || input.workdir) return input
  return { ...input, cwd }
}

function isShell(toolName: string) {
  return canonicalName(toolName) === "shell"
}

function locationFrom(cwd: string, ...values: unknown[]): ToolCallLocation[] {
  return Array.from(
    new Set(values.flatMap((value) => (typeof value === "string" && value ? [absolutePath(value, cwd)] : []))),
    (path) => ({ path }),
  )
}

const V1Aliases = new Map([
  ["bash", "shell"],
  ["task", "subagent"],
  ["apply_patch", "patch"],
])



// Sessions migrated from V1 keep their original `filePath` tool inputs."#;
