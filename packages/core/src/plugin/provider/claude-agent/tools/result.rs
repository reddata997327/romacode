//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/tools/result.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import type { CallToolResult } from "@modelcontextprotocol/server"
//   import { Provider } from "@romacode/schema/provider"
//   import { ConvertToClaudeMessage } from "../language-model/convert-to-claude-message.js"
//   import { Fingerprint } from "../sync/fingerprint.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Result {
    pub mcp: CallToolResult,
    pub replacement: Vec<String /* ConvertToClaudeMessage.ContentBlock */>,
}
// Original TypeScript signature (returns Result).
pub fn convert(_output: LanguageModelV3ToolResultOutput, _files: Vec<String /* readonly LanguageModelV3FilePart[] = */>, _failed___false: String) {
    // const parts: Array<{ type: "text"; text: string } | LanguageModelV3FilePart> = []
    //   switch (output.type) {
    //     case "text":
    //     case "error-text":
    //       parts.push({ type: "text", text: output.value })
    //       break
    //     case "json":
    //     case "error-json":
    //       parts.push({ type: "text", text: JSON.stringify(output.value) })
    //       break
    //     case "execution-denied":
    //       parts.push({ type: "text", text: output.reason ?? "Tool execution was denied by the user." })
    //       break
    //     case "content":
    //       for (const part of output.value) {
    //         if (part.type === "text") {
    //           parts.push({ type: "text", text: part.text })
    //           continue
    //         }
    //         if (part.type === "image-data" || part.type === "file-data") {
    //           parts.push({ ...part, type: "file" })
    //           continue
    //         }
    //         if (part.type === "image-url") {
    //           // Only picks an image block. URL images are sent without a media type.
    //           parts.push({ type: "file", mediaType: "image/png", data: new URL(part.url) })
    //           continue
    //         }
    //         throw new Error(`Claude Code does not support ${part.type} tool output`)
    //       }
    //       break
    //   }
    //   parts.push(...files)
    //   const content = ConvertToClaudeMessage.content([{ role: "user", content: parts }])
    //   const isError =
    //     failed || output.type === "error-text" || output.type === "error-json" || output.type === "execution-denied"
    //   const mcp: CallToolResult = { content: [], isError }
    //   let replace = false
    //   for (const block of content) {
    //     if (block.type === "text") {
    //       mcp.content.push({ type: "text", text: block.text })
    //       continue
    //     }
    //     if (block.type === "image" && block.source.type === "base64") {
    //       mcp.content.push({ type: "image", mimeType: block.source.media_type, data: block.source.data })
    //       continue
    //     }
    //     replace = true
    //     mcp.content.push({ type: "text", text: "Attached document or image follows." })
    //   }
    //   // The PostToolUse hook replaces tool_result.content, so it needs content blocks rather than an MCP envelope.
    //   return { mcp, replacement: replace ? content : undefined }
}
pub fn collect(_prompt: LanguageModelV3Prompt, _start: f64) {
    // const results = new Map<string, Result>()
    //   let end = start
    //   let aborted = false
    //   for (const group of Fingerprint.groups(prompt.slice(start))) {
    //     if (group.role !== "tool") break
    //     const messages = prompt.slice(start + group.start, start + group.end)
    //     const tools: LanguageModelV3ToolResultPart[] = []
    //     const files: LanguageModelV3FilePart[] = []
    //     for (const message of messages) {
    //       if (message.role === "tool") {
    //         for (const part of message.content) {
    //           if (part.type === "tool-result") tools.push(part)
    //         }
    //       }
    //       if (message.role === "user") {
    //         for (const part of message.content) {
    //           if (part.type === "file") files.push(part)
    //         }
    //       }
    //     }
    //     // Romacode puts the group's media in a following user message; attach it to the group's last result.
    //     for (let i = 0; i < tools.length; i++) {
    //       const tool = tools[i]!
    //       const flags = tool.providerOptions?.[Provider.ID.claudeAgent]
    //       if (flags?.toolAborted === true) aborted = true
    //       const isLast = i === tools.length - 1
    //       results.set(tool.toolCallId, convert(tool.output, isLast ? files : [], flags?.toolError === true))
    //     }
    //     end = start + group.end
    //   }
    //   return { results, end, aborted }
}
