//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/language-model/convert-claude-stream.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { LanguageModelV3FunctionTool, LanguageModelV3StreamPart } from "@ai-sdk/provider"
//   import type { SDKMessage, SDKRateLimitInfo } from "@anthropic-ai/claude-agent-sdk"
//   import { Provider } from "@romacode/schema/provider"
//   import { ClaudeUsage } from "./usage.js"
//   import { ToolNames } from "../tools/names.js"
//   import { ClaudeAgentError } from "./claude-agent-error.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn make(_tools: Vec<String /* readonly LanguageModelV3FunctionTool */>) {
    // const usage = ClaudeUsage.make()
    //   const failure = ClaudeAgentError.make()
    //   const streamed = new Set<string>()
    //   const blocks = new Map<number, "text" | "reasoning">()
    //   let messageID = ""
    //   let calledTools = false
    //   let metadata: Record<string, { sessionID: string; messageID: string }> | undefined
    //   // Plugins read plan usage from step metadata instead of polling Anthropic for it.
    //   let rateLimit: SDKRateLimitInfo | undefined
    //   const finishMetadata = () => (rateLimit ? { [Provider.ID.claudeAgent]: { rateLimit } } : undefined)
    //
    //   return (message: SDKMessage): LanguageModelV3StreamPart[] => {
    //     const parts: LanguageModelV3StreamPart[] = []
    //     const error = failure(message)
    //     if (error) return [{ type: "error", error }]
    //     if (message.type === "rate_limit_event") rateLimit = message.rate_limit_info
    //     if (message.type === "stream_event" && message.parent_tool_use_id === null) {
    //       const event = message.event
    //       switch (event.type) {
    //         case "message_start":
    //           messageID = event.message.id
    //           metadata = undefined
    //           streamed.add(messageID)
    //           usage.update(messageID, event.message.usage)
    //           parts.push({ type: "response-metadata", id: messageID, modelId: event.message.model })
    //           break
    //         case "content_block_start": {
    //           const block = event.content_block
    //           const id = `${messageID}:${event.index}`
    //           if (block.type === "text") {
    //             blocks.set(event.index, "text")
    //             parts.push({ type: "text-start", id })
    //             if (block.text) parts.push({ type: "text-delta", id, delta: block.text })
    //             break
    //           }
    //           if (block.type === "thinking") {
    //             blocks.set(event.index, "reasoning")
    //             parts.push({ type: "reasoning-start", id })
    //             if (block.thinking) parts.push({ type: "reasoning-delta", id, delta: block.thinking })
    //           }
    //           break
    //         }
    //         case "content_block_delta": {
    //           const id = `${messageID}:${event.index}`
    //           const delta = event.delta
    //           if (delta.type === "text_delta") {
    //             parts.push({ type: "text-delta", id, delta: delta.text })
    //             break
    //           }
    //           if (delta.type === "thinking_delta" && delta.thinking) {
    //             parts.push({ type: "reasoning-delta", id, delta: delta.thinking })
    //           }
    //           break
    //         }
    //         case "content_block_stop": {
    //           const kind = blocks.get(event.index)
    //           if (kind) parts.push({ type: `${kind}-end`, id: `${messageID}:${event.index}`, providerMetadata: metadata })
    //           blocks.delete(event.index)
    //           break
    //         }
    // // ... (truncated 68 lines)
}
