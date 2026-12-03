//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/runner/live-tool-metadata.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Tool } from "../../tool.js"
//   import type { SessionMessage } from "../message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn set(_messageID: String, _callID: String, _metadata: String /* Tool.Metadata */) {
    // const calls = live.get(messageID) ?? new Map<string, Tool.Metadata>()
    //   calls.set(callID, metadata)
    //   live.set(messageID, calls)
}
pub fn clear(_messageID: String, _callID: String) {
    // if (callID === undefined) return void live.delete(messageID)
    //   const calls = live.get(messageID)
    //   if (!calls) return
    //   calls.delete(callID)
    //   if (calls.size === 0) live.delete(messageID)
}
// Original TypeScript signature (returns SessionMessage.Info
export function overlay(message: SessionMessage.MediaInfo): SessionMessage.MediaInfo
export function overlay(message: SessionMessage.Info | SessionMessage.MediaInfo)).
pub fn overlay(_message: String /* SessionMessage.Info */) {
    // if (message.type !== "assistant") return message
    //   const calls = live.get(message.id)
    //   if (!calls) return message
    //   return { ...message, content: message.content.map((part) => overlayPart(part, calls)) }
}
// Original TypeScript signature (returns SessionMessage.MediaInfo
export function overlay(message: SessionMessage.Info | SessionMessage.MediaInfo)).
pub fn overlay(_message: String /* SessionMessage.MediaInfo */) {
    // if (message.type !== "assistant") return message
    //   const calls = live.get(message.id)
    //   if (!calls) return message
    //   return { ...message, content: message.content.map((part) => overlayPart(part, calls)) }
}
pub fn overlay(_message: String /* SessionMessage.Info | SessionMessage.MediaInfo */) {
    // if (message.type !== "assistant") return message
    //   const calls = live.get(message.id)
    //   if (!calls) return message
    //   return { ...message, content: message.content.map((part) => overlayPart(part, calls)) }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Latest progress metadata of locally running tool calls, keyed by assistant message and call id.
 * Progress is only published as an ephemeral event, so message reads overlay it onto running tool
 * parts; this keeps clients that load a session mid-call from seeing empty metadata.
 */
const live = new Map<string, Map<string, Tool.Metadata>>()"#;
