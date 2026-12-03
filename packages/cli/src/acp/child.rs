//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/child.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionUpdate } from "@agentclientprotocol/sdk"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const UpdateMethod: &str = "romacode/session/child_update";
pub const MetaKey: &str = "romacode/child-session";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Session {
    pub id: String,
    pub parentID: String,
    pub depth: f64,
    pub title: Option<String>,
}
pub type Event = String /* | { readonly type: "update" */; // original: type Event = | { readonly type: "update"
pub type Update = String /* {
  readonly rootSessionId: string
  readonly childSessionId: string
  readonly parentSessionId: string
  readonly depth: number
  readonly title?: string
} & Event */; // original: type Update = {
  readonly rootSessionId: string
  readonly childSessionId: string
  readonly parentSessionId: string
  readonly depth: number
  readonly title?: string
} & Event
// Original TypeScript signature (returns Update).
pub fn update(_rootSessionID: String, _child: Session, _event: Event) {
    // return {
    //     rootSessionId: rootSessionID,
    //     childSessionId: child.id,
    //     parentSessionId: child.parentID,
    //     depth: child.depth,
    //     ...(child.title ? { title: child.title } : {}),
    //     ...event,
    //   }
}
pub fn project(_sessionUpdate: SessionUpdate, _child: Session) {
    // const projected = { ...sessionUpdate }
    //   projected._meta = { ...projected._meta, ...meta(child) }
    //   if (projected.sessionUpdate === "tool_call" || projected.sessionUpdate === "tool_call_update") {
    //     projected.toolCallId = toolCallID(child, projected.toolCallId)
    //     if (projected.title) projected.title = prefixTitle(child, projected.title)
    //   }
    //   return projected
}
pub fn meta(_child: Session) {
    // return {
    //     [MetaKey]: {
    //       id: child.id,
    //       parentID: child.parentID,
    //       depth: child.depth,
    //       ...(child.title ? { title: child.title } : {}),
    //     },
    //   }
}
pub fn toolCallID(_child: Session, _id: String) {
    // return child ? `${child.id}:${id}` : id
}
pub fn prefixTitle(_child: Session, _value: String) {
    // return child?.title ? `${child.title}: ${value}` : value
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly update: SessionUpdate }
  | {
      readonly type: "status"
      readonly status: "created" | "running" | "completed" | "failed" | "interrupted"
      readonly error?: { readonly type: string; readonly message: string }
    }"#;
