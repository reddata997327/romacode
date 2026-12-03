//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/session.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { JobInfo, ModelInfo, SessionMessageInfo } from "@romacode/client"
//   import { lastAssistantWithUsage } from "@romacode/client/solid"
//   import { Locale } from "./locale"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn sessionFamily(_sessions: Vec<String /* readonly T */>, _sessionID: String) {
    // const byID = new Map(sessions.map((session) => [session.id, session]))
    //   const current = byID.get(sessionID)
    //   if (!current) return []
    //
    //   const children = new Map<string, T[]>()
    //   sessions.forEach((session) => {
    //     if (!session.parentID) return
    //     const group = children.get(session.parentID)
    //     if (group) group.push(session)
    //     else children.set(session.parentID, [session])
    //   })
    //
    //   function root(session: T): T {
    //     const parent = session.parentID ? byID.get(session.parentID) : undefined
    //     return parent ? root(parent) : session
    //   }
    //
    //   function walk(parentID: string, ancestors: boolean[]): Array<{ session: T; prefix: string }> {
    //     const group = children.get(parentID) ?? []
    //     return group.flatMap((session, index) => {
    //       const last = index === group.length - 1
    //       const prefix =
    //         ancestors.length === 0
    //           ? ""
    //           : ancestors
    //               .slice(1)
    //               .map((ancestor) => (ancestor ? "   " : "│  "))
    //               .join("") + (last ? "└─ " : "├─ ")
    //       return [{ session, prefix }, ...walk(session.id, [...ancestors, last])]
    //     })
    //   }
    //
    //   return walk(root(current).id, [])
}
pub fn contextUsage(_messages: String /* ReadonlyArray<SessionMessageInfo> */, _models: String /* ReadonlyArray<ModelInfo> */, _boundary: String) {
    // const last = lastAssistantWithUsage(messages, boundary)
    //   if (!last) return
    //   const tokens =
    //     last.tokens.input + last.tokens.output + last.tokens.reasoning + last.tokens.cache.read + last.tokens.cache.write
    //   if (tokens <= 0) return
    //   const model = models?.find((model) => model.providerID === last.model.providerID && model.id === last.model.id)
    //   return {
    //     tokens,
    //     percent: model?.limit.context ? Math.round((tokens / model.limit.context) * 100) : undefined,
    //   }
}
pub fn formatContextUsage(_tokens: f64, _percent: f64) {
    // const value = Locale.number(tokens)
    //   return percent === undefined ? value : `${value} (${percent}%)`
}
pub fn ownedJobs(_jobs: Vec<String /* readonly JobInfo */>, _sessionID: String, _parentID: String /* (id: string) => string */) {
    // return jobs.filter((job) => {
    //     const seen = new Set<string>()
    //     let current: string | undefined = job.kind === "subagent" ? job.childSessionID : job.sessionID
    //     while (current && !seen.has(current)) {
    //       if (current === sessionID) return true
    //       seen.add(current)
    //       // A subagent job runs in the direct child of the session that started it.
    //       current =
    //         parentID(current) ?? (job.kind === "subagent" && current === job.childSessionID ? job.sessionID : undefined)
    //     }
    //     return false
    //   })
}
pub fn scriptLabel(_messages: Vec<String /* readonly SessionMessageInfo */>, _job: JobInfo) {
    // const code = messages
    //     .flatMap((message) => (message.type === "assistant" ? message.content : []))
    //     .flatMap((part) =>
    //       part.type === "tool" &&
    //       part.name === "execute" &&
    //       part.state.status === "completed" &&
    //       part.state.metadata?.jobID === job.id &&
    //       typeof part.state.input.code === "string"
    //         ? [part.state.input.code]
    //         : [],
    //     )
    //     .at(-1)
    //   const line = code
    //     ?.split("\n")
    //     .map((item) => item.trim())
    //     .find((item) => item.length > 0)
    //   return line ?? job.title ?? "Script"
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type SessionNode = {
  id: string
  parentID?: string | null
}







// Running jobs in a session's tree. A subagent job belongs to the child it runs.


// A script moved to the background ends its execute call with the job's id; its first line of code names it."#;
