//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/push.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Push } from "@romacode/schema/push"
//   import type { Hooks } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PushSend {
    pub id: String,
    pub type: String /* "turn" | "form" | "permission" | "plugin" */,
    pub sessionID: String,
    pub directory: String,
    pub time: f64,
    pub attention: bool,
    pub data: String /* Push.Data */,
    pub title: String,
    pub body: String,
    pub skip: bool,
    pub send: PushSend,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PushHooks {
    pub send: PushSend,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PushNotification {
    pub id: String,
    pub sessionID: String,
    pub title: Option<String>,
    pub body: String,
    pub attention: Option<bool>,
    pub hook: String /* Hooks<PushHooks> */,
    pub send: String /* (notification: PushNotification) => Promise<void> */,
    pub clear: String /* (ids: ReadonlyArray<string>) => Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalPushDomain {
    pub hook: String /* Hooks<PushHooks> */,
    pub send: String /* (notification: PushNotification) => Promise<void> */,
    pub clear: String /* (ids: ReadonlyArray<string>) => Promise<void> */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A phone notification about to be sent. Only `title`, `body`, `attention`, `data` and `skip` can be changed;
 * changes to the other fields are ignored.
 */"#;
