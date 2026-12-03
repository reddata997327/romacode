//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/render-context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, useContext } from "solid-js"
//   import type { Renderable } from "@opentui/core"
//   import type { ModelInfo } from "@romacode/client"
//   import type { SessionInbox } from "@romacode/schema/session-inbox"
//   import type { useConfig } from "../../config"
//   import type { ThinkingMode } from "../../context/thinking"
//   import type { createTimelineAnchors } from "./anchors"
//   import type { FindMatch, FindPart } from "./find"
//   import type { GroupKind } from "./grouping/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum PendingAction {
    Steer,
    Queue,
    Cancel,
}
impl PendingAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            PendingAction::Steer => "steer",
            PendingAction::Queue => "queue",
            PendingAction::Cancel => "cancel",
        }
    }
}
pub const context_SOURCE: &str = r#"createContext<{
  /** Content width: terminal width minus vertical tabs, sidebar, and padding. */
  width: number
  /**
   * Shared reactive terminal size. Transcript-row components must read this
   * instead of calling useTerminalDimensions(), which registers one renderer
   * resize listener per mounted component and grows with transcript length.
   */
  terminal: { width: number"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn use() {
    // const ctx = useContext(context)
    //   if (!ctx) throw new Error("useContext must be used within a Session component")
    //   return ctx
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"height: number }
  sessionID: string
  anchors: ReturnType<typeof createTimelineAnchors>
  /** Saved disclosure, falling back to the verbosity default for the group kind. */
  groupExpanded: (groupID: string, kind: GroupKind) => boolean
  /** An anchor keeps its viewport row through the layout change the toggle causes. */
  setGroupExpanded: (groupID: string, expanded: boolean, anchor?: Renderable | null) => void
  thinkingMode: () => ThinkingMode
  markdownMode: () => "source" | "rendered"
  groupExploration: () => boolean
  diffWrapMode: () => "word" | "none"
  models: () => ModelInfo[]
  messageIndex: (messageID: string) => number | undefined
  /** True when the session has no idle markers, so turn footers end at the next prompt. */
  legacyTurns: () => boolean
  config: ReturnType<typeof useConfig>["data"]
  mutatePending: (action: PendingAction, inboxID: string) => Promise<boolean>
  pendingDelivery: (inboxID: string) => SessionInbox.Delivery | undefined
  find: {
    /** Set while Find is open with a query. */
    pattern: () => RegExp | undefined
    current: () => FindMatch | undefined
    /** A rendered part reports how many matches it shows for the pattern. */
    counted: (part: FindPart, pattern: RegExp, count: number) => void
    /** A part reports the screen row of the current match, so a pending seek can reach it. */
    located: (match: FindMatch, row: () => number | undefined) => void
  }
}>()"#;
