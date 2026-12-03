//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/grouping/session.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionMessageAssistant, SessionMessageInfo } from "@romacode/client"
//   import { groupEntries, mergeGroups, splitGroups, type GroupNode } from "./tree"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PartRef {
    pub messageID: String,
    pub partID: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheUsage {
    pub read: f64,
    pub model: String /* SessionMessageAssistant["model"] */,
}
pub type SessionEntry = String /* | { type: "message" */; // original: type SessionEntry = | { type: "message"
#[derive(Debug, Clone, PartialEq)]
pub enum GroupKind {
    Activity,
    Reasoning,
    Exploration,
    Instructions,
}
impl GroupKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            GroupKind::Activity => "activity",
            GroupKind::Reasoning => "reasoning",
            GroupKind::Exploration => "exploration",
            GroupKind::Instructions => "instructions",
        }
    }
}
pub type SessionNode = String /* GroupNode<SessionEntry, GroupKind> */; // original: type SessionNode = GroupNode<SessionEntry, GroupKind>
pub type SessionGroup = String /* {
  type: "group"
  children: readonly GroupNode<SessionEntry, GroupKind>[]
  size: number
  completed: boolean
} & ({ kind: "reasoning" | "instructions" } | { kind: "exploration" | "activity" */; // original: type SessionGroup = {
  type: "group"
  children: readonly GroupNode<SessionEntry, GroupKind>[]
  size: number
  completed: boolean
} & ({ kind: "reasoning" | "instructions" } | { kind: "exploration" | "activity"
#[derive(Debug, Clone, PartialEq)]
pub enum Verbosity {
    Low,
    Medium,
    High,
}
impl Verbosity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Verbosity::Low => "low",
            Verbosity::Medium => "medium",
            Verbosity::High => "high",
        }
    }
}
pub const defaultVerbosity: &str = "low";
pub type SessionRow = String /* SessionEntry | SessionGroup */; // original: type SessionRow = SessionEntry | SessionGroup
pub type AppendPart = String /* | { type: "text" }
  | { type: "reasoning" */; // original: type AppendPart = | { type: "text" }
  | { type: "reasoning"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectionEntry {
    pub entry: SessionEntry,
    pub part: Option<AppendPart>,
    pub path: Option<Vec<String /* readonly GroupKind */>>,
    pub closesPrevious: Option<bool>,
}
// Original TypeScript signature (returns SessionRow[]).
pub fn projectEntries(_entries: Vec<ProjectionEntry>) {
    // const nodes = groupEntries(entries, (item) => item.path ?? [])
    //   return nodes.map((node, index) => {
    //     if (node.type === "entry") return node.entry.entry
    //     const next = nodes[index + 1]
    //     const completed =
    //       (next !== undefined && (next.type === "group" || next.entry.closesPrevious !== false)) ||
    //       (node.kind === "reasoning" &&
    //         node.children.every(
    //           (child) =>
    //             child.type === "entry" &&
    //             child.entry.part?.type === "reasoning" &&
    //             child.entry.part.time?.completed !== undefined,
    //         ))
    //     return sessionGroup({ ...node, children: node.children.map(unwrap) }, completed)
    //   })
}
// Original TypeScript signature (returns readonly GroupKind[]).
pub fn partPath(_part: AppendPart, _verbosity: Verbosity) {
    // if (part.type === "tool" && part.name.toLowerCase() === "question") return []
    //   const activity: GroupKind[] = verbosity === "low" && part.type !== "text" ? ["activity"] : []
    //   if (part.type === "reasoning") return [...activity, "reasoning"]
    //   if (part.type === "tool" && explorationTools.has(part.name.toLowerCase())) return [...activity, "exploration"]
    //   return activity
}
// Original TypeScript signature (returns readonly GroupKind[]).
pub fn messagePath(_message: SessionMessageInfo, _verbosity: Verbosity) {
    // if (instructionPaths(message).length === 0) return []
    //   return verbosity === "low" ? ["activity", "instructions"] : ["instructions"]
}
// Original TypeScript signature (returns string[]).
pub fn instructionPaths(_message: SessionMessageInfo) {
    // if (message?.type !== "synthetic") return []
    //   const instruction = message.metadata?.instruction
    //   if (typeof instruction !== "object" || instruction === null || Array.isArray(instruction)) return []
    //   return Array.isArray(instruction.paths)
    //     ? instruction.paths.filter((path): path is string => typeof path === "string")
    //     : []
}
pub fn append(_rows: Vec<SessionRow>, _ref: PartRef, _part: AppendPart, _index___rows_length: String, _verbosity___defaultVerbosity: String) {
    // const [node] = groupEntries<SessionEntry, GroupKind>([{ type: "part", ref }], () => partPath(part, verbosity))
    //   if (node.type === "entry") {
    //     completePrevious(rows, index)
    //     rows.splice(index, 0, node.entry)
    //     return
    //   }
    //   const previous = rows[index - 1]
    //   if (previous?.type === "group" && previous.kind === node.kind) {
    //     // Permission-blocked tools remain at the end, just as the former refs/pending
    //     // partition did. Inserting a new ref must precede those blocked tools.
    //     const pending = previous.kind === "exploration" ? previous.pending.length : 0
    //     const [left, right] = splitGroups([previous], previous.size - pending)
    //     const [merged] = mergeGroups(mergeGroups(left, [node]), right)
    //     if (merged.type !== "group") throw new Error("Expected merged session group")
    //     previous.children = merged.children
    //     previous.size = merged.size
    //     if (part.type === "reasoning") previous.completed &&= part.time?.completed !== undefined
    //     return
    //   }
    //   completePrevious(rows, index)
    //   rows.splice(
    //     index,
    //     0,
    //     sessionGroup(node, node.kind === "reasoning" && part.type === "reasoning" && part.time?.completed !== undefined),
    //   )
}
pub fn completePrevious(_rows: Vec<SessionRow>, _index___rows_length: String) {
    // const previous = rows[index - 1]
    //   if (previous?.type === "group") previous.completed = true
}
// Original TypeScript signature (returns PartRef[]).
pub fn groupRefs(_row: SessionGroup, _includePending___false: String) {
    // const pending = !includePending && (row.kind === "exploration" || row.kind === "activity") ? row.pending : []
    //   const visit = (nodes: readonly GroupNode<SessionEntry, GroupKind>[]): PartRef[] =>
    //     nodes.flatMap((node) => {
    //       if (node.type === "group") return visit(node.children)
    //       if (node.entry.type !== "part") return []
    //       const ref = node.entry.ref
    //       if (pending.some((item) => item.messageID === ref.messageID && item.partID === ref.partID)) return []
    //       return [ref]
    //     })
    //   return visit(row.children)
}
pub fn partitionPending(_rows: Vec<SessionRow>, _pending: String /* Set<string> */) {
    // rows.forEach((row) => {
    //     if (row.type !== "group" || (row.kind !== "exploration" && row.kind !== "activity")) return
    //     // The production exploration rule creates direct part children. Preserve the
    //     // existing stable partition order when permissions are admitted or dismissed.
    //     // Activity groups render blocked tools outside the summary without reordering.
    //     if (row.kind === "exploration") {
    //       const blocked = (node: GroupNode<SessionEntry, GroupKind>) =>
    //         node.type === "entry" && node.entry.type === "part" && pending.has(node.entry.ref.partID)
    //       row.children = [...row.children.filter((node) => !blocked(node)), ...row.children.filter(blocked)]
    //     }
    //     row.pending = groupRefs(row, true).filter((ref) => pending.has(ref.partID))
    //   })
}
pub fn hasPart(_rows: Vec<SessionRow>, _ref: PartRef) {
    // return rows.some((row) => {
    //     if (row.type === "part") return row.ref.messageID === ref.messageID && row.ref.partID === ref.partID
    //     if (row.type !== "group") return false
    //     return groupRefs(row, true).some((item) => item.messageID === ref.messageID && item.partID === ref.partID)
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"messageID: string }
  | { type: "compaction-queued"; inboxID: string }
  | { type: "part"; ref: PartRef }
  | { type: "assistant-footer"; messageID: string }
  | { type: "turn-usage"; messageIDs: string[]; previousCache?: CacheUsage }

 pending: PartRef[] })

/** Experimental transcript detail; undefined selects the default production rules. */
 time?: { completed?: number } }
  | { type: "tool"; name: string }

/** Hydrate a fresh history batch in one pass rather than merging one leaf at a time. */


function sessionGroup(node: Extract<SessionNode, { type: "group" }>, completed: boolean): SessionGroup {
  if (node.kind === "exploration" || node.kind === "activity")
    return { ...node, kind: node.kind, pending: [], completed }
  return { ...node, kind: node.kind, completed }
}

function unwrap(node: GroupNode<ProjectionEntry, GroupKind>): GroupNode<SessionEntry, GroupKind> {
  if (node.type === "entry") return { ...node, entry: node.entry.entry }
  return { ...node, children: node.children.map(unwrap) }
}

const explorationTools = new Set(["read", "glob", "grep", "webfetch", "websearch"])

/**
 * Grouping path for an assistant part. Adjacent thoughts group, as do reads, searches
 * and web fetches. Low wraps every run of tools and thoughts in one activity summary.
 * Questions always stand alone.
 */


/** Instruction loads group; other messages stand alone. */


/** Files loaded by an instruction message; one load can carry several. */


/** Production rules only: keep lifecycle/status decisions outside the tree engine. */




/** Part references for an existing production subgroup, not a flat timeline. */"#;
