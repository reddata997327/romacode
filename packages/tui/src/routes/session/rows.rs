//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/rows.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionInboxEnqueued, SessionMessageAssistant, SessionMessageInfo } from "@romacode/client"
//   import { createEffect, on, onCleanup, type Accessor } from "solid-js"
//   import { createStore, produce, reconcile } from "solid-js/store"
//   import { useConfig } from "../../config"
//   import { useData } from "../../context/data"
//   import { useClient } from "../../context/client"
//   import {
//   import { groupID } from "./anchors"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn completeGroupBoundary(_input______rows__readonly_SessionRow_____messages________number___more________boolean___loadMore________Promise_void____active________boolean__: String) {
    // while (input.active() && input.rows[0]?.type === "group" && input.more()) {
    //     const before = input.messages()
    //     await input.loadMore()
    //     // A page that adds nothing would otherwise loop forever.
    //     if (input.messages() === before) return
    //   }
}
pub fn createSessionRows(_sessionID: String /* Accessor<string> */, _onSynced: String /* (sessionID: string) => void */, _beforePublish: String /* () => void */) {
    // const data = useData()
    //   const client = useClient()
    //   const config = useConfig()
    //   const [rows, setRows] = createStore<(SessionRow & { key?: string })[]>([])
    //   const revertBoundary = () => data.session.get(sessionID())?.revert?.messageID
    //   const turnTokens = () => Boolean(config.data.debug?.turn_tokens)
    //   const verbosity = () => config.data.session?.verbosity ?? defaultVerbosity
    //
    //   function reduce() {
    //     const messages = data.session.message.list(sessionID())
    //     const inputs = new Set(data.session.input.list(sessionID()))
    //     const pending = data.session.pending.list(sessionID())
    //     const queued = new Set(
    //       pending.flatMap((item) => (item.type === "user" && item.delivery === "queue" ? [item.id] : [])),
    //     )
    //     const visible = queued.size === 0 ? messages : messages.filter((message) => !queued.has(message.id))
    //     const boundary = revertBoundary()
    //     const rows = reduceSessionRows(
    //       boundary ? visible.filter((message) => message.id < boundary) : visible,
    //       inputs,
    //       turnTokens(),
    //       verbosity(),
    //     )
    //     partitionPending(rows, pendingPermissions())
    //     const position = rows.findIndex((row) => row.type === "message" && inputs.has(row.messageID))
    //     rows.splice(
    //       position === -1 ? rows.length : position,
    //       0,
    //       ...pending
    //         .filter((item) => item.type === "compaction")
    //         .map((item): SessionRow => ({ type: "compaction-queued", inboxID: item.id })),
    //     )
    //     return rows
    //   }
    //
    //   // Rows have no `id`, Solid's default reconcile key. Matching by position instead would move every
    //   // row into another store object whenever older history is prepended, remounting the whole transcript.
    //   // Rows inserted live carry no key, so key the current rows too before matching.
    //   function rebuild() {
    //     setRows(
    //       produce((draft) => {
    //         draft.forEach((row) => {
    //           row.key = rowKey(row)
    //         })
    //       }),
    //     )
    //     setRows(
    //       reconcile(
    //         reduce().map((row) => ({ ...row, key: rowKey(row) })),
    //         { key: "key" },
    //       ),
    //     )
    //   }
    //
    //   function pendingPermissions() {
    //     return new Set(
    //       (data.session.permission.list(sessionID()) ?? []).flatMap((request) =>
    //         request.source?.type === "tool" ? [request.source.id] : [],
    //       ),
    //     )
    // // ... (truncated 311 lines)
}
pub fn reduceSessionRows(_messages: Vec<SessionMessageInfo>, _inputs___new_Set_string___: String, _turnTokens___false: String, _verbosity: String /* Verbosity = defaultVerbosity */) {
    // const isInput = (message: SessionMessageInfo) => inputs.has(message.id)
    //   const pendingCompactions = messages.filter((message) => message.type === "compaction" && message.status === "running")
    //   const pending = new Set([...pendingCompactions.map((message) => mess
}
pub fn cacheReuseDrop(_previous: CacheUsage, _current: CacheUsage) {
    // if (previous === undefined) return
    //   if (
    //     previous.model.providerID !== current.model.providerID ||
    //     previous.model.id !== current.model.id ||
    //     previous.model.variant !== current.model.variant
    //   )
    //     return
    //   const drop = previous.read - current.read
    //   // OpenAI cache reads can move between one and two 1,024-token buckets without a material loss of reuse.
    //   if (current.model.providerID === "openai" && drop >= 1_024 && drop <= 2_048) return
    //   return drop > 0 ? drop : undefined
}
pub fn messageBoundaryIDs(_rows: Vec<SessionRow>, _messages: Vec<SessionMessageInfo>) {
    // const byID = new Map(messages.map((message) => [message.id, message]))
    //   const seen = new Set<string>()
    //   return rows.map((row) => {
    //     const id = rowBoundaryMessageID(row, byID)
    //     if (!id || seen.has(id)) return undefined
    //     seen.add(id)
    //     return id
    //   })
}
pub fn sessionRowID(_row: SessionRow, _boundaryID: String) {
    // if (boundaryID) return boundaryID
    //   if (row.type === "part") return `session-part:${row.ref.messageID}:${row.ref.partID}`
}
pub fn resolvePart(_message: SessionMessageAssistant, _partID: String) {
    // const tool = message.content.find((part) => part.type === "tool" && part.id === partID)
    //   if (tool) return tool
    //   const match = /^(text|reasoning):(\d+)$/.exec(partID)
    //   if (!match) return
    //   const ordinal = Number(match[2])
    //   return message.content.filter((part) => part.type === match[1])[ordinal]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { CacheUsage, PartRef, SessionRow } from "./grouping/session"

/**
 * A page boundary can cut a group in half, which would show a partial summary and
 * give the group a provisional ID (derived from its first part). While the oldest
 * row is a group, keep loading older pages until something precedes it.
 */


wBoundaryMessageID(row: SessionRow, messages: Map<string, SessionMessageInfo>) {
  if (row.type === "message") {
    const message = messages.get(row.messageID)
    if (message?.type === "user" && message.text.trim()) return message.id
    return undefined
  }
  const messageID =
    row.type === "part"
      ? row.ref.messageID
      : row.type === "group"
        ? groupRefs(row)[0]?.messageID
        : row.type === "assistant-footer"
          ? row.messageID
          : row.type === "turn-usage"
            ? row.messageIDs[0]
            : undefined
  if (!messageID) return undefined
  const message = messages.get(messageID)
  if (message?.type === "assistant") return message.id
}"#;
