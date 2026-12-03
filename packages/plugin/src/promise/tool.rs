//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/tool.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Tool } from "@romacode/schema/tool"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Session } from "@romacode/schema/session"
//   import type { SessionMessage } from "@romacode/schema/session-message"
//   import type { Types } from "effect"
//   import type { Hooks, Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolContext {
    pub signal: AbortSignal,
    pub progress: String /* (update: Tool.Metadata) => Promise<void> */,
}
pub type Info = String /* Tool.ValueSchema<any>,
  Output extends Tool.ValueSchema<any> | undefined = Tool.ValueSchema<any> | undefined,
  CMInput extends Tool.ValueSchema<any> = Input,
  CMOutput extends Tool.ValueSchema<any> | undefined = Output,
> = Omit<Tool.Info<Input, Output, CMInput, CMOutput>, "execute"> & {
  readonly execute: (
    input: Parameters<Tool.Info<Input, Output, CMInput, CMOutput>["execute"]>[0],
    context: ToolContext,
  ) => Promise<Tool.Result<Output | CMOutput>>
} */; // original: type Info = Tool.ValueSchema<any>,
  Output extends Tool.ValueSchema<any> | undefined = Tool.ValueSchema<any> | undefined,
  CMInput extends Tool.ValueSchema<any> = Input,
  CMOutput extends Tool.ValueSchema<any> | undefined = Output,
> = Omit<Tool.Info<Input, Output, CMInput, CMOutput>, "execute"> & {
  readonly execute: (
    input: Parameters<Tool.Info<Input, Output, CMInput, CMOutput>["execute"]>[0],
    context: ToolContext,
  ) => Promise<Tool.Result<Output | CMOutput>>
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolEditor {
    pub tool: String /* Info<Input, Output, CMInput, CMOutput>, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolHooks {
    pub tool: String,
    pub info: Option<Info>,
    pub codemode: bool,
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub messageID: String /* SessionMessage.ID */,
    pub id: String /* Tool.CallID */,
    pub input: String,
    pub status: String /* "completed" */,
    pub result: String /* Tool.Result */,
    pub error: String /* Tool.Error */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDomain {
    pub transform: String /* Transform<ToolEditor> */,
    pub reload: String /* () => Promise<void> */,
    pub list: String /* () => Promise<readonly (Info & { readonly id: string })[]> */,
    pub hook: String /* Hooks<ToolHooks> */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Metadata, Options, Result } from "@romacode/schema/tool""#;
