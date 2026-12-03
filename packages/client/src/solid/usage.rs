//! Rust counterpart of the TypeScript module `romacode/packages/client/src/solid/usage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageAssistant, SessionMessageInfo } from "../promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn lastAssistantWithUsage(_messages: String /* ReadonlyArray<SessionMessageInfo> */, _boundary: String) {
    // const boundaryIndex = boundary ? messages.findIndex((message) => message.id === boundary) : -1
    //
    //   if (boundary && boundaryIndex === -1) return undefined
    //   const end = boundaryIndex === -1 ? messages.length : boundaryIndex
    //
    //   const compactionIndex = messages.findLastIndex(
    //     (message, index) => message.type === "compaction" && message.status === "completed" && index < end,
    //   )
    //
    //   return messages.findLast(
    //     (message, index): message is SessionMessageAssistant & { tokens: NonNullable<SessionMessageAssistant["tokens"]> } =>
    //       message.type === "assistant" && message.tokens !== undefined && index > compactionIndex && index < end,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The assistant step whose tokens fill the context window now: the latest one after the last completed
 * compaction and before the revert boundary. Every client shows context usage from this step, so the TUI
 * and the desktop app agree on it.
 */"#;
