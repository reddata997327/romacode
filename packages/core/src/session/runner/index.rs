//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/runner/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileSystem } from "../../filesystem.js"
//   import type { AIError } from "@romacode/ai/effect"
//   import { Context, Data, Effect } from "effect"
//   import { SessionSchema } from "../schema.js"
//   import type { Promotable, Reach } from "../inbox.js"
//   import type { AgentNotFoundError, MessageDecodeError, StepFailedError } from "../error.js"
//   import { SessionRunnerModel } from "./model.js"
//   import type { Instructions } from "../../instructions/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RunError = String /* | AIError
  | SessionRunnerModel.Error
  | MessageDecodeError
  | AgentNotFoundError
  | StepFailedError
  | Instructions.InitializationBlocked
  | FileSystem.DirectoryNotFoundError */; // original: type RunError = | AIError
  | SessionRunnerModel.Error
  | MessageDecodeError
  | AgentNotFoundError
  | StepFailedError
  | Instructions.InitializationBlocked
  | FileSystem.DirectoryNotFoundError
pub type Position = String /* | { readonly _tag: "Fresh" */; // original: type Position = | { readonly _tag: "Fresh"
pub type DrainResult = String /* Data.TaggedEnum<{
  Complete: {}
  Moved: { readonly at: Position }
  Reloaded: { readonly at: Position }
}> */; // original: type DrainResult = Data.TaggedEnum<{
  Complete: {}
  Moved: { readonly at: Position }
  Reloaded: { readonly at: Position }
}>
pub const DrainResult_SOURCE: &str = r#"Data.taggedEnum<DrainResult>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reach_SOURCE: &str = r#"(at: Position, entering: boolean, promotable: Promotable): Reach => {
  if (at._tag === "Continue") return entering ? "control" : "steer"
  return promotable === "steer" ? "control" : "input"
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub drain: String /* (input: { */,
    pub sessionID: String /* SessionSchema.ID */,
    pub at: Option<Position>,
    pub promotable: Option<Promotable>,
    pub interruption: Option<String /* () => "user" | "shutdown" */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Where a drain picks up: fresh work, which a forced drain runs a step for even with no input;
 * mid-turn at a step; or between turns after a step, so going idle still runs the idle hook.
 */
 readonly forced: boolean }
  | { readonly _tag: "Continue"; readonly step: number }
  | { readonly _tag: "BetweenTurns" }

/**
 * How far a boundary reaches into the inbox. A step boundary mid-turn takes steers only. Entry and
 * idle boundaries also take a queued control at the queue head, and a queued prompt there unless
 * the drain only settles steered intent. A continued turn never takes queued prompts.
 */
/** Runs one local continuation from already-recorded Session history. */"#;
